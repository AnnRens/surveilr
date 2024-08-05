use anyhow::anyhow;
use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;
use std::{
    io::{self, IsTerminal, Read},
    str::FromStr,
};

use crate::orchestrate::{Orchestration, OrchestrationNature};

use super::DEFAULT_STATEDB_FS_PATH;

#[derive(Debug, Clone, Serialize)]
pub enum OrchNature {
    VandV,
}

impl ValueEnum for OrchNature {
    fn value_variants<'a>() -> &'a [Self] {
        &[OrchNature::VandV]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        Some(match self {
            OrchNature::VandV => clap::builder::PossibleValue::new("v&v"),
        })
    }
}

impl FromStr for OrchNature {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "v&v" => Ok(OrchNature::VandV),
            _ => Err(format!("'{}' is not a valid value for OrchNature", s)),
        }
    }
}

impl std::fmt::Display for OrchNature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                OrchNature::VandV => "v&v",
            }
        )
    }
}

impl From<OrchNature> for OrchestrationNature {
    fn from(value: OrchNature) -> Self {
        match value {
            OrchNature::VandV => OrchestrationNature::VandV,
        }
    }
}

/// Enable RSSDs to execute SQL-based validation and log "issues," "warnings," and other notifications into the orchestration tables.
#[derive(Debug, Args, Clone, Serialize)]
pub struct OrchestrationArgs {
    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short, long = "sql")]
    scripts: Vec<String>,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    state_db_fs_path: String,

    /// Nature of the orchestration
    #[arg(short, long, value_enum)]
    nature: OrchNature,

    #[command(subcommand)]
    pub command: Option<OrchestrationCommands>,
}

#[derive(Debug, Subcommand, Clone, Serialize)]
pub enum OrchestrationCommands {}

impl OrchestrationArgs {
    pub fn to_pretty_json(&self) -> anyhow::Result<serde_json::Value> {
        serde_json::to_value(self).map_err(|e| anyhow!("Failed to serialize to pretty JSON: {}", e))
    }

    pub fn orchestrate(&self) -> anyhow::Result<()> {
        let mut sql_scripts = self.scripts.clone();
        let mut stdin_script = String::new();

        let stdin = io::stdin();
        let mut stdin = stdin.lock();

        if !stdin.is_terminal() {
            while let Ok(n_bytes) = stdin.read_to_string(&mut stdin_script) {
                if n_bytes == 0 {
                    break;
                }
                stdin_script.clear();
            }
            if !stdin_script.is_empty() {
                sql_scripts.push(stdin_script)
            }
        }

        let mut orchestration = Orchestration::new(
            &self.state_db_fs_path,
            self.nature.clone().into(),
            &sql_scripts,
            &self.to_pretty_json()?,
        )?;
        orchestration.start()?;
        Ok(())
    }
}
