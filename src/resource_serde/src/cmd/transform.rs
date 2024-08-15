use anyhow::anyhow;
use clap::{Args, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};

use crate::orchestrate::transformers::{CsvTransformer, HtmlTransformer, Transformer};

/// Resource transformation utilities for CSV data stored in the RSSD.
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct TransformCsvArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "true")]
    pub reduce_data_duplication: bool,
}

/// Resource transformation utilities for CSV data stored in the RSSD.
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct TransformXmlArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "true")]
    pub reduce_data_duplication: bool,
}

/// Resource transformation utilities for CSV data stored in the RSSD.
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct TransformHtmlArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "true")]
    pub reduce_data_duplication: bool,

    /// List of CSS selectors with names and values.
    /// e.g. -css-select="name_of_select_query:div > p"
    /// i.e, select all p tags in a div tag
    #[arg(short, long)]
    pub css_select: Vec<String>,

    /// Format the content should be transformed into
    #[arg(short, long, default_value = "json")]
    pub format: Format,
}

#[derive(Debug, Serialize, Clone, ValueEnum, Default, Deserialize)]
/// Format the content should be transformed into
pub enum Format {
    #[default]
    Json,
}

#[derive(Debug, Subcommand, Clone, Serialize)]
pub enum OrchestrationCommands {
    TransformCsv(TransformCsvArgs),
    TransformHtml(TransformHtmlArgs),
    TransformXml(TransformXmlArgs),
    TransformMarkdown,
}

impl OrchestrationCommands {
    pub fn create_transformer(
        &self,
        state_db_fs_path: &str,
        cmd: &str,
    ) -> anyhow::Result<Box<dyn Transformer>> {
        let transformer: Box<dyn Transformer> = match &self {
            OrchestrationCommands::TransformCsv(csv_args) => {
                let transformer = CsvTransformer::new(
                    state_db_fs_path,
                    cmd,
                    csv_args.reduce_data_duplication,
                    csv_args.reset_transforms,
                );
                Box::new(transformer)
            }
            OrchestrationCommands::TransformHtml(html_args) => {
                let mut tr = HtmlTransformer::new(
                    html_args.css_select.to_vec(),
                    state_db_fs_path.to_string(),
                    cmd.to_string(),
                );
                tr.set_reduce_data_duplication(html_args.reduce_data_duplication);
                tr.set_resource_transforms(html_args.reset_transforms);
                Box::new(tr)
            }
            _ => return Err(anyhow!("Unsupported")),
        };
        Ok(transformer)
    }
}
