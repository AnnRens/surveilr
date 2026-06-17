use std::collections::HashMap;

use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL_CONDENSED;
use comfy_table::*;
use resource_serde::script::Script;
use serde_rusqlite::rusqlite;
use tracing::info;

use resource::{collection::ResourcesCollection, resource_type::*, *};
use resource_serde::cmd::{IngestArgs, IngestCommands, IngestFilesArgs, IngestTasksArgs};
use resource_serde::cmd::imap::IngestImapArgs;
use resource_serde::{ingest, persist::*};

// Implement methods for `AdminCommands`, ensure that whether the commands
// are called from CLI or natively within Rust, all the calls remain ergonomic.
#[derive(Debug, Default)]
pub struct Ingest {}

impl Ingest {
    fn apply_profile_to_ingest_args(
        &self,
        args: &IngestFilesArgs,
        profile_name: &str,
    ) -> anyhow::Result<IngestFilesArgs> {
        use crate::profile::Profile;

        // Load profile
        let profile = Profile::load_profile(profile_name)?;

        // Clone args and apply profile values where CLI didn't override
        let mut merged_args = args.clone();

        // Apply database path if it wasn't explicitly set (check if it's still the default)
        if let Some(db_path) = profile.state_db_fs_path {
            // If args is using the default, replace with profile value
            if args.state_db_fs_path == "resource-surveillance.sqlite.db" {
                merged_args.state_db_fs_path = db_path;
            }
        }

        // Apply root path if using default "."
        if let Some(root_path) = profile.root_fs_path {
            if args.root_fs_path.len() == 1 && args.root_fs_path[0] == "." {
                merged_args.root_fs_path = vec![root_path];
            }
        }

        // Apply output format if not explicitly set on CLI
        if let Some(output_str) = profile.output {
            if args.output.is_none() {
                use resource_serde::cmd::OutputFormat;
                // Parse the string from profile to OutputFormat enum
                merged_args.output = Some(match output_str.to_lowercase().as_str() {
                    "json" => OutputFormat::Json,
                    "csv" => OutputFormat::Csv,
                    "table" => OutputFormat::Table,
                    "markdown" => OutputFormat::Markdown,
                    _ => {
                        anyhow::bail!("Invalid output format in profile: '{}'. Valid values: json, csv, table, markdown", output_str)
                    }
                });
            }
        }

        // Note: quiet is a global CLI flag, not in IngestFilesArgs

        Ok(merged_args)
    }

    fn apply_profile_to_imap_args(
        &self,
        args: &IngestImapArgs,
        profile_name: &str,
    ) -> anyhow::Result<IngestImapArgs> {
        use crate::profile::Profile;

        // Load profile
        let profile = Profile::load_profile(profile_name)?;

        // Clone args and apply profile values where CLI didn't override
        let mut merged_args = args.clone();

        // Apply database path if it wasn't explicitly set (check if it's still the default)
        if let Some(db_path) = profile.state_db_fs_path {
            // If args is using the default, replace with profile value
            if args.state_db_fs_path == "resource-surveillance.sqlite.db" {
                merged_args.state_db_fs_path = db_path;
            }
        }

        Ok(merged_args)
    }

    fn apply_profile_to_tasks_args(
        &self,
        args: &IngestTasksArgs,
        profile_name: &str,
    ) -> anyhow::Result<IngestTasksArgs> {
        use crate::profile::Profile;

        // Load profile
        let profile = Profile::load_profile(profile_name)?;

        // Clone args and apply profile values where CLI didn't override
        let mut merged_args = args.clone();

        // Apply database path if it wasn't explicitly set (check if it's still the default)
        if let Some(db_path) = profile.state_db_fs_path {
            // If args is using the default, replace with profile value
            if args.state_db_fs_path == "resource-surveillance.sqlite.db" {
                merged_args.state_db_fs_path = db_path;
            }
        }

        // Apply output format if not explicitly set on CLI
        if let Some(output_str) = profile.output {
            if args.output.is_none() {
                merged_args.output = Some(Profile::parse_output_format(&output_str)?);
            }
        }

        Ok(merged_args)
    }

