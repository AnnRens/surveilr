use anyhow::anyhow;
use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;
use std::str::FromStr;
use tokio::io::{self, AsyncReadExt};
use tokio::time::Duration;

use crate::orchestrate::{
    NotebookOrchestration, Orchestration, OrchestrationNature, SessionReport,
};

use super::transform::{TransformCsvArgs, TransformHtmlArgs, TransformXmlArgs};
use super::DEFAULT_STATEDB_FS_PATH;

#[derive(Debug, Clone, Serialize)]
pub enum OrchNature {
    VandV,
    Deidentification,
    TransformCsv,
    TransformHtml,
    TransformXml,
}

impl ValueEnum for OrchNature {
    fn value_variants<'a>() -> &'a [Self] {
        &[
            OrchNature::VandV,
            OrchNature::Deidentification,
            OrchNature::TransformCsv,
            OrchNature::TransformHtml,
            OrchNature::TransformXml,
        ]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        Some(match self {
            OrchNature::VandV => clap::builder::PossibleValue::new("v&v"),
            OrchNature::Deidentification => {
                clap::builder::PossibleValue::new("deidentification").alias("dd")
            }
            OrchNature::TransformCsv => clap::builder::PossibleValue::new("surveilr-transform-csv")
                .alias("transform-csv")
                .alias("csv"),
            OrchNature::TransformHtml => {
                clap::builder::PossibleValue::new("surveilr-transform-html")
                    .alias("transform-html")
                    .alias("html")
            }
            OrchNature::TransformXml => clap::builder::PossibleValue::new("surveilr-transform-xml")
                .alias("transform-xml")
                .alias("xml"),
        })
    }
}

impl FromStr for OrchNature {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "v&v" => Ok(OrchNature::VandV),
            "deidentification" => Ok(OrchNature::Deidentification),
            "dd" => Ok(OrchNature::Deidentification),
            "transform-csv" => Ok(OrchNature::TransformCsv),
            "surveilr-transform-csv" => Ok(OrchNature::TransformCsv),
            "transform-html" => Ok(OrchNature::TransformHtml),
            "surveilr-transform-html" => Ok(OrchNature::TransformHtml),
            "transform-xml" => Ok(OrchNature::TransformXml),
            "surveilr-transform-xml" => Ok(OrchNature::TransformXml),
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
                OrchNature::Deidentification => "deidentification",
                OrchNature::TransformCsv => "surveilr-transform-csv",
                OrchNature::TransformHtml => "surveilr-transform-html",
                OrchNature::TransformXml => "surveilr-transform-xml",
            }
        )
    }
}

impl From<OrchNature> for OrchestrationNature {
    fn from(value: OrchNature) -> Self {
        match value {
            OrchNature::VandV => OrchestrationNature::VandV,
            OrchNature::Deidentification => OrchestrationNature::Deidentification,
            OrchNature::TransformCsv => OrchestrationNature::TransformCsv,
            OrchNature::TransformHtml => OrchestrationNature::TransformHtml,
            OrchNature::TransformXml => OrchestrationNature::TransformXml,
        }
    }
}

/// Enable RSSDs to execute SQL-based validation and log "issues," "warnings," and other notifications into the orchestration tables.
#[derive(Debug, Args, Clone, Serialize)]
pub struct OrchestrationArgs {
    /// Load configuration from a saved profile
    #[arg(long)]
    pub profile: Option<String>,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short, long = "sql")]
    scripts: Vec<String>,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// Nature of the orchestration
    #[arg(short, long, value_enum)]
    nature: Option<OrchNature>,

    /// Save script content to RSSD
    #[arg(long, default_value = "true")]
    save_script: bool,

    #[command(subcommand)]
    pub command: Option<OrchestrationCommands>,
}

