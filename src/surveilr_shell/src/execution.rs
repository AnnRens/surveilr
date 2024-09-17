use std::{fmt::Display, time::Duration};

use anyhow::Context;
use clap::ValueEnum;
use common::internal_dependencies_versions;
use resource_serde::persist::{upserted_device, DbConn};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tokio::io::{self, AsyncReadExt};

use crate::{
    execution_statements::ExecutionStatements,
    script::{process_scripts, Script},
    ShellArgs,
};

#[derive(Debug, Clone, Copy, ValueEnum, Default, Serialize, Deserialize)]
pub enum ExecutionEngineType {
    #[default]
    Rusqlite,
    Duckdb,
    Rhai,
}

impl Display for ExecutionEngineType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            ExecutionEngineType::Duckdb => f.write_str("duckdb"),
            ExecutionEngineType::Rhai => f.write_str("rhai"),
            ExecutionEngineType::Rusqlite => f.write_str("rusqlite"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ExecutionMode {
    Orchestrate,
    Shell,
}

/// Encompasses an execution carried out by `surveilr`
#[derive(Debug, Serialize, Deserialize)]
pub struct SurveilrExecution {
    pub mode: ExecutionMode,
    pub engine_type: ExecutionEngineType,
    pub scripts: Vec<Script>,
    pub state_db_fs_path: String,
    pub track_execution_logs: bool,
}

impl SurveilrExecution {
    async fn read_stdin_with_timeout(timeout: Duration) -> Option<String> {
        let mut buffer = String::new();
        let mut stdin = io::stdin();

        tokio::select! {
            result = stdin.read_to_string(&mut buffer) => {
                match result {
                    Ok(_) => Some(buffer),
                    Err(_) => None,
                }
            },
            _ = tokio::time::sleep(timeout) => None,
        }
    }

    pub fn new(state_db_fs_path: &str, initial_script: Option<String>) -> Self {
        let mut scripts = vec![];
        if let Some(cmd) = initial_script {
            scripts.push(Script {
                content: cmd,
                script_type: crate::script::ScriptType::Cmd,
                url: String::from(""),
            });
        };

        SurveilrExecution {
            mode: ExecutionMode::Shell,
            engine_type: ExecutionEngineType::Rusqlite,
            scripts,
            state_db_fs_path: state_db_fs_path.to_string(),
            track_execution_logs: true,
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

    pub async fn start(&mut self) -> anyhow::Result<()> {
        let timeout = Duration::from_millis(100);

        if let Some(stdin_script) = Self::read_stdin_with_timeout(timeout).await {
            if !stdin_script.is_empty() {
                self.scripts.push(Script {
                    content: stdin_script,
                    script_type: crate::script::ScriptType::Stdin,
                    url: String::new(),
                })
            }
        }

        // println!("{:?}", self.scripts);
        let stmts = ExecutionStatements::new();

        let mut dbc = DbConn::new(&self.state_db_fs_path, 0)?;
        let tx = dbc.init(None)?;

        let (mut version, _) = internal_dependencies_versions();
        version.push_str(&format!("\nsurveilr: {}", env!("CARGO_PKG_VERSION")));
        let (device_id, _) = upserted_device(&tx, &common::DEVICE)?;
        let category = format!("shell-{}", self.engine_type);

        let mut orchestration_session_id = String::new();

        if self.track_execution_logs {
            let orchestration_nature_id = stmts
                .execute_orchestration_nature_sql(&tx, params![&category])
                .context("[shell]: adding execution to orchestration nature")?;

            orchestration_session_id = stmts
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
        }

        for script in &self.scripts {
            let execution_result = match self.engine_type {
                ExecutionEngineType::Rusqlite => tx.execute_batch(&script.content),
                // .context(format!("Failed to execute Rusqlite script: {}", script.url))
                ExecutionEngineType::Duckdb => {
                    unimplemented!(
                        "DuckDB script execution is not yet implemented for: {}",
                        script.url
                    );
                }
                ExecutionEngineType::Rhai => {
                    unimplemented!(
                        "Rhai script execution is not yet implemented for: {}",
                        script.url
                    );
                }
            };

            if let Err(err) = execution_result {
                eprintln!("{err}");
                if self.track_execution_logs {
                    stmts
                        .execute_orchestration_session_log_sql(
                            &tx,
                            params![
                                &category,
                                None::<String>,
                                err.to_string(),
                                None::<String>,
                                None::<String>
                            ],
                        )
                        .context("[shell]: adding errors to orchestration log table")?;
                }
            }
        }

        if self.track_execution_logs {
            stmts
                .execute_orchestration_finish_sql(
                    &tx,
                    params![orchestration_session_id, None::<&String>],
                )
                .context("[shell]: record end of orchestration execution")?;
        }

        tx.commit()
            .context("[shell]: Failed to commit transaction")?;

        Ok(())
    }
}

impl From<ShellArgs> for SurveilrExecution {
    fn from(value: ShellArgs) -> Self {
        let mut scripts = vec![];
        if let Some(cmd) = value.cmd {
            scripts.push(Script {
                content: cmd,
                script_type: crate::script::ScriptType::Cmd,
                url: String::from(""),
            });
        };

        SurveilrExecution {
            mode: ExecutionMode::Shell,
            engine_type: value.engine,
            scripts,
            state_db_fs_path: value.state_db_fs_path,
            track_execution_logs: !value.no_observability,
        }
    }
}
