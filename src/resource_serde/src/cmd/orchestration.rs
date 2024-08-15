use anyhow::anyhow;
use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;
use std::str::FromStr;
use tokio::io::{self, AsyncReadExt};
use tokio::time::Duration;

use crate::orchestrate::transformers::{CsvTransformer, HtmlTransformer, Transformer};
use crate::orchestrate::{Orchestration, OrchestrationNature};

use super::transform::{TransformCsvArgs, TransformHtmlArgs, TransformXmlArgs};
use super::DEFAULT_STATEDB_FS_PATH;

#[derive(Debug, Clone, Serialize)]
pub enum OrchNature {
    VandV,
    Deidentification,
}

impl ValueEnum for OrchNature {
    fn value_variants<'a>() -> &'a [Self] {
        &[OrchNature::VandV, OrchNature::Deidentification]
    }

    fn to_possible_value(&self) -> Option<clap::builder::PossibleValue> {
        Some(match self {
            OrchNature::VandV => clap::builder::PossibleValue::new("v&v"),
            OrchNature::Deidentification => {
                clap::builder::PossibleValue::new("deidentification").alias("dd")
            }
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
            }
        )
    }
}

impl From<OrchNature> for OrchestrationNature {
    fn from(value: OrchNature) -> Self {
        match value {
            OrchNature::VandV => OrchestrationNature::VandV,
            OrchNature::Deidentification => OrchestrationNature::Deidentification,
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
    nature: Option<OrchNature>,

    /// Save script content to RSSD
    #[arg(long, default_value = "true")]
    save_script: bool,

    #[command(subcommand)]
    pub command: Option<OrchestrationCommands>,
}

#[derive(Debug, Subcommand, Clone, Serialize)]
pub enum OrchestrationCommands {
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
                // do the transform here, i.e call transfrom from where it is commented out
                let transformer: Box<dyn Transformer> = match &command {
                    OrchestrationCommands::TransformCsv(csv_args) => {
                        let transformer = CsvTransformer::new(
                            &self.state_db_fs_path,
                            &self.to_pretty_json()?.to_string(),
                            csv_args.reduce_data_duplication,
                            csv_args.reset_transforms
                        );
                        Box::new(transformer)
                    },
                    OrchestrationCommands::TransformHtml(html_args) => {
                        let mut tr = HtmlTransformer::new(
                            html_args.css_select.to_vec(),
                            self.state_db_fs_path.clone(),
                            self.to_pretty_json()?.to_string()
                        );
                        tr.set_reduce_data_duplication(html_args.reduce_data_duplication);
                        tr.set_resource_transforms(html_args.reset_transforms);
                        Box::new(tr)
                    }
                    _ => return Err(anyhow!("Unsupported")),
                };
                transformer.insert()?;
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
                orchestration.start().await?;
            }
            _ => anyhow::bail!("Use either a nature or transform to orchestrate. `surveilr orchestrate -n <nature>` or `surveilr orchestrate transform`")
        };

        // temporary fix
        std::process::exit(0);
    }
}
