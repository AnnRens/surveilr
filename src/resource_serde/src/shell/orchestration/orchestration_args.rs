use anyhow::{anyhow, Context};
use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;
use std::str::FromStr;

use crate::cmd::transform::{TransformCsvArgs, TransformHtmlArgs, TransformXmlArgs, TransformMarkdownArgs, TransformSingerArgs, TransformOwlArgs, GenerateOntologyArgs};
use crate::script::Script;
use crate::shell::{SurveilrExecution, DEFAULT_STATEDB_FS_PATH};

use super::session_report::SessionReport;
use super::OrchestrationNature;

#[derive(Debug, Clone, Serialize)]
pub enum OrchNature {
    VandV,
    Deidentification,
    TransformCsv,
    TransformHtml,
    TransformXml,
    TransformMarkdown,
    TransformSinger,
}

impl ValueEnum for OrchNature {
    fn value_variants<'a>() -> &'a [Self] {
        &[
            OrchNature::VandV,
            OrchNature::Deidentification,
            OrchNature::TransformCsv,
            OrchNature::TransformHtml,
            OrchNature::TransformXml,
            OrchNature::TransformMarkdown,
            OrchNature::TransformSinger,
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
            OrchNature::TransformMarkdown => {
                clap::builder::PossibleValue::new("surveilr-transform-md")
                    .alias("transform-md")
                    .alias("md")
                    .alias("markdown")
            }
            OrchNature::TransformSinger => {
                clap::builder::PossibleValue::new("surveilr-transform-singer")
                    .alias("transform-singer")
                    .alias("singer")
            }
        })
    }
}

impl FromStr for OrchNature {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "v&v" => Ok(OrchNature::VandV),
            "deidentification" | "dd" => Ok(OrchNature::Deidentification),
            "transform-csv" | "surveilr-transform-csv" | "csv" => Ok(OrchNature::TransformCsv),
            "transform-html" | "surveilr-transform-html" | "html" => Ok(OrchNature::TransformHtml),
            "transform-xml" | "surveilr-transform-xml" | "xml" => Ok(OrchNature::TransformXml),
            "transform-md" | "surveilr-transform-md" | "markdown" | "md" => Ok(OrchNature::TransformMarkdown),
            "transform-singer" | "surveilr-transform-singer" | "singer" => Ok(OrchNature::TransformSinger),
            _ => Err(format!("'{s}' is not a valid value for OrchNature")),
        }
    }
}

impl std::fmt::Display for OrchNature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrchNature::VandV => write!(f, "v&v"),
            OrchNature::Deidentification => write!(f, "deidentification"),
            OrchNature::TransformCsv => write!(f, "surveilr-transform-csv"),
            OrchNature::TransformHtml => write!(f, "surveilr-transform-html"),
            OrchNature::TransformXml => write!(f, "surveilr-transform-xml"),
            OrchNature::TransformMarkdown => write!(f, "surveilr-transform-md"),
            OrchNature::TransformSinger => write!(f, "surveilr-transform-singer"),
        }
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
            OrchNature::TransformMarkdown => OrchestrationNature::TransformMarkdown,
            OrchNature::TransformSinger => OrchestrationNature::TransformSinger,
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

    /// pass dynamic SQLite extensions, one or more --sqlite-dyn-extn in the CLI
    #[arg(long, env = "SURVEILR_SQLITE_DYN_EXTNS")]
    pub sqlite_dyn_extn: Vec<String>,

    // /// Load extensions from installed on device by [sqlpkg](https://sqlpkg.org/)
    // #[arg(long, default_value = "false")]
    // pub no_sqlpkg: bool,

    // /// Path to sqlpkg's extensions
    // #[arg(long)]
    // pub sqlpkg_home: Option<String>,
    /// Use sqlpkg's default directory or specify a custom path for extensions
    /// Use sqlpkg's default directory or specify a custom path for extensions
    #[arg(long, num_args(0..=1), default_missing_value = "default", env = "SURVEILR_SQLPKG")]
    pub sqlpkg: Option<String>,

    /// Nature of the orchestration
    #[arg(short, long, value_enum)]
    pub nature: Option<OrchNature>,

    /// Save script content to RSSD
    #[arg(long, default_value = "true")]
    save_script: bool,

    /// Emit error messages to STDERR
    #[arg(long, default_value = "false")]
    pub silent: bool,

    /// Emit the orchestration session ID to STDOUT
    #[arg(long, default_value = "false")]
    pub emit_session_id: bool,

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
    TransformMarkdown(TransformMarkdownArgs),
    /// Transform Singer tap data into database tables
    TransformSinger(TransformSingerArgs),
    /// Adapt Singer tap data into database views
    AdaptSinger(TransformSingerArgs),
    AdaptOwl(TransformOwlArgs),
    GenerateOntology(GenerateOntologyArgs),
}

impl OrchestrationArgs {
    pub fn to_pretty_json(&self) -> anyhow::Result<serde_json::Value> {
        serde_json::to_value(self).map_err(|e| anyhow!("Failed to serialize to pretty JSON: {}", e))
    }

    pub async fn orchestrate(&self, lifecycle_sql: Option<Script>) -> anyhow::Result<()> {
        match (&self.nature, &self.command) {
            (None, Some(command)) => {
                match command {
                    OrchestrationCommands::TransformCsv(_) |
                    OrchestrationCommands::TransformHtml(_) |
                    OrchestrationCommands::TransformMarkdown(_) |
                    OrchestrationCommands::TransformXml(_) |
                    OrchestrationCommands::TransformSinger(_) |
                    OrchestrationCommands::AdaptSinger(_) |
                    OrchestrationCommands::AdaptOwl(_) |
                    OrchestrationCommands::GenerateOntology(_) => {
                        let mut transformer = command.create_transformer(
                            &self.state_db_fs_path,
                            &self.to_pretty_json()?.to_string(),
                        )?;
                        transformer.insert().context("[shell]: transforming resources")?;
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
                        let mut exec = SurveilrExecution::from_notebook_args(
                            &self.state_db_fs_path, 
                            notebook, 
                            cell, 
                            arg, 
                            self.to_pretty_json()?
                        );
                        exec.start(lifecycle_sql.clone())
                            .await
                            .context("[shell]: starting notebook orchestration")?;
                    }
                }
            }
            (Some(_nature), None) => {
                let mut exec = SurveilrExecution::from(self.clone());
                exec.with_scripts(&self.scripts).await?;
                exec.start(lifecycle_sql.clone())
                    .await
                    .context("[shell]: starting orchestration")?;
            }
            (Some(nature), Some(command)) => {
                match command {
                    OrchestrationCommands::Sessions { limit } => {
                        let sessions_reporting = SessionReport::new(
                            &self.state_db_fs_path,
                            Some((*nature).clone().into())
                        );
                        let mut sessions = sessions_reporting.fetch_orchestration_sessions()?;
                        if let Some(lim) = limit {
                            sessions.truncate(*lim);
                        }
                        sessions_reporting.display_orchestration_sessions(sessions);
                    }
                    _ => anyhow::bail!("Using both nature and command is only supported for Sessions"),
                }
            }
            (None, None) => anyhow::bail!(
                "Use either a nature or transform to orchestrate. `surveilr orchestrate -n <nature>` or `surveilr orchestrate transform`"
            ),
        };

        Ok(())
    }
}