    // #[autometrics]
    pub async fn execute(
        &self,
        cli: &super::Cli,
        args: &IngestArgs,
        lifecycle_sql: Option<Script>,
    ) -> anyhow::Result<()> {
        match &args.command {
            IngestCommands::Files(ifa) => {
                // Apply profile if specified
                let ifa = if let Some(profile_name) = &ifa.profile {
                    self.apply_profile_to_ingest_args(ifa, profile_name)?
                } else {
                    ifa.clone()
                };

                if ifa.dry_run {
                    self.files_dry_run(cli, &ifa.root_fs_path, &ifa)
                } else {
                    self.files(cli, &ifa, lifecycle_sql.clone()).await
                }
            }
            IngestCommands::Tasks(ifa) => {
                // Apply profile if specified
                let ifa = if let Some(profile_name) = &ifa.profile {
                    self.apply_profile_to_tasks_args(ifa, profile_name)?
                } else {
                    ifa.clone()
                };
                self.tasks(cli, &ifa, lifecycle_sql.clone())
            }
            IngestCommands::Imap(ima) => {
                // Apply profile if specified
                let ima = if let Some(profile_name) = &ima.profile {
                    self.apply_profile_to_imap_args(ima, profile_name)?
                } else {
                    ima.clone()
                };
                ingest::ingest_imap(&ima, lifecycle_sql.clone(), cli.debug).await
            }
        }
    }

