use anyhow::Context;
use resource_serde::models_polygenix;
use resource_serde::script::Script;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_rusqlite::from_rows;
use std::collections::HashMap;
use tracing::error;
use tracing::info;

use resource::*;
use resource_serde::persist::*;

use resource_serde::cmd::*;

#[derive(Debug, Serialize, Deserialize)]
struct BackupMetadata {
    backup_timestamp: String,
    original_db_path: String,
    backup_db_path: String,
    merge_candidates: Vec<String>,
    merge_patterns: Vec<String>,
    surveilr_version: String,
}

// Implement methods for `AdminCommands`, ensure that whether the commands
// are called from CLI or natively within Rust, all the calls remain ergonomic.
#[derive(Debug, Default)]
pub struct Admin {}

impl Admin {
    // #[autometrics]
    pub fn execute(&self, args: &AdminArgs, lifecycle_sql: Option<Script>) -> anyhow::Result<()> {
        match &args.command {
            AdminCommands::Init {
                state_db_fs_path,
                state_db_init_sql,
                remove_existing_first,
                with_device,
            } => self.init(
                state_db_fs_path,
                state_db_init_sql,
                *remove_existing_first,
                *with_device,
                None,
                lifecycle_sql.clone(),
            ),
            AdminCommands::Merge(ama) => self.merge(ama, lifecycle_sql.clone()),
            AdminCommands::Unmerge(uma) => self.unmerge(uma),
            AdminCommands::CliHelpMd => self.cli_help_markdown(),
            AdminCommands::Test(test_args) => {
                // test_args.command.execute(cli, args, test_args)
                AdminTest::new().execute(args, test_args, lifecycle_sql)
            }
            AdminCommands::Credentials(creds) => self.credentials(&creds.command),
        }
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

                    sql_script.push_str(&format!("{modified_create_sql};\n"));
                    dynamic_merge_tables.insert(table_name.clone(), modified_create_sql);
                }
            }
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

        if args.detach_on_exit {
            for db_path in &db_paths {
                let db_path_sql_identifier = common::format::to_sql_friendly_identifier(db_path);
                sql_script
                    .push_str(format!("DETACH DATABASE {db_path_sql_identifier};\n").as_str());
            }
        }

        if args.sql_only {
            println!("{sql_script}");
            Ok(())
        } else {
            // Create backup if requested
            if args.backup {
                self.create_backup(&args.state_db_fs_path, &args.backup_dir, args)?;
            }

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

    fn create_backup(
        &self,
        target_db_path: &str,
        backup_dir: &str,
        merge_args: &AdminMergeArgs,
    ) -> anyhow::Result<String> {
        use std::path::Path;

        // Check if target DB exists (if not, nothing to backup)
        if !Path::new(target_db_path).exists() {
            println!("Target database doesn't exist yet, skipping backup");
            return Ok(String::new());
        }

        // Create backup directory
        std::fs::create_dir_all(backup_dir)?;

        // Generate timestamped backup filename
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let db_name = Path::new(target_db_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown");
        let backup_filename = format!("{}_backup_{}.db", db_name, timestamp);
        let backup_path = Path::new(backup_dir).join(&backup_filename);

        println!("Creating backup: {}", backup_path.display());

        // Use VACUUM INTO for atomic backup
        let conn = Connection::open(target_db_path)?;
        let backup_path_str = backup_path.to_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid backup path"))?;

        conn.execute(&format!("VACUUM INTO '{}'", backup_path_str), [])?;

        // Create metadata file
        let metadata = BackupMetadata {
            backup_timestamp: timestamp.to_string(),
            original_db_path: target_db_path.to_string(),
            backup_db_path: backup_path_str.to_string(),
            merge_candidates: merge_args.candidates.clone(),
            merge_patterns: merge_args.table_name_patterns.clone(),
            surveilr_version: env!("CARGO_PKG_VERSION").to_string(),
        };

        let metadata_path = Path::new(backup_dir).join(format!("{}.meta.json", backup_filename));
        let metadata_json = serde_json::to_string_pretty(&metadata)?;
        std::fs::write(metadata_path, metadata_json)?;

        println!("✓ Backup created successfully");
        Ok(backup_path_str.to_string())
    }

    fn unmerge(&self, args: &AdminUnmergeArgs) -> anyhow::Result<()> {
        match &args.command {
            UnmergeCommands::List { database, output } => {
                self.list_backups(&args.backup_dir, database.as_deref(), output.as_ref())
            }
            UnmergeCommands::Restore {
                database,
                backup,
                delete_backup,
                force,
            } => self.restore_backup(
                &args.backup_dir,
                database.as_deref(),
                backup.as_deref(),
                *delete_backup,
                *force,
            ),
        }
    }

    fn list_backups(
        &self,
        backup_dir: &str,
        database_filter: Option<&str>,
        output_format: Option<&OutputFormat>,
    ) -> anyhow::Result<()> {
        use std::path::Path;

        let backup_path = Path::new(backup_dir);

        if !backup_path.exists() {
            println!("No backup directory found at: {}", backup_dir);
            return Ok(());
        }

        // Find all .meta.json files
        let mut backups = Vec::new();
        for entry in std::fs::read_dir(backup_path)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("json")
                && path.file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.contains(".meta."))
                    .unwrap_or(false)
            {
                let metadata_str = std::fs::read_to_string(&path)?;
                let metadata: BackupMetadata = serde_json::from_str(&metadata_str)?;

                // Filter if database specified
                if let Some(filter) = database_filter {
                    if !metadata.original_db_path.contains(filter) {
                        continue;
                    }
                }

                backups.push(metadata);
            }
        }

        if backups.is_empty() {
            println!("No backups found.");
            return Ok(());
        }

        // Sort by timestamp (newest first)
        backups.sort_by(|a, b| b.backup_timestamp.cmp(&a.backup_timestamp));

        // Output based on format
        match output_format.unwrap_or(&OutputFormat::Table) {
            OutputFormat::Json => {
                let json = serde_json::to_string_pretty(&backups)?;
                println!("{}", json);
            }
            OutputFormat::Csv => {
                println!("timestamp,original_db,backup_file,version");
                for backup in backups {
                    println!(
                        "{},{},{},{}",
                        backup.backup_timestamp,
                        backup.original_db_path,
                        backup.backup_db_path,
                        backup.surveilr_version
                    );
                }
            }
            OutputFormat::Markdown => {
                println!("| Timestamp | Original DB | Backup File | Version |");
                println!("|-----------|-------------|-------------|---------|");
                for backup in backups {
                    println!(
                        "| {} | {} | {} | {} |",
                        backup.backup_timestamp,
                        backup.original_db_path,
                        backup.backup_db_path,
                        backup.surveilr_version
                    );
                }
            }
            OutputFormat::Table => {
                use comfy_table::*;
                let mut table = Table::new();
                table.set_header(vec!["Timestamp", "Original DB", "Backup File", "Version"]);

                for backup in backups {
                    table.add_row(vec![
                        backup.backup_timestamp,
                        backup.original_db_path,
                        backup.backup_db_path,
                        backup.surveilr_version,
                    ]);
                }

                println!("{}", table);
            }
        }

        Ok(())
    }

    fn restore_backup(
        &self,
        backup_dir: &str,
        database: Option<&str>,
        backup_file: Option<&str>,
        delete_backup: bool,
        force: bool,
    ) -> anyhow::Result<()> {
        use std::path::{Path, PathBuf};

        // Determine which backup to restore
        let (backup_path, metadata) = if let Some(backup_file) = backup_file {
            // Restore from specific backup
            let backup_path = PathBuf::from(backup_file);
            let metadata_path = PathBuf::from(format!("{}.meta.json", backup_file));

            if !backup_path.exists() {
                anyhow::bail!("Backup file not found: {}", backup_file);
            }

            let metadata = if metadata_path.exists() {
                let metadata_str = std::fs::read_to_string(&metadata_path)?;
                serde_json::from_str(&metadata_str)?
            } else {
                BackupMetadata {
                    backup_timestamp: "unknown".to_string(),
                    original_db_path: database.unwrap_or("unknown").to_string(),
                    backup_db_path: backup_file.to_string(),
                    merge_candidates: vec![],
                    merge_patterns: vec![],
                    surveilr_version: "unknown".to_string(),
                }
            };

            (backup_path, metadata)
        } else if let Some(database) = database {
            // Find most recent backup for database
            let backup_path = Path::new(backup_dir);

            if !backup_path.exists() {
                anyhow::bail!("Backup directory not found: {}", backup_dir);
            }

            let mut backups: Vec<(PathBuf, BackupMetadata)> = Vec::new();

            for entry in std::fs::read_dir(backup_path)? {
                let entry = entry?;
                let path = entry.path();

                if path.extension().and_then(|s| s.to_str()) == Some("json")
                    && path.file_name()
                        .and_then(|s| s.to_str())
                        .map(|s| s.contains(".meta."))
                        .unwrap_or(false)
                {
                    let metadata_str = std::fs::read_to_string(&path)?;
                    let metadata: BackupMetadata = serde_json::from_str(&metadata_str)?;

                    if metadata.original_db_path.contains(database) {
                        let backup_db_path = PathBuf::from(&metadata.backup_db_path);
                        backups.push((backup_db_path, metadata));
                    }
                }
            }

            if backups.is_empty() {
                anyhow::bail!("No backups found for database: {}", database);
            }

            // Sort by timestamp and take most recent
            backups.sort_by(|a, b| b.1.backup_timestamp.cmp(&a.1.backup_timestamp));
            backups.into_iter().next().unwrap()
        } else {
            anyhow::bail!("Must specify either --database or --backup");
        };

        let target_db = &metadata.original_db_path;

        // Confirmation unless --force
        if !force {
            println!("This will restore:");
            println!("  From: {}", backup_path.display());
            println!("  To:   {}", target_db);
            println!("\n⚠️  WARNING: This will REPLACE the current database!");
            println!("Type 'yes' to continue: ");

            let mut input = String::new();
            std::io::stdin().read_line(&mut input)?;

            if input.trim().to_lowercase() != "yes" {
                println!("Restore cancelled.");
                return Ok(());
            }
        }

        println!("Restoring {} from backup...", target_db);

        // Create safety backup if current database exists
        if Path::new(target_db).exists() {
            let safety_backup = format!("{}.pre-restore-{}",
                target_db,
                chrono::Utc::now().format("%Y%m%d_%H%M%S")
            );
            println!("Creating safety backup: {}", safety_backup);
            std::fs::copy(target_db, &safety_backup)?;
        }

        // Perform restore
        std::fs::copy(&backup_path, target_db)?;

        println!("✓ Database restored successfully: {}", target_db);

        // Delete backup if requested
        if delete_backup {
            println!("Deleting backup file...");
            std::fs::remove_file(&backup_path)?;

            // Construct metadata path by appending .meta.json to the backup path
            let metadata_path = PathBuf::from(format!("{}.meta.json", backup_path.display()));
            if metadata_path.exists() {
                std::fs::remove_file(metadata_path)?;
            }

            println!("✓ Backup deleted.");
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
