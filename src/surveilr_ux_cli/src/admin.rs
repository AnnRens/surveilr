use anyhow::Context;
use resource_serde::models_polygenix;
use resource_serde::script::Script;
use rusqlite::Connection;
use serde_rusqlite::from_rows;
use std::collections::HashMap;
use tracing::error;
use tracing::info;

use resource::*;
use resource_serde::persist::*;

use resource_serde::cmd::*;

// Implement methods for `AdminCommands`, ensure that whether the commands
// are called from CLI or natively within Rust, all the calls remain ergonomic.
#[derive(Debug, Default)]
pub struct Admin {}

impl Admin {
    // #[autometrics]
    pub fn execute(&self, args: &AdminArgs, lifecycle_sql: Option<Script>) -> anyhow::Result<()> {
        // Apply profile if specified
        let args = if let Some(profile_name) = self.extract_profile_from_command(&args.command) {
            self.apply_profile_to_admin_args(args, profile_name)?
        } else {
            args.clone()
        };

        match &args.command {
            AdminCommands::Init {
                state_db_fs_path,
                state_db_init_sql,
                remove_existing_first,
                with_device,
                ..
            } => self.init(
                state_db_fs_path,
                state_db_init_sql,
                *remove_existing_first,
                *with_device,
                None,
                lifecycle_sql.clone(),
            ),
            AdminCommands::Merge(ama) => self.merge(ama, lifecycle_sql.clone()),
            AdminCommands::CliHelpMd => self.cli_help_markdown(),
            AdminCommands::Test(test_args) => {
                // test_args.command.execute(cli, args, test_args)
                AdminTest::new().execute(&args, test_args, lifecycle_sql)
            }
            AdminCommands::Credentials(creds) => self.credentials(&creds.command),
        }
    }