    async fn files(
        &self,
        cli: &super::Cli,
        args: &IngestFilesArgs,
        lifecycle_sql: Option<Script>,
    ) -> anyhow::Result<()> {
        match ingest::ingest_files(cli.debug, args, lifecycle_sql, args.sqlite_dyn_extn.clone()).await {
            Ok(ingest_session_id) => {
                // Determine output format: new --output flag takes precedence, otherwise fall back to old flags
                let output_format = args.output.as_ref()
                    .or(if args.stats_json {
                        Some(&resource_serde::cmd::OutputFormat::Json)
                    } else if args.stats {
                        Some(&resource_serde::cmd::OutputFormat::Table)
                    } else {
                        None
                    });

                if let Some(format) = output_format {
                    use resource_serde::cmd::OutputFormat;

                    // only export the path if there's more than one
                    let sql = if args.root_fs_path.len() > 1 || matches!(format, OutputFormat::Json | OutputFormat::Csv) {
                        r"SELECT root_path as 'Path',
                                 file_extension as 'Extn',
                                 total_file_count AS 'Count',
                                 file_count_with_content AS 'Content',
                                 file_count_with_frontmatter AS 'Frontmatter'
                            FROM ur_ingest_session_files_stats
                           WHERE ur_ingest_session_id = ?"
                    } else {
                        r"SELECT file_extension as 'Extn',
                                 total_file_count AS 'Count',
                                 file_count_with_content AS 'Content',
                                 file_count_with_frontmatter AS 'Frontmatter'
                            FROM ur_ingest_session_files_stats
                           WHERE ur_ingest_session_id = ?"
                    };

                    let dbc = DbConn::open(&args.state_db_fs_path, cli.debug)?;
                    match format {
                        OutputFormat::Json => {
                            let value = dbc.query_result_as_json_value(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            println!("{}", serde_json::to_string_pretty(&value)?);
                        }
                        OutputFormat::Csv => {
                            // Convert JSON to CSV format
                            let value = dbc.query_result_as_json_value(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            if let serde_json::Value::Array(ref rows) = value {
                                if let Some(serde_json::Value::Object(obj)) = rows.first() {
                                    // Print header
                                    let headers: Vec<_> = obj.keys().map(|s| s.as_str()).collect();
                                    println!("{}", headers.join(","));

                                    // Print rows
                                    for row in rows {
                                        if let serde_json::Value::Object(row_obj) = row {
                                            let values: Vec<String> = headers.iter()
                                                .map(|h| {
                                                    row_obj.get(*h)
                                                        .map(|v| match v {
                                                            serde_json::Value::String(s) => format!("\"{}\"", s.replace("\"", "\"\"")),
                                                            serde_json::Value::Number(n) => n.to_string(),
                                                            serde_json::Value::Null => String::new(),
                                                            _ => v.to_string(),
                                                        })
                                                        .unwrap_or_default()
                                                })
                                                .collect();
                                            println!("{}", values.join(","));
                                        }
                                    }
                                }
                            }
                        }
                        OutputFormat::Table => {
                            let table = dbc.query_result_as_formatted_table(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            println!(
                                "\n==> `ur_ingest_session_files_stats` for session ID '{ingest_session_id}':\n{table}"
                            )
                        }
                        OutputFormat::Markdown => {
                            // Convert JSON to Markdown table format with aligned columns
                            let value = dbc.query_result_as_json_value(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            if let serde_json::Value::Array(ref rows) = value {
                                if let Some(serde_json::Value::Object(obj)) = rows.first() {
                                    let headers: Vec<_> = obj.keys().map(|s| s.as_str()).collect();

                                    // Collect all row data
                                    let mut all_rows: Vec<Vec<String>> = Vec::new();
                                    for row in rows {
                                        if let serde_json::Value::Object(row_obj) = row {
                                            let values: Vec<String> = headers.iter()
                                                .map(|h| {
                                                    row_obj.get(*h)
                                                        .map(|v| match v {
                                                            serde_json::Value::String(s) => s.to_string(),
                                                            serde_json::Value::Number(n) => n.to_string(),
                                                            serde_json::Value::Null => String::new(),
                                                            _ => v.to_string(),
                                                        })
                                                        .unwrap_or_default()
                                                })
                                                .collect();
                                            all_rows.push(values);
                                        }
                                    }

                                    // Calculate column widths
                                    let mut col_widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
                                    for row in &all_rows {
                                        for (i, val) in row.iter().enumerate() {
                                            if val.len() > col_widths[i] {
                                                col_widths[i] = val.len();
                                            }
                                        }
                                    }

                                    println!("\n==> `ur_ingest_session_files_stats` for session ID '{ingest_session_id}':");

                                    // Print header with padding
                                    let header_parts: Vec<String> = headers.iter()
                                        .enumerate()
                                        .map(|(i, h)| format!("{:width$}", h, width = col_widths[i]))
                                        .collect();
                                    println!("| {} |", header_parts.join(" | "));

                                    // Print separator with proper dash count
                                    let separator_parts: Vec<String> = col_widths.iter()
                                        .map(|w| "-".repeat(*w))
                                        .collect();
                                    println!("| {} |", separator_parts.join(" | "));

                                    // Print rows with padding
                                    for row in all_rows {
                                        let row_parts: Vec<String> = row.iter()
                                            .enumerate()
                                            .map(|(i, v)| format!("{:width$}", v, width = col_widths[i]))
                                            .collect();
                                        println!("| {} |", row_parts.join(" | "));
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(())
            }
            Err(err) => Err(err),
        }
    }

    fn tasks(
        &self,
        cli: &super::Cli,
        args: &IngestTasksArgs,
        lifecycle_sql: Option<Script>,
    ) -> anyhow::Result<()> {
        match ingest::ingest_tasks(cli.debug, args, lifecycle_sql, None) {
            Ok(ingest_session_id) => {
                // Determine output format: new --output flag takes precedence, otherwise fall back to old flags
                let output_format = args.output.as_ref()
                    .or(if args.stats_json {
                        Some(&resource_serde::cmd::OutputFormat::Json)
                    } else if args.stats {
                        Some(&resource_serde::cmd::OutputFormat::Table)
                    } else {
                        None
                    });

                if let Some(format) = output_format {
                    use resource_serde::cmd::OutputFormat;

                    let sql = r#"
                        SELECT ur_status as 'Status',
                            nature as 'Nature',
                            total_file_count as 'Count',
                            file_count_with_content as 'Content',
                            file_count_with_frontmatter as 'Frontmatter'
                         FROM ur_ingest_session_tasks_stats_latest
                        WHERE ur_ingest_session_id = ?"#;

                    let dbc = DbConn::open(&args.state_db_fs_path, cli.debug)?;
                    match format {
                        OutputFormat::Json => {
                            let value = dbc.query_result_as_json_value(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            info!("{}", serde_json::to_string_pretty(&value)?);
                        }
                        OutputFormat::Csv => {
                            // Convert JSON to CSV format
                            let value = dbc.query_result_as_json_value(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            if let serde_json::Value::Array(ref rows) = value {
                                if let Some(serde_json::Value::Object(obj)) = rows.first() {
                                    // Print header
                                    let headers: Vec<_> = obj.keys().map(|s| s.as_str()).collect();
                                    info!("{}", headers.join(","));

                                    // Print rows
                                    for row in rows {
                                        if let serde_json::Value::Object(row_obj) = row {
                                            let values: Vec<String> = headers.iter()
                                                .map(|h| {
                                                    row_obj.get(*h)
                                                        .map(|v| match v {
                                                            serde_json::Value::String(s) => format!("\"{}\"", s.replace("\"", "\"\"")),
                                                            serde_json::Value::Number(n) => n.to_string(),
                                                            serde_json::Value::Null => String::new(),
                                                            _ => v.to_string(),
                                                        })
                                                        .unwrap_or_default()
                                                })
                                                .collect();
                                            info!("{}", values.join(","));
                                        }
                                    }
                                }
                            }
                        }
                        OutputFormat::Table => {
                            let table = dbc.query_result_as_formatted_table(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            info!(
                                "\n==> `ur_ingest_session_tasks_stats` for session ID '{}':\n{}",
                                ingest_session_id, table
                            )
                        }
                        OutputFormat::Markdown => {
                            // Convert JSON to Markdown table format
                            let value = dbc.query_result_as_json_value(
                                sql,
                                rusqlite::params![ingest_session_id],
                            )?;
                            if let serde_json::Value::Array(ref rows) = value {
                                if let Some(serde_json::Value::Object(obj)) = rows.first() {
                                    // Print header
                                    let headers: Vec<_> = obj.keys().map(|s| s.as_str()).collect();
                                    info!("\n==> `ur_ingest_session_tasks_stats` for session ID '{}':", ingest_session_id);
                                    info!("| {} |", headers.join(" | "));
                                    info!("|{}|", headers.iter().map(|_| "---").collect::<Vec<_>>().join("|"));

                                    // Print rows
                                    for row in rows {
                                        if let serde_json::Value::Object(row_obj) = row {
                                            let values: Vec<String> = headers.iter()
                                                .map(|h| {
                                                    row_obj.get(*h)
                                                        .map(|v| match v {
                                                            serde_json::Value::String(s) => s.to_string(),
                                                            serde_json::Value::Number(n) => n.to_string(),
                                                            serde_json::Value::Null => String::new(),
                                                            _ => v.to_string(),
                                                        })
                                                        .unwrap_or_default()
                                                })
                                                .collect();
                                            info!("| {} |", values.join(" | "));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(())
            }
            Err(err) => Err(err),
        }
    }

    fn files_dry_run(
        &self,
        cli: &super::Cli,
        root_fs_path: &[String],
        _args: &IngestFilesArgs,
    ) -> anyhow::Result<()> {
        // Filter out non-existent paths and warn about them
        let mut valid_paths = Vec::new();
        for path in root_fs_path {
            if std::path::Path::new(path).exists() {
                valid_paths.push(path.clone());
            } else if cli.debug > 0 {
                eprintln!("Warning: Path '{path}' does not exist, skipping from dry-run analysis");
            }
        }
        
        // If no valid paths, show a message and return
        if valid_paths.is_empty() {
            println!("No valid paths found for analysis.");
            return Ok(());
        }
        
        let classifier = EncounterableResourcePathClassifier::default();
        let wd_resources =
            ResourcesCollection::from_walk_dir(&valid_paths, &classifier, &None::<HashMap<_, _>>);
        let si_resources =
            ResourcesCollection::from_smart_ignore(&valid_paths, &classifier, None, false);
        let vfs_pfs_resources =
            ResourcesCollection::from_vfs_physical_fs(&valid_paths, &classifier, None);

        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL_CONDENSED)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec!["", "WalkDir", "SmartIgnore", "VFS_PFS", "Rule(s)"]);
        table
            .column_mut(1)
            .expect("Our table has two columns")
            .set_cell_alignment(CellAlignment::Right);
        table
            .column_mut(2)
            .expect("Our table has three columns")
            .set_cell_alignment(CellAlignment::Right);
        table
            .column_mut(3)
            .expect("Our table has three columns")
            .set_cell_alignment(CellAlignment::Right);

        table.add_row(vec![
            Cell::new("Encounterable Resources"),
            Cell::new(wd_resources.encounterable.len().to_string()),
            Cell::new(si_resources.encounterable.len().to_string()),
            Cell::new(vfs_pfs_resources.encounterable.len().to_string()),
            Cell::new("Files surveilr could potentially handle"),
        ]);
        table.add_row(vec![
            Cell::new("Ignored via filename Regex"),
            Cell::new(wd_resources.ignored().count().to_string()),
            Cell::new(si_resources.ignored().count().to_string()),
            Cell::new(vfs_pfs_resources.ignored().count().to_string()),
        ]);
        table.add_row(vec![
            Cell::new("Available"),
            Cell::new(wd_resources.not_ignored().count().to_string()),
            Cell::new(si_resources.not_ignored().count().to_string()),
            Cell::new(vfs_pfs_resources.not_ignored().count().to_string()),
            Cell::new("All files not ignored via filename Regex"),
        ]);
        table.add_row(vec![
            "Encountered Resources",
            &wd_resources
                .encountered()
                .filter(|crs| !matches!(crs, EncounteredResource::Ignored(_, _)))
                .count()
                .to_string(),
            &si_resources
                .encountered()
                .filter(|crs| !matches!(crs, EncounteredResource::Ignored(_, _)))
                .count()
                .to_string(),
            &vfs_pfs_resources
                .encountered()
                .filter(|crs| !matches!(crs, EncounteredResource::Ignored(_, _)))
                .count()
                .to_string(),
            "Files surveilr knows how to handle",
        ]);

        let wd_uniform_resources: Vec<_> = wd_resources
            .uniform_resources()
            .filter_map(Result::ok)
            .collect();
        let si_uniform_resources: Vec<_> = si_resources
            .uniform_resources()
            .filter_map(Result::ok)
            .collect();
        let vfs_pfs_uniform_resources: Vec<_> = vfs_pfs_resources
            .uniform_resources()
            .filter_map(Result::ok)
            .collect();

        table.add_row(vec![
            "Potential Uniform Resources",
            &wd_resources.uniform_resources().count().to_string(),
            &si_resources.uniform_resources().count().to_string(),
            &vfs_pfs_resources.uniform_resources().count().to_string(),
        ]);
        table.add_row(vec![
            Cell::new("Ok").set_alignment(CellAlignment::Right),
            Cell::new(wd_uniform_resources.len().to_string()),
            Cell::new(si_uniform_resources.len().to_string()),
            Cell::new(vfs_pfs_uniform_resources.len().to_string()),
            Cell::new("Files surveilr can construct Uniform Resources for"),
        ]);
        table.add_row(vec![
            Cell::new("Err").set_alignment(CellAlignment::Right),
            Cell::new(
                wd_resources
                    .uniform_resources()
                    .filter(|ur| ur.is_err())
                    .count()
                    .to_string(),
            ),
            Cell::new(
                si_resources
                    .uniform_resources()
                    .filter(|ur| ur.is_err())
                    .count()
                    .to_string(),
            ),
            Cell::new(
                vfs_pfs_resources
                    .uniform_resources()
                    .filter(|ur| ur.is_err())
                    .count()
                    .to_string(),
            ),
            Cell::new("Files surveilr cannot construct Uniform Resources for"),
        ]);

        println!("{table}");

        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL_CONDENSED)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic)
            .set_header(vec!["", "WalkDir", "SmartIgnore", "VFS_PFS", "Rule(s)"]);
        table
            .column_mut(1)
            .expect("Our table has two columns")
            .set_cell_alignment(CellAlignment::Right);
        table
            .column_mut(2)
            .expect("Our table has three columns")
            .set_cell_alignment(CellAlignment::Right);
        table
            .column_mut(3)
            .expect("Our table has three columns")
            .set_cell_alignment(CellAlignment::Right);

        table.add_row(vec![
            Cell::new("Uniform Resources"),
            Cell::new(wd_uniform_resources.len().to_string()),
            Cell::new(si_uniform_resources.len().to_string()),
            Cell::new(vfs_pfs_uniform_resources.len().to_string()),
        ]);

        table.add_row(vec![
            Cell::new("Capturable Executables"),
            Cell::new(wd_resources.capturable_executables().count().to_string()),
            Cell::new(si_resources.capturable_executables().count().to_string()),
            Cell::new(
                vfs_pfs_resources
                    .capturable_executables()
                    .count()
                    .to_string(),
            ),
        ]);

        table.add_row(vec![
            Cell::new("Not Loadable"),
            Cell::new(
                wd_uniform_resources
                    .iter()
                    .filter(|ur| matches!(ur, UniformResource::Unknown(_, _)))
                    .count()
                    .to_string(),
            ),
            Cell::new(
                si_uniform_resources
                    .iter()
                    .filter(|ur| matches!(ur, UniformResource::Unknown(_, _)))
                    .count()
                    .to_string(),
            ),
            Cell::new(
                vfs_pfs_uniform_resources
                    .iter()
                    .filter(|ur| matches!(ur, UniformResource::Unknown(_, _)))
                    .count()
                    .to_string(),
            ),
            Cell::new("unknown `nature`"),
        ]);

        table.add_row(vec![
            Cell::new("Content text suppliers"),
            Cell::new(
                wd_resources
                    .encountered()
                    .filter(|crs| match crs {
                        EncounteredResource::Resource(cr, _) => cr.content_text_supplier.is_some(),
                        _ => false,
                    })
                    .count()
                    .to_string(),
            ),
            Cell::new(
                si_resources
                    .encountered()
                    .filter(|crs| match crs {
                        EncounteredResource::Resource(cr, _) => cr.content_text_supplier.is_some(),
                        _ => false,
                    })
                    .count()
                    .to_string(),
            ),
            Cell::new(
                vfs_pfs_resources
                    .encountered()
                    .filter(|crs| match crs {
                        EncounteredResource::Resource(cr, _) => cr.content_text_supplier.is_some(),
                        _ => false,
                    })
                    .count()
                    .to_string(),
            ),
        ]);

        let wd_natures = wd_uniform_resources
            .iter()
            .filter(|ur| !matches!(ur, UniformResource::Unknown(_, _)))
            .map(|ur| (ur.nature().clone().unwrap_or("UNKNOWN".to_string()), 1))
            .fold(HashMap::new(), |mut acc, (nature, count)| {
                *acc.entry(nature.clone()).or_insert(0) += count;
                acc
            });
        let si_natures = si_uniform_resources
            .iter()
            .filter(|ur| !matches!(ur, UniformResource::Unknown(_, _)))
            .map(|ur| (ur.nature().clone().unwrap_or("UNKNOWN".to_string()), 1))
            .fold(HashMap::new(), |mut acc, (nature, count)| {
                *acc.entry(nature.clone()).or_insert(0) += count;
                acc
            });
        let vps_pfs_natures = vfs_pfs_uniform_resources
            .iter()
            .filter(|ur| !matches!(ur, UniformResource::Unknown(_, _)))
            .map(|ur| (ur.nature().clone().unwrap_or("UNKNOWN".to_string()), 1))
            .fold(HashMap::new(), |mut acc, (nature, count)| {
                *acc.entry(nature.clone()).or_insert(0) += count;
                acc
            });

        let mut sorted_natures: Vec<_> = wd_natures
            .keys()
            .chain(si_natures.keys())
            .chain(vps_pfs_natures.keys())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        sorted_natures.sort();

        for nature in &sorted_natures {
            table.add_row(vec![
                Cell::new(nature).set_alignment(CellAlignment::Right),
                Cell::new(
                    wd_natures
                        .get(nature)
                        .map(|v| v.to_string())
                        .unwrap_or_else(String::new),
                )
                .set_alignment(CellAlignment::Right),
                Cell::new(
                    si_natures
                        .get(nature)
                        .map(|v| v.to_string())
                        .unwrap_or_else(String::new),
                )
                .set_alignment(CellAlignment::Right),
                Cell::new(
                    vps_pfs_natures
                        .get(nature)
                        .map(|v| v.to_string())
                        .unwrap_or_else(String::new),
                )
                .set_alignment(CellAlignment::Right),
            ]);
        }

        println!("\n{table}");

        Ok(())
    }

}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use resource_serde::cmd::{IngestArgs, IngestCommands, IngestFilesArgs};

    use crate::{ingest::Ingest, Cli};

    fn build_cli(subcmd: &str, root_fs_path: &str, dry_run: bool) -> Cli {
        let mut fixtures_dir = std::env::current_dir().expect("Failed to get current directory");
        fixtures_dir.push("support/test-fixtures");
        let mut args = vec![
            "surveilr",
            "ingest",
            subcmd,
            "-d",
            "functional-test-state.sqlite.db",
            "-r",
            root_fs_path,
        ];

        if dry_run {
            args.push("--dry-run")
        };

        Cli::parse_from(args)
    }

    #[tokio::test]
    async fn test_dry_run() {
        let mut fixtures_dir = std::env::current_dir().expect("Failed to get current directory");
        fixtures_dir.push("../../support/test-fixtures");

        let ingest_file_args = IngestFilesArgs {
            profile: None,
            dry_run: true,
            behavior: None,
            root_fs_path: vec![fixtures_dir.to_str().unwrap().to_string()],
            state_db_fs_path: "functional-test-state.sqlite.db".to_string(),
            state_db_init_sql: vec![],
            include_state_db_in_ingestion: false,
            stats: false,
            stats_json: false,
            save_behavior: None,
            tenant_id: None,
            tenant_name: None,
            csv_transform_auto: false,
            stream_large_files: false,
            sqlite_dyn_extn: vec![],
            watch: false,
            watch_ignore: vec![],
            watch_include: vec![],
            watch_debounce: 2,
            watch_concurrency: 4,
            capex_stdin_key: None,
            capex_stdin_sql: None,
            normalize_singer_timestamps: true,
            output: None,
        };

        let cli = build_cli(
            "files",
            ingest_file_args.root_fs_path.first().unwrap(),
            ingest_file_args.dry_run,
        );
        let ingest_cmd = IngestCommands::Files(ingest_file_args);
        let ingest = Ingest::default();
        let res = ingest
            .execute(
                &cli,
                &IngestArgs {
                    command: ingest_cmd.clone(),
                },
                None,
            )
            .await;
        assert!(res.is_ok());
    }

    #[tokio::test]
    async fn test_file_ingestion() {
        let mut fixtures_dir = std::env::current_dir().expect("Failed to get current directory");
        fixtures_dir.push("../../support/test-fixtures");

        let ingest_file_args = IngestFilesArgs {
            profile: None,
            dry_run: false,
            behavior: None,
            root_fs_path: vec![fixtures_dir.to_str().unwrap().to_string()],
            state_db_fs_path: "functional-test-state.sqlite.db".to_string(),
            state_db_init_sql: vec![],
            include_state_db_in_ingestion: false,
            stats: false,
            stats_json: false,
            save_behavior: None,
            tenant_id: None,
            tenant_name: None,
            csv_transform_auto: false,
            stream_large_files: false,
            sqlite_dyn_extn: vec![],
            watch: false,
            watch_ignore: vec![],
            watch_include: vec![],
            watch_debounce: 2,
            watch_concurrency: 4,
            capex_stdin_key: None,
            capex_stdin_sql: None,
            normalize_singer_timestamps: true,
            output: None,
        };

        let cli = build_cli(
            "files",
            ingest_file_args.root_fs_path.first().unwrap(),
            ingest_file_args.dry_run,
        );
        let ingest_cmd = IngestCommands::Files(ingest_file_args);
        let ingest = Ingest::default();
        let res = ingest
            .execute(
                &cli,
                &IngestArgs {
                    command: ingest_cmd.clone(),
                },
                None,
            )
            .await;
        assert!(res.is_ok());
    }
}
