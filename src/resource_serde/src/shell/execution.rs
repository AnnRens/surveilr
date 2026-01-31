use anyhow::{anyhow, Context};
use atty::Stream;
use clap::ValueEnum;
use common::{fetch_dynamic_extensions, internal_dependencies_versions};
use regex::Regex;
use rusqlite::{params, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{env, fmt::Display, time::Duration};
use tokio::io::{self, AsyncReadExt};
use ulid::Ulid;

use crate::{
    persist::{upserted_device, DbConn},
    script::{
        process_scripts, ExecutableScriptError, ExecutableScriptResult, Script,
        ScriptSupplierSource,
    },
    // DuckdbEngine imported via super::engines
};

use super::{
    execution_statements::ExecutionStatements,
    // functions::declare_functions,
    orchestration::{
        orchestration_args::{OrchestrationArgs, OrchestrationCommands},
        NotebookOrchestration, Orchestration, OrchestrationNature,
    },
    OutputFormat,
    ShellArgs,
    DEIDENTIFICATION,
    NOTEBOOK,
    TRANSFORM_CSV,
    TRANSFORM_HTML,
    TRANSFORM_XML,
    TRANSFORM_MARKDOWN,
    TRANSFORM_SINGER,
    VERIFICATION,
};

#[derive(Debug, Clone, Copy, ValueEnum, Default, Serialize, Deserialize)]
pub enum ExecutionEngineType {
    #[default]
    Rusqlite,
    Duckdb,
}

impl Display for ExecutionEngineType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            ExecutionEngineType::Duckdb => f.write_str("duckdb"),
            ExecutionEngineType::Rusqlite => f.write_str("rusqlite"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ExecutionMode {
    Orchestrate,
    Shell,
}

impl Display for ExecutionMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionMode::Orchestrate => f.write_str("orchestrate"),
            ExecutionMode::Shell => f.write_str("shell"),
        }
    }
}

// expose a function thru sqlite call it `SELECT surveilr_shell('one.sql', 'https://two.come/abc.sql')`

//common tables and views
// call SEELCT surveilr_shell('./customer.sql')
//do irchestration to find issues

/// Encompasses an execution carried out by `surveilr`
#[derive(Debug, Serialize, Deserialize)]
pub struct SurveilrExecution {
    pub mode: ExecutionMode,
    pub engine_type: ExecutionEngineType,
    pub scripts: Vec<Script>,
    pub state_db_fs_path: String,
    pub track_execution_logs: bool,
    pub output_format: OutputFormat,
    pub import_envs: Option<String>,
    pub session_state_table_name: String,
    pub args_json: Value,
    pub silent: bool,
    pub orchestration: Option<Orchestration>,
    pub emit_session_id: bool,
    pub sqlite_dyn_extn: Option<Vec<String>>,
    pub rssd_identifier: String,
    pub rssd_attach_sql_stmt: Option<String>,
    pub rssd_no_attach: bool,
}

impl SurveilrExecution {
    async fn read_stdin_with_timeout(timeout: Duration) -> Option<String> {
        if atty::is(Stream::Stdin) {
            return None;
        }

        let mut buffer = String::new();
        let mut stdin = io::stdin();

        tokio::select! {
            result = stdin.read_to_string(&mut buffer) => {
                match result {
                    Ok(_) => {
                        if buffer.trim().is_empty() {
                            None
                        } else {
                            Some(buffer)
                        }
                    },
                    Err(_) => None,
                }
            },
            _ = tokio::time::sleep(timeout) => None,
        }
    }

    pub fn new(state_db_fs_path: &str, initial_script: Option<String>, args_json: Value) -> Self {
        let mut scripts = vec![];
        if let Some(cmd) = initial_script {
            scripts.push(Script {
                content: cmd.clone(),
                source: ScriptSupplierSource::StaticCmd,
                url: {
                    let mut url = cmd;
                    url.truncate(100);
                    url
                },
                error: None,
                stdout: None,
                stderr: None,
                status_code: 0,
                raw: None,
            });
        };

        SurveilrExecution {
            mode: ExecutionMode::Shell,
            engine_type: ExecutionEngineType::Rusqlite,
            scripts,
            state_db_fs_path: state_db_fs_path.to_string(),
            track_execution_logs: true,
            output_format: OutputFormat::Json,
            import_envs: None,
            session_state_table_name: String::from("session_state_ephemeral"),
            args_json,
            orchestration: None,
            silent: false,
            emit_session_id: false,
            sqlite_dyn_extn: None,
            rssd_identifier: "rssd".to_string(), // Default value
            rssd_attach_sql_stmt: None,          // Default value
            rssd_no_attach: false,              // Default value
        }
    }