    fn extract_profile_from_command<'a>(&self, cmd: &'a AdminCommands) -> Option<&'a str> {
        match cmd {
            AdminCommands::Init { profile, .. } => profile.as_deref(),
            AdminCommands::Test(test_args) => {
                match &test_args.command {
                    AdminTestCommands::Classifiers { profile, .. } => profile.as_deref(),
                }
            }
            _ => None,
        }
    }

    fn apply_profile_to_admin_args(
        &self,
        args: &AdminArgs,
        profile_name: &str,
    ) -> anyhow::Result<AdminArgs> {
        use crate::profile::Profile;

        // Load profile
        let profile = Profile::load_profile(profile_name)?;

        // Clone args and reconstruct the enum with merged values
        let merged_command = match &args.command {
            AdminCommands::Init {
                profile: _,
                state_db_fs_path,
                state_db_init_sql,
                remove_existing_first,
                with_device,
            } => {
                // Apply database path if it wasn't explicitly set
                let merged_db_path = if let Some(db_path) = &profile.state_db_fs_path {
                    if state_db_fs_path == "resource-surveillance.sqlite.db" {
                        db_path.clone()
                    } else {
                        state_db_fs_path.clone()
                    }
                } else {
                    state_db_fs_path.clone()
                };

                AdminCommands::Init {
                    profile: Some(profile_name.to_string()),
                    state_db_fs_path: merged_db_path,
                    state_db_init_sql: state_db_init_sql.clone(),
                    remove_existing_first: *remove_existing_first,
                    with_device: *with_device,
                }
            }
            AdminCommands::Test(test_args) => {
                let merged_test_command = match &test_args.command {
                    AdminTestCommands::Classifiers {
                        profile: _,
                        state_db_fs_path,
                        state_db_init_sql,
                        builtins,
                    } => {
                        // Apply database path if it wasn't explicitly set
                        let merged_db_path = if let Some(db_path) = &profile.state_db_fs_path {
                            if state_db_fs_path == "resource-surveillance.sqlite.db" {
                                db_path.clone()
                            } else {
                                state_db_fs_path.clone()
                            }
                        } else {
                            state_db_fs_path.clone()
                        };

                        AdminTestCommands::Classifiers {
                            profile: Some(profile_name.to_string()),
                            state_db_fs_path: merged_db_path,
                            state_db_init_sql: state_db_init_sql.clone(),
                            builtins: *builtins,
                        }
                    }
                };

                AdminCommands::Test(AdminTestArgs {
                    command: merged_test_command,
                })
            }
            other => other.clone(),
        };

        Ok(AdminArgs {
            command: merged_command,
        })
    }

    // #[autometrics]
    fn init(
        &self,
        db_fs_path: &String,
        db_init_sql_globs: &[String],
        remove_existing_first: bool,
        with_device: bool,
        sql_script: Option<&str>,
        lifecycle_sql: Option<Script>,
    ) -> anyhow::Result<()> {
        println!("Initializing {db_fs_path}");

        if remove_existing_first {
            match std::fs::remove_file(db_fs_path) {
                Ok(_) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => error!("[AdminCommands::init] deleting {}: {}", db_fs_path, err),
            }
        }

        let mut dbc = DbConn::new(db_fs_path, 0, None)
            .with_context(|| format!("[AdminCommands::init] SQLite database {db_fs_path}"))?;

        // Disable foreign keys
        dbc.toggle_foreign_keys(false)
            .with_context(|| "[AdminCommands::init] failed to turn off foreign keys constraints")?;

        let tx = dbc
            .init(Some(db_init_sql_globs), lifecycle_sql)
            .with_context(|| format!("[AdminCommands::init] init transaction {db_fs_path}"))?;

        if with_device {
            // insert the device or, if it exists, get its current ID and name
            let (device_id, device_name) =
                upserted_device(&tx, &common::DEVICE).with_context(|| {
                    format!(
                        "[AdminCommands::init] upserted_device {} in {}",
                        common::DEVICE.name,
                        db_fs_path
                    )
                })?;

            println!(
                "Initialized {db_fs_path} with device {device_name} ({device_id})"
            );
        }

        let result = match sql_script {
            Some(sql_script) => match tx.execute_batch(sql_script) {
                Ok(_) => Ok(()),
                Err(err) => Err(err.into()),
            },
            None => Ok(()),
        };

        tx.commit()
            .with_context(|| format!("[AdminCommands::init] transaction commit {db_fs_path}"))?;

        dbc.toggle_foreign_keys(true)
            .with_context(|| "[AdminCommands::init] failed to turn on foreign keys constraints")?;

        result
    }

    fn cli_help_markdown(&self) -> anyhow::Result<()> {
        clap_markdown::print_help_markdown::<super::Cli>();
        Ok(())
    }

    fn merge(
        &self,
        args: &AdminMergeArgs,
        lifecycle_sql: Option<Script>,
    ) -> Result<(), anyhow::Error> {
        // Get absolute path of target database for accurate comparison
        // If canonicalize fails (file doesn't exist), get absolute path from current dir
        let target_db_canonical = std::fs::canonicalize(&args.state_db_fs_path)
            .unwrap_or_else(|_| {
                std::env::current_dir()
                    .unwrap_or_default()
                    .join(&args.state_db_fs_path)
            });

        let mut ignore_candidates = args.ignore_candidates.to_vec();
        ignore_candidates.push(args.state_db_fs_path.clone());

        let mut ignore_globset = globset::GlobSetBuilder::new();
        for db_ignore_path in ignore_candidates {
            match globset::GlobBuilder::new(&db_ignore_path)
                .literal_separator(true)
                .build()
            {
                Ok(glob) => {
                    let _ = ignore_globset.add(glob);
                }
                Err(err) => {
                    error!(
                        "[AdminCommands::merge] invalid ignore glob {}: {}",
                        db_ignore_path, err
                    );
                    continue;
                }
            }
        }
        let ignore_globset = ignore_globset.build().unwrap();

        let mut db_paths: Vec<String> = Vec::new();
        for db_glob in &args.candidates {
            for entry in glob::glob(db_glob).expect("Failed to read glob pattern") {
                match entry {
                    Ok(path) => {
                        // Canonicalize candidate path for comparison
                        let candidate_canonical = std::fs::canonicalize(&path)
                            .unwrap_or_else(|_| path.clone());

                        // Explicitly exclude target database by direct path comparison
                        if candidate_canonical == target_db_canonical {
                            info!(
                                "[AdminCommands::merge] Excluding target database from candidates: {:?}",
                                path
                            );
                            continue;
                        }

                        // Also check against ignore patterns
                        if !ignore_globset.is_match(&path) {
                            db_paths.push(path.to_str().unwrap().to_owned());
                        }
                    }
                    Err(e) => error!(
                        "[AdminCommands::merge_sql] glob '{}' error {:?}",
                        db_glob, e
                    ),
                }
            }
        }

        // Check if any candidate databases were found
        if db_paths.is_empty() {
            println!("No candidate databases matched:");
            for pattern in &args.candidates {
                println!("  {}", pattern);
            }
            return Ok(());
        }

        let mut sql_script = String::from("");

        for db_path in &db_paths {
            let db_path_sql_identifier = common::format::to_sql_friendly_identifier(db_path);
            sql_script.push_str(
                format!(
                    "ATTACH DATABASE '{db_path}' AS {db_path_sql_identifier};\n"
                )
                .as_str(),
            );
        }
        sql_script.push('\n');

        let mut dynamic_merge_tables: HashMap<String, String> = HashMap::new();
        {
            for db_path in &db_paths {
                let conn = Connection::open(db_path)?;

                let mut regex_patterns = args.table_name_patterns.clone();
                regex_patterns.push("uniform_resource_%".to_string());

                let mut sql_query =
                    String::from("SELECT name, sql FROM sqlite_master WHERE type='table' AND (");
                let mut conditions: Vec<String> = Vec::new();

                for pattern in regex_patterns {
                    conditions.push(format!("name LIKE '{pattern}'"));
                }

                sql_query.push_str(&conditions.join(" OR "));
                sql_query.push_str(") AND name != 'uniform_resource_transform'");

                let mut stmt = conn.prepare(&sql_query)?;
                let table_info_iter = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;

                for table_info in table_info_iter {
                    let (table_name, create_table_sql): (String, String) = table_info?;

                    // Skip virtual tables by checking for "CREATE VIRTUAL TABLE" in the SQL statement
                    if create_table_sql
                        .to_uppercase()
                        .contains("CREATE VIRTUAL TABLE")
                    {
                        println!("Skipping virtual table '{table_name}'");
                        continue;
                    }

                    // sql_script.push_str(&format!("DROP TABLE IF EXISTS {};\n", table_name));

                    let modified_create_sql = create_table_sql
                        .replace("CREATE TABLE", "CREATE TABLE IF NOT EXISTS")
                        .replace("CREATE VIRTUAL TABLE", "CREATE VIRTUAL TABLE IF NOT EXISTS");

                    dynamic_merge_tables.insert(table_name.clone(), modified_create_sql);
                }
            }
        }

        // Add CREATE TABLE statements once after collecting all unique tables
        for create_sql in dynamic_merge_tables.values() {
            sql_script.push_str(&format!("{create_sql};\n"));
        }

        // Begin transaction for all INSERT operations (only for dry-run/sql-only output)
        // When actually executing, transactions are managed by the execution code
        if args.dry_run || args.sql_only {
            sql_script.push_str("\nBEGIN TRANSACTION;\n\n");
        }

        let mut merge_tables: Vec<String> = vec![
            "device".into(),
            "behavior".into(),
            "ur_ingest_session".into(),
            "ur_ingest_session_fs_path".into(),
            "uniform_resource".into(),
            "uniform_resource_transform".into(),
            "ur_ingest_session_fs_path_entry".into(),
            "device_party_relationship".into(),
            "organization".into(),
            "organization_role".into(),
            "organization_role_type".into(),
            "party".into(),
            "party_relation_type".into(),
            "party_type".into(),
            "person".into(),
            "ur_ingest_session_imap_account".into(),
            "ur_ingest_session_imap_acct_folder".into(),
            "ur_ingest_session_imap_acct_folder_message".into(),
            "ur_ingest_session_attachment".into(),
            "ur_ingest_session_osquery_ms_log".into(),
            "orchestration_nature".into(),
            "orchestration_session".into(),
            "orchestration_session_entry".into(),
            "orchestration_session_exec".into(),
            "orchestration_session_issue".into(),
            "orchestration_session_issue_relation".into(),
            "orchestration_session_log".into(),
            "orchestration_session_state".into(),
            "surveilr_osquery_ms_node".into(),
            "surveilr_osquery_ms_distributed_query".into(),
            "surveilr_osquery_ms_distributed_result".into(),
            "surveilr_osquery_ms_carve".into(),
            "surveilr_osquery_ms_carved_extracted_file".into(),

        ];
        merge_tables.extend(dynamic_merge_tables.keys().cloned());

        for db_path in &db_paths {
            let conn = rusqlite::Connection::open(db_path)?;

            for merge_table in &merge_tables {
                let mut stmt = conn.prepare(&format!(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name='{merge_table}'"
                ))?;
                let table_exists: Result<String, _> = stmt.query_row([], |row| row.get(0));

                if table_exists.is_ok() {
                    let db_path_sql_identifier =
                        common::format::to_sql_friendly_identifier(db_path);
                    sql_script.push_str(
                        format!(
                            "INSERT OR IGNORE INTO {merge_table} SELECT * FROM {db_path_sql_identifier}.{merge_table};\n"
                        )
                        .as_str(),
                    );
                }
            }
            sql_script.push('\n');
        }

        // Commit transaction after all INSERT operations (only for dry-run/sql-only output)
        if args.dry_run || args.sql_only {
            sql_script.push_str("COMMIT;\n\n");
        }

        if args.detach_on_exit {
            for db_path in &db_paths {
                let db_path_sql_identifier = common::format::to_sql_friendly_identifier(db_path);
                sql_script
                    .push_str(format!("DETACH DATABASE {db_path_sql_identifier};\n").as_str());
            }
        }

        // Check both --dry-run (new) and --sql-only (deprecated) for backwards compatibility
        if args.dry_run || args.sql_only {
            println!("{sql_script}");
            Ok(())
        } else {
            self.init(
                &args.state_db_fs_path,
                &args.state_db_init_sql,
                args.remove_existing_first,
                false,
                None,  
                lifecycle_sql.clone(),
            )?;
            
            let target_conn = Connection::open(&args.state_db_fs_path)?;
            
            for db_path in &db_paths {
                let source_conn = Connection::open(db_path)?;
                
                for merge_table in &merge_tables {
                    let source_table_exists: bool = source_conn.prepare(&format!(
                        "SELECT name FROM sqlite_master WHERE type='table' AND name='{merge_table}'"
                    ))?.exists([])?;
                    
                    if !source_table_exists {
                        continue; 
                    }
                    
                    let target_table_exists: bool = target_conn.prepare(&format!(
                        "SELECT name FROM sqlite_master WHERE type='table' AND name='{merge_table}'"
                    ))?.exists([])?;
                    
                    if !target_table_exists {
                        continue;  
                    }
                    
                    let mut stmt = source_conn.prepare(&format!("PRAGMA table_info({merge_table})"))?;
                    let source_columns: Vec<(String, String)> = stmt.query_map([], |row| {
                        let name: String = row.get(1)?;
                        let column_type: String = row.get(2)?;
                        Ok((name, column_type))
                    })?.collect::<Result<Vec<_>, _>>()?;
                    
                    let mut stmt = target_conn.prepare(&format!("PRAGMA table_info({merge_table})"))?;
                    let target_columns_vec: Vec<(String, String)> = stmt.query_map([], |row| {
                        let name: String = row.get(1)?;
                        let column_type: String = row.get(2)?;
                        Ok((name, column_type))
                    })?.collect::<Result<Vec<_>, _>>()?;
                    
                    let target_columns: HashMap<String, String> = target_columns_vec.into_iter().collect();
                    
                    for (col_name, col_type) in source_columns {
                        if !target_columns.contains_key(&col_name) {
                            println!("Adding missing column '{col_name}' to table '{merge_table}'");
                            
                            let alter_sql = format!(
                                "ALTER TABLE {merge_table} ADD COLUMN {col_name} {col_type}"
                            );
                            
                            match target_conn.execute(&alter_sql, []) {
                                Ok(_) => println!("Column added successfully"),
                                Err(e) => {
                                    println!("Warning: Error adding column: {e}");
                                }
                            }
                        }
                    }
                }
            }
            
            for db_path in &db_paths {
                let source_conn = Connection::open(db_path)?;
                let db_path_sql_identifier = common::format::to_sql_friendly_identifier(db_path);
                
                for merge_table in &merge_tables {
                    let table_exists: bool = source_conn.prepare(&format!(
                        "SELECT name FROM sqlite_master WHERE type='table' AND name='{merge_table}'"
                    ))?.exists([])?;
                    
                    if table_exists {
                        let mut stmt = source_conn.prepare(&format!("PRAGMA table_info({merge_table})"))?;
                        let source_columns: Vec<String> = stmt.query_map([], |row| {
                            let name: String = row.get(1)?;
                            Ok(name)
                        })?.collect::<Result<Vec<_>, _>>()?;
                        
                        let mut stmt = target_conn.prepare(&format!("PRAGMA table_info({merge_table})"))?;
                        let target_columns: Vec<String> = stmt.query_map([], |row| {
                            let name: String = row.get(1)?;
                            Ok(name)
                        })?.collect::<Result<Vec<_>, _>>()?;
                        
                        let common_columns: Vec<String> = source_columns.iter()
                            .filter(|c| target_columns.contains(c))
                            .cloned()
                            .collect();
                        
                        if common_columns.is_empty() {
                            continue;
                        }
                        
                        let quoted_columns: Vec<String> = common_columns.iter()
                            .map(|col| {
                                let reserved_keywords = ["from", "to", "table", "order", "group", "by", "where", 
                                                        "select", "insert", "update", "delete", "join", "limit", 
                                                        "offset", "having", "case", "when", "then", "else", "end"];
                                
                                if reserved_keywords.contains(&col.to_lowercase().as_str()) {
                                    format!("\"{col}\"")  
                                } else {
                                    col.clone()
                                }
                            })
                            .collect();
                        
                        let pattern = format!(
                            "INSERT OR IGNORE INTO {merge_table} SELECT * FROM {db_path_sql_identifier}.{merge_table}"
                        );
                        
                        let replacement = format!(
                            "INSERT OR IGNORE INTO {} ({}) SELECT {} FROM {}.{}",
                            merge_table,
                            quoted_columns.join(", "),  
                            quoted_columns.join(", "),  
                            db_path_sql_identifier,
                            merge_table
                        );
                        
                        sql_script = sql_script.replace(&pattern, &replacement);
                    }
                }
            }
            
            self.init(
                &args.state_db_fs_path,
                &args.state_db_init_sql,
                false, 
                false,
                Some(sql_script.as_str()),
                lifecycle_sql,
            )
        }
    }
    fn credentials(&self, cmd: &CredentialsCommands) -> anyhow::Result<()> {
        match cmd {
            CredentialsCommands::Microsoft365 {
                client_id,
                client_secret,
                redirect_uri,
                env,
                export,
            } => {
                if *env {
                    println!("MICROSOFT_365_CLIENT_ID={client_id}");
                    println!("MICROSOFT_365_CLIENT_SECRET={client_secret}");
                    if let Some(url) = redirect_uri {
                        println!("MICROSOFT_365_CLIENT_REDIRECT_URI={url}")
                    }
                }

                if *export {
                    println!("export MICROSOFT_365_CLIENT_ID={client_id}");
                    println!("export MICROSOFT_365_CLIENT_SECRET={client_secret}");
                    if let Some(url) = redirect_uri {
                        println!("export MICROSOFT_365_CLIENT_REDIRECT_URI={url}")
                    }
                }
            }
        }
        Ok(())
    }
}

