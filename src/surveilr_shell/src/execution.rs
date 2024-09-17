use std::fmt::Display;

use anyhow::Context;
use clap::ValueEnum;
use resource_serde::persist::DbConn;
use serde::{Deserialize, Serialize};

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
}

impl SurveilrExecution {
    pub fn new(state_db_fs_path: &str, initial_script: Option<String>) -> Self {
        let mut scripts = vec![];
        if let Some(cmd) = initial_script {
            scripts.push(Script {
                content: cmd,
                script_type: crate::script::ScriptType::Stdin,
                url: String::from(""),
            });
        };

        SurveilrExecution {
            mode: ExecutionMode::Shell,
            engine_type: ExecutionEngineType::Rusqlite,
            scripts,
            state_db_fs_path: state_db_fs_path.to_string(),
        }
    }

    pub async fn with_scripts(&mut self, s: &[String]) -> anyhow::Result<()> {
        let scripts = process_scripts(s)
            .await
            .context("[shell]: failed to process scripts")?;
        self.scripts.extend(scripts);
        Ok(())
    }

    pub fn start(&self) -> anyhow::Result<()> {
        println!("{:?}", self.scripts);
        let _stmts = ExecutionStatements::new();

        let mut dbc = DbConn::new(&self.state_db_fs_path, 0)?;
        let tx = dbc.init(None)?;

        for script in &self.scripts {
            match self.engine_type {
                ExecutionEngineType::Rusqlite => {
                    tx.execute_batch(&script.content)
                        .context(format!("Failed to execute Rusqlite script: {}", script.url))?;
                }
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
            }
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
                script_type: crate::script::ScriptType::Stdin,
                url: String::from(""),
            });
        };

        SurveilrExecution {
            mode: ExecutionMode::Shell,
            engine_type: value.engine,
            scripts,
            state_db_fs_path: value.state_db_fs_path,
        }
    }
}
