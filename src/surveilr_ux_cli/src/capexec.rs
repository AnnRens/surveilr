use std::collections::HashMap;
use std::env;

use autometrics::autometrics;
use resource::{
    collection::ResourcesCollection,
    resource_type::{capexec::*, *},
    shell::ShellStdIn,
    *,
};
use resource_serde::cmd::{
    CapturableExecArgs, CapturableExecCommands, CapturableExecTestArgs, CapturableExecTestCommands,
};
use serde_json::json;
use tracing::debug;

// Implement methods for `CapturableExecCommands`, ensure that whether the commands
// are called from CLI or natively within Rust, all the calls remain ergonomic.
#[derive(Debug, Default)]
pub struct CapturableExec {}

impl CapturableExec {
    #[autometrics]
    pub fn execute(&self, cli: &super::Cli, args: &CapturableExecArgs) -> anyhow::Result<()> {
        // Apply profile if specified
        let args = if let Some(profile_name) = self.extract_profile_from_command(&args.command) {
            self.apply_profile_to_capexec_args(args, profile_name)?
        } else {
            args.clone()
        };

        match &args.command {
            CapturableExecCommands::List {
                root_fs_path: root_path,
                markdown,
                output,
                limit,
                ..
            } => {
                use resource_serde::cmd::OutputFormat;
                // Determine output format: --markdown flag overrides for backward compatibility
                let format = if *markdown {
                    &OutputFormat::Markdown
                } else {
                    output
                };

                match format {
                    OutputFormat::Markdown => self.ls_markdown(cli, root_path, *limit),
                    OutputFormat::Table | OutputFormat::Json | OutputFormat::Csv => {
                        self.ls_table(cli, root_path, *limit)
                    }
                }
            }
            CapturableExecCommands::Test(test_args) => {
                CapturableExecTest::new().execute(cli, &args, test_args)
            }
        }
    }