    pub async fn with_scripts(&mut self, s: &[String]) -> anyhow::Result<()> {
        let scripts = process_scripts(s)
            .await
            .context("[shell]: failed to process scripts")?;
        self.scripts.extend(scripts);
        Ok(())
    }

    pub fn tracking_execution_logs(&mut self, track: bool) {
        self.track_execution_logs = track
    }

    pub fn from_notebook_args(
        state_db_fs_path: &str,
        notebooks: &[String],
        cells: &[String],
        args: &[String],
        args_json: Value,
    ) -> Self {
        SurveilrExecution {
            mode: ExecutionMode::Orchestrate,
            engine_type: ExecutionEngineType::Rusqlite,
            scripts: vec![],
            state_db_fs_path: state_db_fs_path.to_string(),
            track_execution_logs: true,
            output_format: OutputFormat::Json,
            import_envs: None,
            session_state_table_name: String::from("session_state_ephemeral"),
            args_json,
            silent: false,
            emit_session_id: false,
            orchestration: Some(Orchestration {
                nature: OrchestrationNature::Notebook,
                notebook: Some(NotebookOrchestration::new(notebooks, cells, args)),
            }),
            sqlite_dyn_extn: None,
            rssd_identifier: "rssd".to_string(), // Default value
            rssd_attach_sql_stmt: None,          // Default value
            rssd_no_attach: false,              // Default value
        }
    }

    fn import_env_vars(&self, tx: &Transaction) -> anyhow::Result<()> {
        self.create_ephemeral_session_state_table(tx)
            .context(format!(
                "[shell]: creating ephemeral state session table: {}",
                self.session_state_table_name
            ))?;

        if let Some(re) = &self.import_envs {
            let re = Regex::new(re).context("Invalid regular expression")?;
            let vars = env::vars();
            for (key, value) in vars {
                if re.is_match(&key) {
                    self.insert_ephemeral_session_state_table(tx, &key, &value)
                        .context(format!(
                            "[shell]: inserting into ephemeral state session table: {}",
                            self.session_state_table_name
                        ))?;
                }
            }
        }

        Ok(())
    }

