use anyhow::Context;
use resource_serde::models_polygenix;
use resource_serde::script::Script;
use rusqlite::types::Value;
use rusqlite::{Connection, OpenFlags};
use serde_rusqlite::from_rows;
use std::collections::HashMap;
use std::path::Path;
use tracing::error;
use tracing::info;
use tracing::warn;
use tracing::debug;

use resource::*;
use resource_serde::persist::*;

use resource_serde::cmd::*;

// Structure to hold column information for schema handling
#[derive(Debug, Clone)]
struct ColumnInfo {
    name: String,
    col_type: String,
    not_null: i32,
    default_value: rusqlite::types::Value,
    pk: i32,
}

// Helper function to generate CREATE TABLE SQL
fn generate_create_table_sql(table_name: &str, schema: &[ColumnInfo]) -> String {
    let mut sql = format!("CREATE TABLE IF NOT EXISTS {} (", table_name);
    
    for (i, col) in schema.iter().enumerate() {
        if i > 0 {
            sql.push_str(", ");
        }
        
        sql.push_str(&format!(
            "{} {} {}{}{}",
            col.name,
            col.col_type,
            if col.not_null != 0 { "NOT NULL " } else { "" },
            if !matches!(col.default_value, Value::Null) {
                let default_value_sql = match &col.default_value {
                    Value::Null => "NULL".to_string(),
                    Value::Integer(i) => i.to_string(),
                    Value::Real(f) => f.to_string(),
                    Value::Text(s) => format!("'{}'", s.replace('\'', "''")), // escape single quotes
                    Value::Blob(_) => panic!("Cannot use BLOB as DEFAULT value"),
                };
                format!("DEFAULT {}", default_value_sql)
            } else {
                String::new()
            },
            if col.pk != 0 { " PRIMARY KEY" } else { "" }
        ));
    }
    
    sql.push_str(")");
    sql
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
        println!("Initializing {}", db_fs_path);

        if remove_existing_first {
            match std::fs::remove_file(db_fs_path) {
                Ok(_) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => error!("[AdminCommands::init] deleting {}: {}", db_fs_path, err),
            }
        }

        let mut dbc = DbConn::new(db_fs_path, 0, None)
            .with_context(|| format!("[AdminCommands::init] SQLite database {}", db_fs_path))?;

        // Disable foreign keys
        dbc.toggle_foreign_keys(false)
            .with_context(|| "[AdminCommands::init] failed to turn off foreign keys constraints")?;

        let tx = dbc
            .init(Some(db_init_sql_globs), lifecycle_sql)
            .with_context(|| format!("[AdminCommands::init] init transaction {}", db_fs_path))?;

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
                "Initialized {} with device {} ({})",
                db_fs_path, device_name, device_id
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
            .with_context(|| format!("[AdminCommands::init] transaction commit {}", db_fs_path))?;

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

        // If we're only generating SQL, use the original approach
        if args.sql_only {
            return self.generate_merge_sql(args, &db_paths, lifecycle_sql);
        }

        // For actual merging, we'll use our enhanced approach
        
        // Initialize target database if needed
        let target_path = Path::new(&args.state_db_fs_path);
        if args.remove_existing_first && target_path.exists() {
            info!("Removing existing target database: {}", target_path.display());
            std::fs::remove_file(target_path)?;
        }
        
        // Initialize the target database
        self.init(
            &args.state_db_fs_path,
            &args.state_db_init_sql,
            false, // Don't remove existing again
            false, // No device
            None,  // No SQL script
            lifecycle_sql.clone(),
        )?;
        
        // Open the target database for schema modifications
        let mut target_conn = Connection::open_with_flags(
            &args.state_db_fs_path, 
            OpenFlags::SQLITE_OPEN_CREATE | OpenFlags::SQLITE_OPEN_READ_WRITE
        )?;
        
        // Get the standard tables list
        let standard_tables = vec![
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
            "ur_ingest_session_plm_account".into(),
            "ur_ingest_session_plm_acct_project".into(),
            "ur_ingest_session_imap_acct_folder_message".into(),
            "ur_ingest_session_plm_user".into(),
            "ur_ingest_session_plm_issue_type".into(),
            "ur_ingest_session_plm_acct_project_issue".into(),
            "ur_ingest_session_plm_acct_label".into(),
            "ur_ingest_session_plm_milestone".into(),
            "ur_ingest_session_plm_comment".into(),
            "ur_ingest_session_plm_reaction".into(),
            "ur_ingest_session_plm_issue_reaction".into(),
            "ur_ingest_session_plm_acct_relationship".into(),
            "ur_ingest_session_attachment".into(),
            "ur_ingest_session_osquery_ms_log".into(),
            "surveilr_osquery_ms_node".into(),
            "orchestration_nature".into(),
            "orchestration_session".into(),
            "orchestration_session_entry".into(),
            "orchestration_session_exec".into(),
            "orchestration_session_issue".into(),
            "orchestration_session_issue_relation".into(),
            "orchestration_session_log".into(),
            "orchestration_session_state".into()
        ];
        
        // Process each source database
        for db_path in db_paths {
            info!("Merging database: {}", db_path);
            
            // Open source database in read-only mode
            let source_conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            
            // Collect dynamic tables from the source
            let mut dynamic_tables = Vec::new();
            for pattern in &args.table_name_patterns {
                let mut stmt = source_conn.prepare(&format!(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name LIKE '{}'",
                    pattern
                ))?;
                let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
                
                for table_name in rows {
                    dynamic_tables.push(table_name?);
                }
            }
            
            // Combine standard and dynamic tables
            let mut all_tables = standard_tables.clone();
            all_tables.extend(dynamic_tables);
            
            // Remove duplicates
            all_tables.sort();
            all_tables.dedup();
            
            // Process each table
            for table_name in all_tables {
                // Check if the table exists in the source
                let table_exists = source_conn
                    .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name=?")?
                    .exists([&table_name])?;
                    
                if !table_exists {
                    continue; // Skip tables that don't exist in the source
                }
                
                // Check if it's a virtual table
                let is_virtual = source_conn
                    .prepare("SELECT sql FROM sqlite_master WHERE type='table' AND name=?")?
                    .query_row([&table_name], |row| {
                        let sql: String = row.get(0)?;
                        Ok(sql.to_uppercase().contains("CREATE VIRTUAL TABLE"))
                    });
                    
                if let Ok(true) = is_virtual {
                    info!("Skipping virtual table: {}", table_name);
                    continue; // Skip virtual tables
                }
                
                info!("Processing table: {}", table_name);
                
                // Step 1: Get source table schema
                let mut source_schema = Vec::new();
                {
                    let mut stmt = source_conn.prepare(&format!("PRAGMA table_info({})", table_name))?;
                    let rows = stmt.query_map([], |row| {
                        Ok(ColumnInfo {
                            name: row.get(1)?,
                            col_type: row.get(2)?,
                            not_null: row.get(3)?,
                            default_value: row.get(4)?,
                            pk: row.get(5)?,
                        })
                    })?;
                    
                    for column in rows {
                        source_schema.push(column?);
                    }
                }
                
                // Step 2: Check if table exists in target
                let target_table_exists = target_conn
                    .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name=?")?
                    .exists([&table_name])?;
                    
                // If table doesn't exist in target, create it
                if !target_table_exists {
                    let create_sql = generate_create_table_sql(&table_name, &source_schema);
                    info!("Creating table in target: {}", table_name);
                    target_conn.execute(&create_sql, [])?;
                } else {
                    // Step 3: Get target table schema
                    let mut target_schema = Vec::new();
                    {
                        let mut stmt = target_conn.prepare(&format!("PRAGMA table_info({})", table_name))?;
                        let rows = stmt.query_map([], |row| {
                            Ok(ColumnInfo {
                                name: row.get(1)?,
                                col_type: row.get(2)?,
                                not_null: row.get(3)?,
                                default_value: row.get(4)?,
                                pk: row.get(5)?,
                            })
                        })?;
                        
                        for column in rows {
                            target_schema.push(column?);
                        }
                    }
                    
                    // Step 4: Add missing columns to target
                    let target_column_names: HashMap<String, &ColumnInfo> = target_schema
                        .iter()
                        .map(|col| (col.name.clone(), col))
                        .collect();
                    
                    for source_col in &source_schema {
                        if !target_column_names.contains_key(&source_col.name) {
                            let alter_sql = format!(
                                "ALTER TABLE {} ADD COLUMN {} {}{}{}",
                                table_name,
                                source_col.name,
                                source_col.col_type,
                                if source_col.not_null != 0 && !matches!(source_col.default_value, Value::Null) { 
                                    " NOT NULL" 
                                } else { 
                                    "" // Can't add NOT NULL constraint without DEFAULT if table has data
                                },
                                if !matches!(source_col.default_value, Value::Null) { 
                                    let default_value_sql = match &source_col.default_value {
                                        Value::Null => "NULL".to_string(),
                                        Value::Integer(i) => i.to_string(),
                                        Value::Real(f) => f.to_string(),
                                        Value::Text(s) => format!("'{}'", s.replace('\'', "''")),
                                        Value::Blob(_) => panic!("Cannot use BLOB as DEFAULT value"),
                                    };
                                    format!(" DEFAULT {}", default_value_sql)
                                } else { 
                                    String::new() 
                                }
                            );
                            
                            
                            info!("Adding missing column '{}' to table '{}'", source_col.name, table_name);
                            
                            match target_conn.execute(&alter_sql, []) {
                                Ok(_) => info!("Column added successfully"),
                                Err(e) => {
                                    // Handle specific SQLite errors
                                    warn!("Error adding column: {}", e);
                                    
                                    // For NOT NULL constraints without DEFAULT, try a more lenient approach
                                    if source_col.not_null != 0 && matches!(source_col.default_value, Value::Null) {
                                        let lenient_sql = format!(
                                            "ALTER TABLE {} ADD COLUMN {} {}",
                                            table_name, source_col.name, source_col.col_type
                                        );
                                        info!("Retrying with lenient constraints: {}", lenient_sql);
                                        target_conn.execute(&lenient_sql, [])?;
                                    } else {
                                        return Err(e.into());
                                    }
                                    
                                }
                            }
                        }
                    }
                }
                
                // Step 5: Transfer data with column mapping
                let target_schema = {
                    let mut schema = Vec::new();
                    let mut stmt = target_conn.prepare(&format!("PRAGMA table_info({})", table_name))?;
                    let rows = stmt.query_map([], |row| {
                        Ok(ColumnInfo {
                            name: row.get(1)?,
                            col_type: row.get(2)?,
                            not_null: row.get(3)?,
                            default_value: row.get(4)?,
                            pk: row.get(5)?,
                        })
                    })?;
                    
                    for column in rows {
                        schema.push(column?);
                    }
                    schema
                };
                
                // Build column lists for source and target that match
                let mut common_columns = Vec::new();
                
                for col in &source_schema {
                    if target_schema.iter().any(|tc| tc.name == col.name) {
                        common_columns.push(col.name.clone());
                    }
                }
                
                if common_columns.is_empty() {
                    info!("No common columns found for table {}, skipping data transfer", table_name);
                    continue;
                }
                
                // Prepare source query and target insert
                let source_sql = format!("SELECT {} FROM {}", common_columns.join(", "), table_name);
                let target_sql = format!(
                    "INSERT OR IGNORE INTO {} ({}) VALUES ({})",
                    table_name,
                    common_columns.join(", "),
                    common_columns.iter().map(|_| "?").collect::<Vec<_>>().join(", ")
                );
                
                // Begin transaction for efficiency
                let tx = target_conn.transaction()?;
                
                let mut source_stmt = source_conn.prepare(&source_sql)?;
                let mut rows = source_stmt.query([])?;
                let mut insert_stmt = tx.prepare(&target_sql)?;
                
                // Process rows in batches
                let mut row_count = 0;
                while let Some(row) = rows.next()? {
                    let mut params: Vec<rusqlite::types::Value> = Vec::new();
                    
                    for i in 0..common_columns.len() {
                        params.push(row.get::<_, rusqlite::types::Value>(i)?);
                    }
                    
                    insert_stmt.execute(rusqlite::params_from_iter(params))?;
                    row_count += 1;
                    
                    if row_count % 10000 == 0 {
                        info!("Transferred {} rows for table {}", row_count, table_name);
                    }
                }

                drop(insert_stmt);
                
                // Commit the transaction
                tx.commit()?;
                info!("Transferred {} rows for table {}", row_count, table_name);
            }
        }
        
        info!("Merge operation completed successfully");
        Ok(())
    }

    // Helper function for SQL-only mode
    fn generate_merge_sql(
        &self, 
        args: &AdminMergeArgs,
        db_paths: &[String],
        lifecycle_sql: Option<Script>
    ) -> Result<(), anyhow::Error> {
        let mut sql_script = String::from("");

        for db_path in db_paths {
            let db_path_sql_identifier = common::format::to_sql_friendly_identifier(db_path);
            sql_script.push_str(
                format!(
                    "ATTACH DATABASE '{}' AS {};\n",
                    db_path, db_path_sql_identifier
                )
                .as_str(),
            );
        }
        sql_script.push('\n');

        let mut dynamic_merge_tables: HashMap<String, String> = HashMap::new();
        {
            for db_path in db_paths {
                let conn = Connection::open(db_path)?;

                let mut regex_patterns = args.table_name_patterns.clone();
                regex_patterns.push("uniform_resource_%".to_string());

                let mut sql_query =
                    String::from("SELECT name, sql FROM sqlite_master WHERE type='table' AND (");
                let mut conditions: Vec<String> = Vec::new();

                for pattern in regex_patterns {
                    conditions.push(format!("name LIKE '{}'", pattern));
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
                        println!("Skipping virtual table '{}'", table_name);
                        continue;
                    }

                    let modified_create_sql = create_table_sql
                        .replace("CREATE TABLE", "CREATE TABLE IF NOT EXISTS")
                        .replace("CREATE VIRTUAL TABLE", "CREATE VIRTUAL TABLE IF NOT EXISTS");

                    sql_script.push_str(&format!("{};\n", modified_create_sql));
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
            "ur_ingest_session_plm_account".into(),
            "ur_ingest_session_plm_acct_project".into(),
            "ur_ingest_session_imap_acct_folder_message".into(),
            "ur_ingest_session_plm_user".into(),
            "ur_ingest_session_plm_issue_type".into(),
            "ur_ingest_session_plm_acct_project_issue".into(),
            "ur_ingest_session_plm_acct_label".into(),
            "ur_ingest_session_plm_milestone".into(),
            "ur_ingest_session_plm_comment".into(),
            "ur_ingest_session_plm_reaction".into(),
            "ur_ingest_session_plm_issue_reaction".into(),
            "ur_ingest_session_plm_acct_relationship".into(),
            "ur_ingest_session_attachment".into(),
            "ur_ingest_session_osquery_ms_log".into(),
            "surveilr_osquery_ms_node".into(),
            "orchestration_nature".into(),
            "orchestration_session".into(),
            "orchestration_session_entry".into(),
            "orchestration_session_exec".into(),
            "orchestration_session_issue".into(),
            "orchestration_session_issue_relation".into(),
            "orchestration_session_log".into(),
            "orchestration_session_state".into()
        ];
        merge_tables.extend(dynamic_merge_tables.keys().cloned());

        for db_path in db_paths {
            let conn = rusqlite::Connection::open(db_path)?;

            for merge_table in &merge_tables {
                let mut stmt = conn.prepare(&format!(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name='{}'",
                    merge_table
                ))?;
                let table_exists: Result<String, _> = stmt.query_row([], |row| row.get(0));

                if table_exists.is_ok() {
                    let db_path_sql_identifier =
                        common::format::to_sql_friendly_identifier(db_path);
                    sql_script.push_str(
                        format!(
                            "INSERT OR IGNORE INTO {} SELECT * FROM {}.{};\n",
                            merge_table, db_path_sql_identifier, merge_table
                        )
                        .as_str(),
                    );
                }
            }
            sql_script.push('\n');
        }

        if args.detach_on_exit {
            for db_path in db_paths {
                let db_path_sql_identifier = common::format::to_sql_friendly_identifier(db_path);
                sql_script
                    .push_str(format!("DETACH DATABASE {};\n", db_path_sql_identifier).as_str());
            }
        }

        println!("{sql_script}");
        Ok(())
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
        tx.commit()?; // in case the database was created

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