    fn extract_profile_from_command<'a>(&self, cmd: &'a CapturableExecCommands) -> Option<&'a str> {
        match cmd {
            CapturableExecCommands::List { profile, .. } => profile.as_deref(),
            CapturableExecCommands::Test(_) => None,
        }
    }

    fn apply_profile_to_capexec_args(
        &self,
        args: &CapturableExecArgs,
        profile_name: &str,
    ) -> anyhow::Result<CapturableExecArgs> {
        use crate::profile::Profile;

        // Load profile
        let profile = Profile::load_profile(profile_name)?;

        // Clone args and reconstruct the enum with merged values
        let merged_command = match &args.command {
            CapturableExecCommands::List {
                profile: _,
                root_fs_path,
                markdown,
                output,
                limit,
            } => {
                // Apply root_fs_path if using default "."
                let merged_root_path = if let Some(root_path) = &profile.root_fs_path {
                    if root_fs_path.len() == 1 && root_fs_path[0] == "." {
                        vec![root_path.clone()]
                    } else {
                        root_fs_path.clone()
                    }
                } else {
                    root_fs_path.clone()
                };

                // Apply output format if using default "table"
                let merged_output = if let Some(output_str) = &profile.output {
                    use resource_serde::cmd::OutputFormat;
                    if matches!(output, OutputFormat::Table) {
                        Profile::parse_output_format(output_str)?
                    } else {
                        output.clone()
                    }
                } else {
                    output.clone()
                };

                CapturableExecCommands::List {
                    profile: Some(profile_name.to_string()),
                    root_fs_path: merged_root_path,
                    markdown: *markdown,
                    output: merged_output,
                    limit: *limit,
                }
            }
            CapturableExecCommands::Test(test_args) => CapturableExecCommands::Test(test_args.clone()),
        };

        Ok(CapturableExecArgs {
            command: merged_command,
        })
    }

    fn ls_table(&self, _cli: &super::Cli, root_paths: &[String], limit: Option<usize>) -> anyhow::Result<()> {
        let resources =
            ResourcesCollection::from_smart_ignore(root_paths, &Default::default(), None, false);

        // Store (path, mtime, [display_row]) to enable sorting by modification time
        let mut found_with_mtime: Vec<(String, std::time::SystemTime, Vec<String>)> = vec![];

        for resource_result in resources.uniform_resources() {
            match resource_result {
                Ok(ur) => {
                    let path = ur.uri().clone();
                    let mut relative_path = ur
                        .uri()
                        .strip_prefix(
                            &env::current_dir()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string(),
                        )
                        .unwrap_or(ur.uri())
                        .to_string();
                    if path != relative_path {
                        // if we computed a relative path, the strip_prefix would remove the current_dir but leave /
                        relative_path.insert(0, '.')
                    }

                    // Get file modification time for sorting
                    let mtime = std::fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);

                    if let UniformResource::CapturableExec(cer) = ur {
                        match &cer.executable {
                            CapturableExecutable::UriShellExecutive(
                                _executive,
                                _uri,
                                nature,
                                is_batched_sql,
                            ) => {
                                let row = if *is_batched_sql {
                                    vec![
                                        relative_path.clone(),
                                        String::from("batched SQL"),
                                        String::from(""),
                                    ]
                                } else {
                                    vec![
                                        relative_path.clone(),
                                        nature.clone(),
                                        String::from(""),
                                    ]
                                };
                                found_with_mtime.push((path, mtime, row));
                            }
                            CapturableExecutable::RequestedButNotExecutable(_src) => {
                                let row = vec![
                                    relative_path,
                                    String::from("Executable Permission Not Set"),
                                    String::from("chmod +x required"),
                                ];
                                found_with_mtime.push((path, mtime, row));
                            }
                        }
                    }
                }
                Err(_) => {
                    // unable to determine the kind of file, so it's not a capturable executable
                }
            }
        }

        // Sort by modification time (newest first) before applying limit
        found_with_mtime.sort_by(|a, b| b.1.cmp(&a.1));

        // Extract just the display rows after sorting
        let found: Vec<Vec<String>> = found_with_mtime.into_iter().map(|(_, _, row)| row).collect();

        if !found.is_empty() {
            let to_display = if let Some(lim) = limit {
                &found[..lim.min(found.len())]
            } else {
                &found
            };
            println!(
                "{}",
                common::format::as_ascii_table(&["Executable", "Nature", "Issue"], to_display)
            );
        }

        Ok(())
    }

    fn ls_markdown(&self, _cli: &super::Cli, root_paths: &[String], limit: Option<usize>) -> anyhow::Result<()> {
        let classifier: EncounterableResourcePathClassifier = Default::default();
        let resources =
            ResourcesCollection::from_smart_ignore(root_paths, &classifier, None, false);

        let mut markdown: Vec<String> = vec!["# `surveilr` Capturable Executables\n\n".to_string()];

        markdown.push("Root Paths\n".to_string());
        markdown.push(
            root_paths
                .iter()
                .fold("".to_string(), |_acc, x| format!("- `{x}`\n")),
        );

        markdown.push("\nCapturable Executables RegExes\n".to_string());
        markdown.push(
            classifier
                .flaggables
                .iter()
                .filter(|f| {
                    f.flags
                        .contains(EncounterableResourceFlags::CAPTURABLE_EXECUTABLE)
                })
                .map(|f| f.regex.clone())
                .fold("".to_string(), |_acc, x| format!("- `{x}`\n")),
        );

        markdown.push("\nCapturable Executables Batched SQL RegExes\n".to_string());
        markdown.push(
            classifier
                .flaggables
                .iter()
                .filter(|f| f.flags.contains(EncounterableResourceFlags::CAPTURABLE_SQL))
                .map(|f| f.regex.clone())
                .fold("".to_string(), |_acc, x| format!("- `{x}`\n")),
        );

        markdown.push("\nIgnore Entries\n".to_string());
        markdown.push(
            classifier
                .flaggables
                .iter()
                .filter(|f| {
                    f.flags
                        .contains(EncounterableResourceFlags::IGNORE_RESOURCE)
                })
                .map(|f| f.regex.clone())
                .fold("".to_string(), |_acc, x| format!("- `{x}`\n")),
        );
        markdown.push("\n".to_string());

        let resources_iter = resources.uniform_resources();
        let resources_to_process: Box<dyn Iterator<Item = _>> = if let Some(lim) = limit {
            Box::new(resources_iter.take(lim))
        } else {
            Box::new(resources_iter)
        };

        for resource_result in resources_to_process {
            match resource_result {
                Ok(ur) => {
                    if let UniformResource::CapturableExec(cer) = &ur {
                        let path = ur.uri().clone();
                        markdown.push(format!("## {path}\n\n")); // TODO: replace with just the filename
                                                                   // markdown.push(format!("- `{}`\n", path));

                        match &cer.executable {
                            CapturableExecutable::UriShellExecutive(
                                executive,
                                _,
                                nature,
                                is_batched_sql,
                            ) => {
                                markdown.push(format!("- Nature: `{nature}`\n"));
                                markdown.push(format!("- Batched SQL?: `{is_batched_sql}`\n"));

                                let synthetic_stdin = json!({
                                    "surveilr-ingest": {
                                        "args": { "state_db_fs_path": "synthetic" },
                                        "env": { "current_dir": std::env::current_dir().unwrap().to_string_lossy() },
                                        "behavior": {},
                                        "device": { "device_id": "synthetic" },
                                        "session": {
                                            "walk-session-id":  "synthetic",
                                            "walk-path-id":  "synthetic",
                                            "entry": { "path": path },
                                        },
                                    }
                                });

                                match executive.execute(ShellStdIn::Json(synthetic_stdin.clone())) {
                                    Ok(shell_result) => {
                                        markdown.push(format!("- `{:?}`\n\n", shell_result.status));

                                        markdown.push("\nSTDOUT\n".to_string());
                                        markdown.push(format!("```{nature}\n"));
                                        markdown.push(format!("{}\n", shell_result.stdout));
                                        markdown.push("```\n".to_string());
                                        markdown
                                            .push(format!("> {}\n\n", shell_result.stdout_hash()));

                                        if !shell_result.stderr.is_empty() {
                                            markdown.push("STDERR\n".to_string());
                                            markdown.push("```\n".to_string());
                                            markdown.push(format!("{}\n", shell_result.stderr));
                                            markdown.push("```\n\n".to_string());
                                        }

                                        markdown.push(
                                            "Synthetic STDIN (for testing the execution)\n"
                                                .to_string(),
                                        );
                                        markdown.push("```json\n".to_string());
                                        markdown.push(format!("{}\n", synthetic_stdin.clone()));
                                        markdown.push("```\n".to_string());
                                    }
                                    Err(err) => {
                                        markdown.push("\nRust Error\n".to_string());
                                        markdown.push("```\n".to_string());
                                        markdown.push(format!("{err:?}\n"));
                                        markdown.push("```\n".to_string());
                                    }
                                }
                            }
                            CapturableExecutable::RequestedButNotExecutable(_src) => {
                                markdown.push(format!("- {}\n", "Executable Permission Not Set"));
                            }
                        }
                    }
                }
                Err(e) => {
                    markdown.push(format!("\nRust Error\n```\n{e}\n```"));
                }
            }
        }

        if !markdown.is_empty() {
            println!("{}", markdown.join(""));
        }

        Ok(())
    }
}