    fn create_ephemeral_session_state_table(&self, tx: &Transaction) -> anyhow::Result<()> {
        let sql = format!(
            "CREATE TEMP TABLE IF NOT EXISTS {} (
            key TEXT PRIMARY KEY,
            value TEXT
        )",
            &self.session_state_table_name
        );
        tx.execute(&sql, [])?;
        Ok(())
    }

    fn insert_ephemeral_session_state_table(
        &self,
        tx: &Transaction,
        key: &str,
        value: &str,
    ) -> anyhow::Result<()> {
        let sql = format!(
            "INSERT OR REPLACE INTO {} (key, value) VALUES (?1, ?2)",
            &self.session_state_table_name
        );
        tx.execute(&sql, params![key, value])?;
        Ok(())
    }

    fn insert_args_into_ephemeral_session_state_table(
        &self,
        tx: &Transaction,
    ) -> anyhow::Result<()> {
        let args = &self.args_json;
        let args = args
            .as_object()
            .ok_or_else(|| anyhow!("failed to convert args to object"))?;

        for (key, value) in args {
            self.insert_ephemeral_session_state_table(tx, key, &value.to_string())?;
        }
        Ok(())
    }

    fn query_to_json(&self, tx: &Transaction, query: &str) -> anyhow::Result<Value> {
        let mut stmt = tx.prepare(query)?;

        let column_names: Vec<String> = stmt
            .column_names()
            .iter()
            .map(|name| name.to_string())
            .collect();

        let rows = stmt.query_map([], |row| {
            let mut json_row = serde_json::Map::new();
            for (i, column_name) in column_names.iter().enumerate() {
                let value: rusqlite::types::Value = row.get(i)?;
                json_row.insert(
                    column_name.to_string(),
                    match value {
                        rusqlite::types::Value::Text(text) => json!(text),
                        rusqlite::types::Value::Integer(int) => json!(int),
                        rusqlite::types::Value::Real(real) => json!(real),
                        rusqlite::types::Value::Null => json!(null),
                        rusqlite::types::Value::Blob(blob) => json!(format!("{:?}", blob)),
                    },
                );
            }
            Ok(json_row)
        })?;

        let json_rows: Vec<Value> = rows
            .map(|row| match row {
                Ok(json_row) => Ok(Value::Object(json_row)),
                Err(e) => Err(anyhow!("Failed to convert row to JSON: {}", e)),
            })
            .collect::<anyhow::Result<Vec<Value>>>()?;

        Ok(Value::Array(json_rows))
    }

    fn query_to_line_format(&self, tx: &Transaction, query: &str) -> anyhow::Result<()> {
        let mut stmt = tx.prepare(query)?;

        let column_names: Vec<String> = stmt
            .column_names()
            .iter()
            .map(|name| name.to_string())
            .collect();

        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            for (i, column_name) in column_names.iter().enumerate() {
                let value: rusqlite::types::Value = row.get(i)?;
                let output = match value {
                    rusqlite::types::Value::Text(text) => text.to_string(),
                    rusqlite::types::Value::Integer(int) => int.to_string(),
                    rusqlite::types::Value::Real(real) => real.to_string(),
                    rusqlite::types::Value::Null => "NULL".to_string(),
                    rusqlite::types::Value::Blob(_) => "BLOB".to_string(),
                };
                println!("{column_name}: {output}");
            }
            println!("-----------------------------");
        }

        Ok(())
    }

    fn shell_mode_exec(&self, tx: &Transaction, script: &Script) -> anyhow::Result<()> {
        // Check if script contains explicit transaction control
        let script_upper = script.content.to_uppercase();
        let has_explicit_tx = script_upper.contains("BEGIN") ||
                               script_upper.contains("ROLLBACK") ||
                               script_upper.contains("END TRANSACTION");

        // If script has explicit transactions, we can't process it statement-by-statement
        // within our transaction wrapper. Execute as a batch instead.
        if has_explicit_tx {
            // Check if entire script is just a SELECT
            let cleaned_full = self.strip_comments_and_whitespace(&script.content);
            if cleaned_full.starts_with("SELECT") || cleaned_full.starts_with("WITH") {
                match self.output_format {
                    OutputFormat::Json => {
                        let result_json = self.query_to_json(tx, &script.content)?;
                        println!("{}", serde_json::to_string_pretty(&result_json)?);
                    }
                    OutputFormat::Table => {
                        self.query_to_line_format(tx, &script.content)?;
                    }
                    OutputFormat::Line => {
                        self.query_to_line_format(tx, &script.content)?;
                    }
                }
            } else {
                // Execute the full script as a batch
                tx.execute_batch(&script.content)?;
            }
            return Ok(());
        }

        // Split script into individual statements for proper DX equivalence
        let statements = self.split_sql_statements(&script.content);

        for stmt in statements {
            let trimmed = stmt.trim();
            if trimmed.is_empty() {
                continue;
            }

            // Check if this statement is a SELECT query
            let cleaned_query = self.strip_comments_and_whitespace(trimmed);

            if cleaned_query.starts_with("SELECT") || cleaned_query.starts_with("WITH") {
                // Execute as query and output results
                match self.output_format {
                    OutputFormat::Json => {
                        let result_json = self.query_to_json(tx, trimmed)?;
                        println!("{}", serde_json::to_string_pretty(&result_json)?);
                    }
                    OutputFormat::Table => {
                        // Table format not yet implemented, fall back to line format
                        self.query_to_line_format(tx, trimmed)?;
                    }
                    OutputFormat::Line => {
                        self.query_to_line_format(tx, trimmed)?;
                    }
                }
            } else {
                // Execute as DDL/DML statement
                tx.execute_batch(trimmed)?;
            }
        }

        Ok(())
    }

    fn create_orchestration_nature_id(&self, tx: &Transaction) -> anyhow::Result<String> {
        let (nature_id, nature): (String, &str) = match &self.mode {
            ExecutionMode::Shell => (
                Ulid::new().to_string(),
                &format!("shell-{}", &self.engine_type),
            ),
            ExecutionMode::Orchestrate => {
                let orchestration = &self.orchestration.clone().expect(
                    "Orchestration details not present when execution type is orchestration",
                );
                let nature = &orchestration.nature;
                match &nature {
                    OrchestrationNature::Deidentification => (nature.to_string(), DEIDENTIFICATION),
                    OrchestrationNature::TransformCsv => (nature.to_string(), TRANSFORM_CSV),
                    OrchestrationNature::TransformHtml => (nature.to_string(), TRANSFORM_HTML),
                    OrchestrationNature::TransformXml => (nature.to_string(), TRANSFORM_XML),
                    OrchestrationNature::TransformMarkdown => (nature.to_string(), TRANSFORM_MARKDOWN),
                    OrchestrationNature::TransformSinger => (nature.to_string(), TRANSFORM_SINGER),
                    OrchestrationNature::VandV => (nature.to_string(), VERIFICATION),
                    OrchestrationNature::Notebook => (nature.to_string(), NOTEBOOK),
                }
            }
        };

        let orchestration_nature_id: Option<String> = tx
            .query_row(
                "SELECT orchestration_nature_id FROM orchestration_nature WHERE nature = ?",
                params![nature],
                |row| row.get(0),
            )
            .optional()?;

        let id = match orchestration_nature_id {
            Some(existing_id) => existing_id,
            None => {
                tx.execute(
                    "INSERT INTO orchestration_nature (orchestration_nature_id, nature) VALUES (?, ?)",
                    params![nature_id, nature],
                )?;
                nature_id.to_string()
            }
        };

        Ok(id)
    }

    pub async fn start(&mut self, lifecycle_sql: Option<Script>) -> anyhow::Result<()> {
        let timeout = Duration::from_millis(100);

        if let Some(stdin_script) = Self::read_stdin_with_timeout(timeout).await {
            if !stdin_script.is_empty() {
                self.scripts.push(Script {
                    content: stdin_script.clone(),
                    source: ScriptSupplierSource::StaticStdin,
                    url: {
                        let mut url = stdin_script;
                        url.truncate(100);
                        format!("{url}.....")
                    },
                    error: None,
                    stdout: None,
                    stderr: None,
                    status_code: 0,
                    raw: None,
                });
            }
        }

        let rssd_start_size = {
            let size = match std::fs::File::open(&self.state_db_fs_path) {
                Ok(file) => file.metadata()?.len() as f64 / 1_048_576.0,
                Err(_) => 0.00,
            };
            format!("{size:.2} MB")
        };
        // println!("Debug: Initial RSSD size: {rssd_start_size}");

        let stmts = ExecutionStatements::new();

        let mut dbc = DbConn::new(&self.state_db_fs_path, 0, self.sqlite_dyn_extn.clone())?;

        // Use DEFERRED transactions for DuckDB to avoid write lock conflicts
        // DuckDB cannot ATTACH if Rusqlite has an IMMEDIATE lock
        let tx = match self.engine_type {
            ExecutionEngineType::Duckdb => {
                dbc.init_with_behavior(None, lifecycle_sql, rusqlite::TransactionBehavior::Deferred)?
            }
            ExecutionEngineType::Rusqlite => {
                dbc.init(None, lifecycle_sql)?
            }
        };

        self.import_env_vars(&tx)
            .context("[shell]: importing env variables")?;

        self.insert_args_into_ephemeral_session_state_table(&tx)
            .context("[shell]: inserting args into ephemeral table")?;

        let (mut version, _) = internal_dependencies_versions();
        version.push_str(&format!("\nsurveilr: {}", env!("CARGO_PKG_VERSION")));
        let (device_id, _) = upserted_device(&tx, &common::DEVICE)?;

        let orchestration_nature_id = self.create_orchestration_nature_id(&tx)?;

        let orchestration_session_id = stmts
            .execute_orchestration_start(
                &tx,
                params![
                    &device_id,
                    &orchestration_nature_id,
                    &version,
                    &None::<String>,
                    &None::<String>,
                    &None::<String>,
                    &None::<String>
                ],
            )
            .context("[shell]: creating orchestration session")?;

        if self.emit_session_id {
            println!("Orchestration Session Id: {orchestration_session_id}");
        }

        if let Some(orchestration) = &self.orchestration {
            if let Some(nb) = &orchestration.notebook {
                nb.create_temp_table(&tx)?;
                nb.insert_args_into_temp_table(&tx, &orchestration_session_id)?;
            }
        }

        let mut script_errors: Vec<ExecutableScriptError> = Vec::new();

        // For DuckDB, commit the transaction before running scripts
        // DuckDB cannot write to the attached SQLite database when Rusqlite has a transaction open
        if matches!(self.engine_type, ExecutionEngineType::Duckdb) {
            tx.commit().context("[shell]: Failed to commit transaction before DuckDB")?;

            // Create ONE DuckDB engine instance for all scripts to maintain state
            let duckdb_engine = super::engines::DuckdbEngine::start_with_config(
                &self.state_db_fs_path,
                self.rssd_identifier.clone(),
                self.rssd_attach_sql_stmt.clone(),
                self.rssd_no_attach,
            ).map_err(|err| anyhow!("DuckDB Init Failed: {}", err))?;

            // Run all DuckDB scripts in the same engine instance
            for script in &self.scripts {
                let result = match &self.mode {
                    ExecutionMode::Shell => duckdb_engine.process_script_with_output(script, &self.output_format),
                    ExecutionMode::Orchestrate => duckdb_engine.process_script(script),
                };

                if let Err(e) = result {
                    eprintln!("DuckDB execution error: {}", e);
                    // Also add to script_errors so the test fails properly
                    return Err(anyhow!("DuckDB execution failed: {}", e));
                }
            }

            // Drop the engine after all scripts are done
            drop(duckdb_engine);
        } else {
            // Rusqlite: check for explicit transactions
            let has_explicit_tx = self.scripts.iter().any(|s| {
                let upper = s.content.to_uppercase();
                upper.contains("BEGIN") || upper.contains("ROLLBACK") || upper.contains("END TRANSACTION")
            });

            if has_explicit_tx {
                // Scripts with explicit transactions must run directly on connection
                // First commit our wrapper transaction
                tx.commit().context("[shell]: Failed to commit transaction before explicit tx scripts")?;

                // Execute scripts directly on the connection
                for script in &self.scripts {
                    match &self.mode {
                        ExecutionMode::Shell => {
                            // Split into statements and handle SELECT separately
                            let statements = self.split_sql_statements(&script.content);
                            let mut non_select_stmts = Vec::new();
                            let mut select_stmts = Vec::new();

                            for stmt in statements {
                                let cleaned = self.strip_comments_and_whitespace(&stmt);
                                if cleaned.starts_with("SELECT") || cleaned.starts_with("WITH") {
                                    select_stmts.push(stmt);
                                } else if !cleaned.is_empty() {
                                    non_select_stmts.push(stmt);
                                }
                            }

                            // Execute non-SELECT statements as a batch
                            if !non_select_stmts.is_empty() {
                                let batch_sql = non_select_stmts.join(";");
                                dbc.conn.execute_batch(&batch_sql)?;
                            }

                            // Execute SELECT statements and output results
                            for select_stmt in select_stmts {
                                let temp_tx = dbc.conn.transaction()?;
                                match self.output_format {
                                    OutputFormat::Json => {
                                        let result_json = self.query_to_json(&temp_tx, &select_stmt)?;
                                        println!("{}", serde_json::to_string_pretty(&result_json)?);
                                    }
                                    OutputFormat::Table => {
                                        self.query_to_line_format(&temp_tx, &select_stmt)?;
                                    }
                                    OutputFormat::Line => {
                                        self.query_to_line_format(&temp_tx, &select_stmt)?;
                                    }
                                }
                                temp_tx.commit()?;
                            }
                        }
                        ExecutionMode::Orchestrate => {
                            dbc.conn.execute_batch(&script.content)?;
                        }
                    }
                }
            } else {
                // Normal transaction flow
                for script in &self.scripts {
                    self.handle_script_execution(
                        script,
                        &tx,
                        &mut script_errors,
                        &orchestration_session_id,
                        &orchestration_nature_id,
                    )?;
                }

                if !self.silent && !script_errors.is_empty() {
                    let errors = serde_json::to_string_pretty(&script_errors)?;
                    eprintln!("{errors}");
                }

                stmts
                    .execute_orchestration_finish_sql(&tx, params![orchestration_session_id])
                    .context("[shell]: record end of orchestration execution")?;

                tx.commit()
                    .context("[shell]: Failed to commit transaction")?;
            }
        }

        if !script_errors.is_empty() {
            let first_status_code = script_errors.first().unwrap().result.code;
            std::process::exit(first_status_code);
        }

        let rssd_end_size = {
            let file = std::fs::File::open(&self.state_db_fs_path)?;
            // file.sync_all()?;
            let size = file.metadata()?.len() as f64 / 1_048_576.0;
            format!("{size:.2} MB")
        };
        // println!("Debug: Final RSSD size: {rssd_end_size}");

        let orchestration_elaboration = json!({
            "start_size": rssd_start_size,
            "final_size": rssd_end_size,
            "cmd": self.mode.to_string(),
            "arguments": serde_json::to_string_pretty(&self.args_json)?
        });

        // Use explicit 'main.' schema reference to avoid issues when DuckDB has changed file state
        dbc.conn.execute(
            "UPDATE main.orchestration_session SET diagnostics_json = ?1 WHERE orchestration_session_id = ?2;",
            params![serde_json::to_string_pretty(&orchestration_elaboration)?, orchestration_session_id],
        )?;

        Ok(())
    }

    fn strip_comments_and_whitespace(&self, script: &str) -> String {
        let mut cleaned_script = String::new();
        for line in script.lines() {
            let trimmed_line = line.trim();
            if !trimmed_line.starts_with("--")
                && !trimmed_line.starts_with("/*")
                && !trimmed_line.is_empty()
            {
                cleaned_script.push_str(trimmed_line);
                cleaned_script.push(' ');
            }
        }
        cleaned_script.trim().to_uppercase()
    }

    /// Split SQL script into individual statements
    /// Handles semicolons, comments, and string literals
    fn split_sql_statements(&self, script: &str) -> Vec<String> {
        let mut statements = Vec::new();
        let mut current_statement = String::new();
        let mut in_string = false;
        let mut in_line_comment = false;
        let mut in_block_comment = false;
        let mut chars = script.chars().peekable();

        while let Some(ch) = chars.next() {
            // Handle line comments
            if !in_string && !in_block_comment && ch == '-' {
                if let Some(&'-') = chars.peek() {
                    in_line_comment = true;
                    current_statement.push(ch);
                    continue;
                }
            }

            // Handle block comments
            if !in_string && !in_line_comment && ch == '/' {
                if let Some(&'*') = chars.peek() {
                    in_block_comment = true;
                    current_statement.push(ch);
                    continue;
                }
            }

            // End of line comment
            if in_line_comment && ch == '\n' {
                in_line_comment = false;
                current_statement.push(ch);
                continue;
            }

            // End of block comment
            if in_block_comment && ch == '*' {
                if let Some(&'/') = chars.peek() {
                    chars.next(); // consume '/'
                    in_block_comment = false;
                    current_statement.push_str("*/");
                    continue;
                }
            }

            // Handle string literals
            if !in_line_comment && !in_block_comment && ch == '\'' {
                in_string = !in_string;
                current_statement.push(ch);
                continue;
            }

            // Statement separator
            if !in_string && !in_line_comment && !in_block_comment && ch == ';' {
                current_statement.push(ch);
                let trimmed = current_statement.trim();
                if !trimmed.is_empty() {
                    statements.push(current_statement.clone());
                }
                current_statement.clear();
                continue;
            }

            current_statement.push(ch);
        }

        // Add final statement if it exists (no trailing semicolon)
        let trimmed = current_statement.trim();
        if !trimmed.is_empty() {
            statements.push(current_statement);
        }

        statements
    }

    fn handle_script_execution(
        &self,
        script: &Script,
        tx: &Transaction,
        script_errors: &mut Vec<ExecutableScriptError>,
        orchestration_session_id: &str,
        orchestration_nature_id: &str,
    ) -> anyhow::Result<()> {
        // println!("{orchestration_session_id}==={orchestration_nature_id}");
        let stmts = ExecutionStatements::new();

        let orchestration_session_entry_id = stmts
            .execute_orchestration_session_entry_sql(
                tx,
                params![
                    orchestration_session_id,
                    &script.url,
                    None::<String>,
                    json!({"cmd": self.mode.to_string(), "arguments": self.args_json.to_string()})
                        .to_string()
                ],
            )
            .context("[shell]: adding a session entry")?;

        let _ = stmts
            .execute_orchestration_session_state_sql(
                tx,
                params![
                    orchestration_session_id,
                    &orchestration_session_entry_id,
                    "surveilr_orchestration_init",
                    "surveilr_orch_progress",
                    None::<String>,
                    None::<String>,
                    None::<String>
                ],
            )
            .context("[shell]: adding a start session state")?;

        if script.error.is_some() {
            script_errors.push(
                script
                    .log_error(
                        tx,
                        orchestration_session_id,
                        &orchestration_session_entry_id,
                        None,
                    )
                    .context("[shell]: logging script error")?,
            )
        }

        // using Option<T> to handle recursive script, if it is recursive, return Some(result) else just None
        let execution_result: anyhow::Result<Option<String>> = match self.engine_type {
            ExecutionEngineType::Rusqlite => {
                if script.is_recursive() {
                    let mut stmt = tx.prepare(&script.content)?;
                    let res: String = stmt.query_row(params![], |row| row.get(0))?;

                    Ok(Some(res))
                } else {
                    match &self.mode {
                        ExecutionMode::Shell => {
                            self.shell_mode_exec(tx, script)?;
                        }
                        ExecutionMode::Orchestrate => {
                            tx.execute_batch(&script.content)
                                .map_err(|err| anyhow!("{err}"))?;
                        }
                    }
                    Ok(None::<String>)
                }
            }
            ExecutionEngineType::Duckdb => {
                // For DuckDB, we execute WITHOUT the Rusqlite transaction
                // The transaction will be committed before this function is called
                let duckdb_engine = super::engines::DuckdbEngine::start_with_config(
                    &self.state_db_fs_path,
                    self.rssd_identifier.clone(),
                    self.rssd_attach_sql_stmt.clone(),
                    self.rssd_no_attach,
                ).map_err(|err| anyhow!("DuckDB Init Failed: {}", err))?;

                let result = match &self.mode {
                    ExecutionMode::Shell => duckdb_engine.process_script_with_output(script, &self.output_format),
                    ExecutionMode::Orchestrate => duckdb_engine.process_script(script),
                };

                drop(duckdb_engine); // Explicitly release file handles

                result.map_err(|err| anyhow!("DuckDB execution failed: {}", err))?;
                Ok(None::<String>)
            }
        };

        match execution_result {
            Ok(res) => {
                let _ = stmts
                    .execute_orchestration_session_state_sql(
                        tx,
                        params![
                            orchestration_session_id,
                            &orchestration_session_entry_id,
                            "surveilr_orchestration_init",
                            "surveilr_orch_completed",
                            None::<String>,
                            None::<String>,
                            None::<String>
                        ],
                    )
                    .context("[shell]: adding an end session state")?;

                if let Some(response) = res {
                    let new_script = Script {
                        content: response.clone(),
                        source: ScriptSupplierSource::RecursiveSqlResult,
                        url: {
                            let mut url = response.clone();
                            url.truncate(100);
                            url
                        },
                        error: None,
                        stdout: None,
                        stderr: None,
                        status_code: 0,
                        raw: Some(response),
                    };
                    self.handle_script_execution(
                        &new_script,
                        tx,
                        script_errors,
                        orchestration_session_id,
                        orchestration_nature_id,
                    )?;
                }
            }
            Err(err) => {
                let issue = ExecutableScriptError {
                    nature: script.source.to_string(),
                    command: script.url.clone(),
                    session_id: orchestration_session_id.to_string(),
                    shebang: script.extract_shebang(),
                    result: ExecutableScriptResult {
                        code: 1,
                        stderr: Some(err.to_string()),
                        stdout: script.stdout.clone(),
                    },
                };
                script_errors.push(
                    script
                        .log_error(
                            tx,
                            orchestration_session_id,
                            &orchestration_session_entry_id,
                            Some(issue),
                        )
                        .context("[shell]: logging script error")?,
                );

                if self.track_execution_logs {
                    let elaboration = json!({"url": script.url});
                    stmts
                        .execute_orchestration_session_log_sql(
                            tx,
                            params![
                                &orchestration_nature_id,
                                None::<String>,
                                err.to_string(),
                                None::<String>,
                                elaboration.to_string()
                            ],
                        )
                        .context("[shell]: adding errors to orchestration log table")?;
                }
            }
        };

        Ok(())
    }
}

