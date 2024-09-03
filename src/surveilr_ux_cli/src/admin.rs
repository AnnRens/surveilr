use anyhow::Context;
use resource_serde::models_polygenix;
use rusqlite::Connection;
use serde_rusqlite::from_rows;
use std::collections::HashMap;
use tracing::error;
use tracing::info;

use resource::*;
use resource_serde::persist::*;

use resource_serde::cmd::*;

use crate::Cli;

// Implement methods for `AdminCommands`, ensure that whether the commands
// are called from CLI or natively within Rust, all the calls remain ergonomic.
#[derive(Debug, Default)]
pub struct Admin {}

impl Admin {
    // #[autometrics]
    pub fn execute(&self, args: &AdminArgs, cli: &Cli) -> anyhow::Result<()> {
        match &args.command {
            AdminCommands::Init {
                state_db_fs_path,
                state_db_init_sql,
                remove_existing_first,
                with_device,
            } => self.init(
                cli,
                state_db_fs_path,
                state_db_init_sql,
                *remove_existing_first,
                *with_device,
                None,
            ),
            AdminCommands::Merge(ama) => self.merge(cli, ama),
            AdminCommands::CliHelpMd => self.cli_help_markdown(),
            AdminCommands::Test(test_args) => {
                // test_args.command.execute(cli, args, test_args)
                AdminTest::new().execute(cli, args, test_args)
            }
            AdminCommands::Credentials(creds) => self.credentials(&creds.command),
        }
    }

    // #[autometrics]
    fn init(
        &self,
        cli: &super::Cli,
        db_fs_path: &String,
        db_init_sql_globs: &[String],
        remove_existing_first: bool,
        with_device: bool,
        sql_script: Option<&str>,
    ) -> anyhow::Result<()> {
        println!("Initializing {}", db_fs_path);

        if remove_existing_first {
            match std::fs::remove_file(db_fs_path) {
                Ok(_) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => error!("[AdminCommands::init] deleting {}: {}", db_fs_path, err),
            }
        }

        let mut dbc = DbConn::new(db_fs_path, cli.debug)
            .with_context(|| format!("[AdminCommands::init] SQLite database {}", db_fs_path))?;

        // Disable foreign keys
        dbc.toggle_foreign_keys(false)
            .with_context(|| "[AdminCommands::init] failed to turn off foreign keys constraints")?;

        let tx = dbc
            .init(Some(db_init_sql_globs))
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

    fn merge(&self, cli: &super::Cli, args: &AdminMergeArgs) -> Result<(), anyhow::Error> {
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
                    "ATTACH DATABASE '{}' AS {};\n",
                    db_path, db_path_sql_identifier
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

                    // sql_script.push_str(&format!("DROP TABLE IF EXISTS {};\n", table_name));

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
        ];
        merge_tables.extend(dynamic_merge_tables.keys().cloned());

        for db_path in &db_paths {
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
            for db_path in &db_paths {
                let db_path_sql_identifier = common::format::to_sql_friendly_identifier(db_path);
                sql_script
                    .push_str(format!("DETACH DATABASE {};\n", db_path_sql_identifier).as_str());
            }
        }

        if args.sql_only {
            println!("{sql_script}");
            Ok(())
        } else {
            self.init(
                cli,
                &args.state_db_fs_path,
                &args.state_db_init_sql,
                args.remove_existing_first,
                false,
                Some(sql_script.as_str()),
            )
        }
    }

    // fn merge(&self, cli: &super::Cli, args: &AdminMergeArgs) -> Result<(), anyhow::Error> {
    //     let mut ignore_candidates = args.ignore_candidates.to_vec();
    //     ignore_candidates.push(args.state_db_fs_path.clone());

    //     let mut ignore_globset = globset::GlobSetBuilder::new();
    //     for db_ignore_path in ignore_candidates {
    //         match globset::GlobBuilder::new(&db_ignore_path)
    //             .literal_separator(true)
    //             .build()
    //         {
    //             Ok(glob) => {
    //                 let _ = ignore_globset.add(glob);
    //             }
    //             Err(err) => {
    //                 error!(
    //                     "[AdminCommands::merge] invalid ignore glob {}: {}",
    //                     db_ignore_path, err
    //                 );
    //                 continue;
    //             }
    //         }
    //     }
    //     let ignore_globset = ignore_globset.build().unwrap();

    //     let mut db_paths: Vec<String> = Vec::new();
    //     for db_glob in &args.candidates {
    //         for entry in glob::glob(db_glob).expect("Failed to read glob pattern") {
    //             match entry {
    //                 Ok(path) => {
    //                     if !ignore_globset.is_match(&path) {
    //                         db_paths.push(path.to_str().unwrap().to_owned());
    //                     }
    //                 }
    //                 Err(e) => error!(
    //                     "[AdminCommands::merge_sql] glob '{}' error {:?}",
    //                     db_glob, e
    //                 ),
    //             }
    //         }
    //     }

    //     let mut sql_script = String::new();
    //     let mut dynamic_merge_tables: HashMap<String, String> = HashMap::new();

    //     for db_path in &db_paths {
    //         // Open each source database in read-only mode
    //         let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;

    //         let mut regex_patterns = args.table_name_patterns.clone();
    //         regex_patterns.push("uniform_resource_%".to_string());

    //         let mut sql_query =
    //             String::from("SELECT name, sql FROM sqlite_master WHERE type='table' AND (");
    //         let mut conditions: Vec<String> = Vec::new();