struct CapturableExecTest {}

// Implement methods for `CapturableExecCommands`, ensure that whether the commands
// are called from CLI or natively within Rust, all the calls remain ergonomic.
impl CapturableExecTest {
    pub fn new() -> CapturableExecTest {
        CapturableExecTest {}
    }

    // #[autometrics]
    pub fn execute(
        &self,
        cli: &super::Cli,
        parent_args: &CapturableExecArgs,
        cmd_args: &CapturableExecTestArgs,
    ) -> anyhow::Result<()> {
        match &cmd_args.command {
            CapturableExecTestCommands::File { fs_path } => {
                self.test_fs_path(cli, parent_args, cmd_args, fs_path)
            }
            CapturableExecTestCommands::Task { stdin, task, cwd } => {
                self.task(*stdin, task, cwd.as_ref())
            }
        }
    }

    fn test_fs_path(
        &self,
        cli: &super::Cli,
        _parent_args: &CapturableExecArgs,
        cmd_args: &CapturableExecTestArgs,
        fs_path: &str,
    ) -> anyhow::Result<()> {
        let classifier: EncounterableResourcePathClassifier = Default::default();
        let mut erc = EncounterableResourceClass {
            flags: EncounterableResourceFlags::empty(),
            nature: None,
        };
        if classifier.classify(fs_path, &mut erc)
            && erc
                .flags
                .contains(EncounterableResourceFlags::CAPTURABLE_EXECUTABLE)
        {
            let ce = CapturableExecutable::from_executable_file_path(
                std::path::Path::new(fs_path),
                &erc,
            );
            let unknown_nature = "UNKNOWN_NATURE".to_string();
            // pass in synthetic JSON into STDIN since some scripts may try to consume stdin
            let stdin = ShellStdIn::Json(serde_json::json!({
                "cli": cli,
                "args": cmd_args
            }));
            let (src, nature, is_batch_sql) = match &ce {
                CapturableExecutable::UriShellExecutive(_, uri, nature, is_batch_sql) => {
                    (uri.clone(), nature, is_batch_sql)
                }
                CapturableExecutable::RequestedButNotExecutable(uri) => {
                    (uri.clone(), &unknown_nature, &false)
                }
            };
            println!("src: {src}");
            println!("nature: {nature} (is batch SQL: {is_batch_sql})");
            let mut emitted = 0;

            if nature == "json" {
                println!("{:?}", ce.executed_result_as_json(stdin.clone()));
                emitted += 1;
            }

            if nature == "surveilr-SQL" {
                println!("{:?}", ce.executed_result_as_sql(stdin.clone()));
                emitted += 1;
            }

            if emitted == 0 {
                match ce.executed_result_as_text(stdin) {
                    Ok((stdout_text, _nature, _is_batch_sql)) => {
                        println!("{stdout_text}")
                    }
                    Err(error_json) => {
                        eprintln!("{}", serde_json::to_string_pretty(&error_json).unwrap())
                    }
                }
            }
        } else {
            eprintln!("Unable to classify {fs_path} as a capturable executable.")
        }

        Ok(())
    }