impl From<OrchestrationArgs> for SurveilrExecution {
    fn from(value: OrchestrationArgs) -> Self {
        let extensions =
            fetch_dynamic_extensions(value.sqlite_dyn_extn.clone(), value.sqlpkg.clone());

        SurveilrExecution {
            args_json: serde_json::to_value(value.clone()).unwrap(),
            mode: ExecutionMode::Orchestrate,
            engine_type: ExecutionEngineType::Rusqlite,
            scripts: vec![],
            state_db_fs_path: value.state_db_fs_path,
            track_execution_logs: true,
            output_format: OutputFormat::Json,
            import_envs: None,
            silent: value.silent,
            session_state_table_name: String::from("session_state_ephemeral"),
            emit_session_id: value.emit_session_id,
            sqlite_dyn_extn: extensions,
            rssd_identifier: "rssd".to_string(), // Default value for orchestration
            rssd_attach_sql_stmt: None,          // Default value for orchestration
            rssd_no_attach: false,              // Default value for orchestration
            orchestration: value.nature.map(|n| Orchestration {
                nature: n.into(),
                notebook: match value.command {
                    Some(OrchestrationCommands::Notebooks {
                        arg,
                        cell,
                        notebook,
                    }) => Some(NotebookOrchestration {
                        notebooks: notebook,
                        cells: cell,
                        args: arg,
                    }),
                    _ => None,
                },
            }),
        }
    }
}