struct AdminTest {}

impl AdminTest {
    pub fn new() -> AdminTest {
        AdminTest {}
    }

    // #[autometrics]
    pub fn execute(
        &self,
        parent_args: &AdminArgs,
        cmd_args: &AdminTestArgs,
        lifecycle_sql: Option<Script>,
    ) -> anyhow::Result<()> {
        match &cmd_args.command {
            AdminTestCommands::Classifiers {
                state_db_fs_path,
                state_db_init_sql,
                builtins,
                ..
            } => self.classifiers(
                parent_args,
                cmd_args,
                state_db_fs_path.as_ref(),
                state_db_init_sql.as_ref(),
                *builtins,
                lifecycle_sql,
            ),
        }
    }

    pub fn classifiers(
        &self,
        _parent_args: &AdminArgs,
        _cmd_args: &AdminTestArgs,
        state_db_fs_path: &str,
        state_db_init_sql: &[String],
        builtins: bool,
        lifecycle_sql: Option<Script>,
    ) -> anyhow::Result<()> {
        if builtins {
            let classifier: EncounterableResourcePathClassifier = Default::default();
            let (flaggables, rewrite) = classifier.as_formatted_tables();
            info!("{flaggables}\n");
            info!("{rewrite}\n");
            return Ok(());
        }

        let mut dbc = DbConn::new(state_db_fs_path, 0, None)?;
        let tx = dbc.init(Some(state_db_init_sql), lifecycle_sql)?;
        tx.commit()?; 

        let mut statement = dbc
            .conn
            .prepare("SELECT * FROM ur_ingest_resource_path_match_rule")?;
        let rows = from_rows::<models_polygenix::UrIngestResourcePathMatchRule>(
            statement.query([]).unwrap(),
        );
        info!("==> `ur_ingest_resource_path_match_rule` serde rows");

        for r in rows.flatten() {
            info!("{:?}", r);
        }

        info!("==> `ur_ingest_resource_path_match_rule` rows");
        let query_result = dbc.query_result_as_formatted_table(
            r#"
            SELECT namespace as 'Name', regex as 'RE', flags as 'Flags', nature as 'Nature', description as 'Help'
              FROM ur_ingest_resource_path_match_rule"#,
            &[],
        )?;
        info!("{query_result}\n");

        info!("==> `ur_ingest_resource_path_rewrite_rule` rows");
        let query_result = dbc.query_result_as_formatted_table(
            r#"
            SELECT namespace, regex, replace, description 
              FROM ur_ingest_resource_path_rewrite_rule"#,
            &[],
        )?;
        info!("{query_result}\n");

        info!("==> What the data looks like after it's been parsed (namespace 'default')");
        match EncounterableResourcePathClassifier::default_from_conn(&dbc.conn) {
            Ok(classifier) => {
                let (flaggables, rewrite) = classifier.as_formatted_tables();
                info!("{flaggables}\n");
                info!("{rewrite}\n");
            }
            Err(err) => error!(
                "Unable to prepare EncounterableResourcePathClassifier from rules in the database:\n{:?}",
                err
            ),
        }

        Ok(())
    }
}