    fn task(
        &self,
        read_from_stdin: bool,
        task_cmds: &[String],
        _cwd: Option<&String>,
    ) -> anyhow::Result<()> {
        debug!("{:?}", task_cmds);

        let tasks = if read_from_stdin {
            std::io::stdin()
                .lines()
                .map(Result::ok)
                .map(|t| t.unwrap())
                .collect()
        } else {
            task_cmds.to_vec()
        };

        let (_, resources) = ResourcesCollection::from_tasks_lines(
            &tasks,
            &Default::default(),
            &None::<HashMap<_, _>>,
        );
        for ur in resources.uniform_resources() {
            match ur {
                Ok(resource) => match &resource {
                    UniformResource::CapturableExec(cer) => {
                        println!("URI: '{}', nature: {:?}", resource.uri(), resource.nature());
                        let stdin = shell::ShellStdIn::None;
                        match &cer.resource.nature {
                            Some(nature) => match nature.as_str() {
                                "json" | "text/json" | "application/json" => {
                                    match cer.executable.executed_result_as_json(stdin) {
                                        Ok((json_value, _nature, _is_sql_exec)) => {
                                            println!(
                                                "{}",
                                                serde_json::to_string_pretty(&json_value).unwrap()
                                            );
                                        }
                                        Err(err) => {
                                            eprintln!("ERROR in JSON -- did you remember to have your command output JSON?\n{err:?}");
                                        }
                                    }
                                }
                                _ => match cer.executable.executed_result_as_text(stdin) {
                                    Ok((stdout, _nature, _is_sql_exec)) => {
                                        println!("{stdout}");
                                    }
                                    Err(err) => {
                                        eprintln!("ERROR in text\n{err:?}");
                                    }
                                },
                            },
                            None => {
                                eprintln!("Ideterminate nature");
                            }
                        }
                    }
                    _ => {
                        eprintln!("Can only handle UniformResource::CapturableExec resources");
                    }
                },
                Err(e) => {
                    eprintln!("Error processing a ingest_tasks resource: {e}");
                }
            }
        }

        Ok(())
    }
}