impl From<ShellArgs> for SurveilrExecution {
    fn from(value: ShellArgs) -> Self {
        // println!("cmd-script==:{value:#?}");

        let mut scripts = vec![];
        if let Some(cmd) = &value.cmd {
            scripts.push(Script {
                content: cmd.to_string(),
                source: ScriptSupplierSource::StaticCmd,
                url: cmd.to_string(),
                error: None,
                stdout: None,
                stderr: None,
                status_code: 0,
                raw: None,
            });
        };

        let extensions =
            fetch_dynamic_extensions(value.sqlite_dyn_extn.clone(), value.sqlpkg.clone());
        SurveilrExecution {
            args_json: serde_json::to_value(value.clone()).unwrap(),
            mode: ExecutionMode::Shell,
            engine_type: value.engine,
            scripts,
            state_db_fs_path: value.state_db_fs_path,
            track_execution_logs: !value.no_observability,
            output_format: value.output,
            import_envs: value.import_env,
            session_state_table_name: value.session_state_table_name,
            orchestration: None,
            silent: value.silent,
            emit_session_id: value.emit_session_id,
            sqlite_dyn_extn: extensions,
            rssd_identifier: value.rssd_identifier,
            rssd_attach_sql_stmt: value.rssd_attach_sql_stmt,
            rssd_no_attach: value.rssd_no_attach,
        }
    }
}