    //         for pattern in regex_patterns {
    //             conditions.push(format!("name LIKE '{}'", pattern));
    //         }

    //         sql_query.push_str(&conditions.join(" OR "));
    //         sql_query.push_str(") AND name != 'uniform_resource_transform'");

    //         let mut stmt = conn.prepare(&sql_query)?;
    //         let table_info_iter = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;

    //         for table_info in table_info_iter {
    //             let (table_name, create_table_sql): (String, String) = table_info?;

    //             // Skip virtual tables by checking for "CREATE VIRTUAL TABLE" in the SQL statement
    //             if create_table_sql
    //                 .to_uppercase()
    //                 .contains("CREATE VIRTUAL TABLE")
    //             {
    //                 println!("Skipping virtual table '{}'", table_name);
    //                 continue;
    //             }

    //             // Only create the table if it hasn't been created already
    //             if !dynamic_merge_tables.contains_key(&table_name) {
    //                 sql_script.push_str(&format!("DROP TABLE IF EXISTS {};\n", table_name));

    //                 let modified_create_sql =
    //                     create_table_sql.replace("CREATE TABLE", "CREATE TABLE IF NOT EXISTS");

    //                 sql_script.push_str(&format!("{};\n", modified_create_sql));
    //                 dynamic_merge_tables.insert(table_name.clone(), modified_create_sql);
    //             }
    //         }
    //     }

    //     // Initialize the target database and execute the setup SQL script
    //     self.init(
    //         cli,
    //         &args.state_db_fs_path,
    //         &args.state_db_init_sql,
    //         args.remove_existing_first,
    //         false,
    //         Some(sql_script.as_str()), // Pass the SQL script to init()
    //     )?;

    //     // Open the target database for writing
    //     let target_conn = Connection::open(&args.state_db_fs_path)?;

    //     for db_path in &db_paths {
    //         // Open each source database in read-only mode
    //         let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;

    //         for merge_table in dynamic_merge_tables.keys() {
    //             // Check if the table exists in the current source database
    //             let mut stmt = conn.prepare(&format!(
    //                 "SELECT name FROM sqlite_master WHERE type='table' AND name='{}'",
    //                 merge_table
    //             ))?;
    //             let table_exists: Result<String, _> = stmt.query_row([], |row| row.get(0));

    //             if table_exists.is_ok() {
    //                 // Fetch data from the source table
    //                 let data_query = format!("SELECT * FROM {}", merge_table);
    //                 let mut data_stmt = conn.prepare(&data_query)?;
    //                 let column_count = data_stmt.column_count();

    //                 let mut rows = data_stmt.query([])?;

    //                 while let Some(row) = rows.next()? {
    //                     let mut values: Vec<Value> = Vec::with_capacity(column_count);
    //                     for i in 0..column_count {
    //                         let value = match row.get_ref_unwrap(i) {
    //                             ValueRef::Null => Value::Null,
    //                             ValueRef::Integer(i) => Value::Integer(i),
    //                             ValueRef::Real(r) => Value::Real(r),
    //                             ValueRef::Text(t) => {
    //                                 Value::Text(String::from_utf8_lossy(t).into_owned())
    //                             }
    //                             ValueRef::Blob(b) => Value::Blob(b.to_vec()),
    //                         };
    //                         values.push(value);
    //                     }

    //                     // Build a parameterized insert query for the target database
    //                     let mut insert_query =
    //                         format!("INSERT OR IGNORE INTO {} VALUES (", merge_table);
    //                     for i in 0..column_count {
    //                         if i > 0 {
    //                             insert_query.push_str(", ");
    //                         }
    //                         insert_query.push('?');
    //                     }
    //                     insert_query.push_str(");");

    //                     // Convert `Value` to `&dyn ToSql` references for `execute`
    //                     let to_sql_values: Vec<&dyn ToSql> =
    //                         values.iter().map(|v| v as &dyn ToSql).collect();

    //                     // Insert data into the target table
    //                     target_conn.execute(&insert_query, &*to_sql_values)?;
    //                 }
    //             } else {
    //                 println!(
    //                     "Table '{}' does not exist in database '{}'",
    //                     merge_table, db_path
    //                 );
    //             }
    //         }
    //     }

    //     Ok(())
    // }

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
        cli: &super::Cli,
        parent_args: &AdminArgs,
        cmd_args: &AdminTestArgs,
    ) -> anyhow::Result<()> {
        match &cmd_args.command {
            AdminTestCommands::Classifiers {
                state_db_fs_path,
                state_db_init_sql,
                builtins,
            } => self.classifiers(
                cli,
                parent_args,
                cmd_args,
                state_db_fs_path.as_ref(),
                state_db_init_sql.as_ref(),
                *builtins,
            ),
        }
    }

    pub fn classifiers(
        &self,
        cli: &super::Cli,
        _parent_args: &AdminArgs,
        _cmd_args: &AdminTestArgs,
        state_db_fs_path: &str,
        state_db_init_sql: &[String],
        builtins: bool,
    ) -> anyhow::Result<()> {
        if builtins {
            let classifier: EncounterableResourcePathClassifier = Default::default();
            let (flaggables, rewrite) = classifier.as_formatted_tables();
            info!("{flaggables}\n");
            info!("{rewrite}\n");
            return Ok(());
        }

        let mut dbc = DbConn::new(state_db_fs_path, cli.debug)?;
        let tx = dbc.init(Some(state_db_init_sql))?;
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
