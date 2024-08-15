use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};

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

// impl TransformArgs {
//     fn to_pretty_json(&self) -> anyhow::Result<String> {
//         serde_json::to_string_pretty(self)
//             .map_err(|e| anyhow!("Failed to serialize to pretty JSON: {}", e))
//     }

//     pub fn transform(&self) -> anyhow::Result<()> {
//         let transformer: Box<dyn Transformer> = match &self.command {
//             TransformCommands::Html { css_select, .. } => Box::new(HtmlTransformer::new(
//                 css_select.to_vec(),
//                 self.state_db_fs_path.clone(),
//                 self.to_pretty_json()?,
//             )),
//             TransformCommands::Csv {} => Box::new(CsvTransformer::new(
//                 &self.state_db_fs_path,
//                 &self.to_pretty_json()?,
//             )),
//             _ => return Err(anyhow!("Unsupported")),
//         };
//         transformer.insert(self.reset_transforms, self.reduce_data_duplication)?;
//         Ok(())
//     }
// }