#[derive(Debug, Subcommand, Clone, Serialize)]
pub enum OrchestrationCommands {
    /// View orchestration session history and execution logs
    Sessions {
        /// Limit the number of results returned (default: unlimited)
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Execute SQL code cells from notebooks stored in the database
    Notebooks {
        /// search for these notebooks (include % for LIKE otherwise =)
        #[arg(short, long)]
        notebook: Vec<String>,

        /// search for these cells (include % for LIKE otherwise =)
        #[arg(short, long)]
        cell: Vec<String>,

        /// create a temp table called surveilr_orchestration_session_arg with columns session_id,
        /// key and value which will simple insert all args as rows in the temp table that the code_notebook_cell SQL code can rely on.
        #[arg(short, long)]
        arg: Vec<String>,
    },
    TransformCsv(TransformCsvArgs),
    TransformHtml(TransformHtmlArgs),
    TransformXml(TransformXmlArgs),
    TransformMarkdown,
}

impl OrchestrationArgs {
    pub fn to_pretty_json(&self) -> anyhow::Result<serde_json::Value> {
        serde_json::to_value(self).map_err(|e| anyhow!("Failed to serialize to pretty JSON: {}", e))
    }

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
    pub async fn orchestrate(&self) -> anyhow::Result<()> {
        let mut sql_scripts = self.scripts.clone();

        // Set a timeout duration for reading from stdin
        let timeout = Duration::from_millis(200);

        if let Some(stdin_script) = Self::read_stdin_with_timeout(timeout).await {
            if !stdin_script.is_empty() {
                sql_scripts.push(stdin_script);
            }
        }

        match (&self.nature, &self.command) {
            (None, Some(command)) => {
                match command {
                    OrchestrationCommands::TransformCsv(_) |
                    OrchestrationCommands::TransformHtml(_) | 
                    OrchestrationCommands::TransformXml(_) => {
                        let mut transformer = command.create_transformer(
                            &self.state_db_fs_path,
                            &self.to_pretty_json()?.to_string(),
                        )?;
                        if let Err(err) = transformer.insert() {
                            eprintln!("{err}");
                        }
                        
                    }
                    OrchestrationCommands::Sessions { limit } => {
                        let sessions_reporting = SessionReport::new(&self.state_db_fs_path, None);
                        let mut sessions = sessions_reporting.fetch_orchestration_sessions()?;
                        if let Some(lim) = limit {
                            sessions.truncate(*lim);
                        }
                        sessions_reporting.display_orchestration_sessions(sessions);
                    }
                    OrchestrationCommands::Notebooks { notebook, cell, arg } => {
                        let notebook_orchestration = NotebookOrchestration::new(&self.state_db_fs_path, notebook, cell, arg);
                        if let Err(err) = notebook_orchestration.orchestrate(&self.to_pretty_json()?).await {
                            eprintln!("{err}");
                        }
                    }
                    _ => anyhow::bail!("Unsupported command"),
                }
            }
            (Some(nature), None) => {
                let mut orchestration = Orchestration::new(
                    &self.state_db_fs_path,
                    nature.clone().into(),
                    &sql_scripts,
                    &self.to_pretty_json()?,
                )?;
                if !self.save_script {
                    orchestration.turn_off_script_saving();
                }
                if let Err(err) = orchestration.start().await {
                    eprintln!("{err}");
                };
            }
            (Some(nature), Some(command)) => {
                match command {
                    OrchestrationCommands::Sessions { limit } => {
                        let sessions_reporting = SessionReport::new(&self.state_db_fs_path, Some(nature.clone().into()));
                        let mut sessions = sessions_reporting.fetch_orchestration_sessions()?;
                        if let Some(lim) = limit {
                            sessions.truncate(*lim);
                        }
                        sessions_reporting.display_orchestration_sessions(sessions);
                    }
                    _ => anyhow::bail!("Unsupported command"),
                }
            }
            _ => anyhow::bail!("Use either a nature or transform to orchestrate. `surveilr orchestrate -n <nature>` or `surveilr orchestrate transform`")
        };

        std::process::exit(0);
    }
}
