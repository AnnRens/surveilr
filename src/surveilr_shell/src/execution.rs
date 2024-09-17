use std::fmt::Display;

use anyhow::Context;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::{
    script::{process_scripts, Script},
    ShellArgs,
};

#[derive(Debug, Clone, Copy, ValueEnum, Default, Serialize, Deserialize)]
pub enum ExecutionEngine {
    #[default]
    Rusqlite,
    Duckdb,
    Rhai,
}

impl Display for ExecutionEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            ExecutionEngine::Duckdb => f.write_str("duckdb"),
            ExecutionEngine::Rhai => f.write_str("rhai"),
            ExecutionEngine::Rusqlite => f.write_str("rusqlite"),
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
    pub engine: ExecutionEngine,
    pub scripts: Vec<Script>,
}

impl Default for SurveilrExecution {
    fn default() -> Self {
        Self::new()
    }
}

impl SurveilrExecution {
    pub fn new() -> Self {
        SurveilrExecution {
            mode: ExecutionMode::Shell,
            engine: ExecutionEngine::Rusqlite,
            scripts: vec![],
        }
    }

    pub async fn with_scripts(&mut self, s: &[String]) -> anyhow::Result<()> {
        let scripts = process_scripts(s)
            .await
            .context("[shell]: failed to process scripts")?;
        self.scripts = scripts;
        Ok(())
    }

    pub fn start(&self) -> anyhow::Result<()> {
        println!("{:?}", self.scripts);
        Ok(())
    }
}

impl From<ShellArgs> for SurveilrExecution {
    fn from(value: ShellArgs) -> Self {
        SurveilrExecution {
            mode: ExecutionMode::Shell,
            engine: value.engine,
            scripts: vec![],
        }
    }
}
