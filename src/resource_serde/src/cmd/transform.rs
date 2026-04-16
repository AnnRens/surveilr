use anyhow::anyhow;
use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};

use crate::{
    shell::orchestration::orchestration_args::OrchestrationCommands,
    shell::transformers::{CsvTransformer, HtmlTransformer, MarkdownTransformer, SingerTransformer, SingerAdapter, OwlAdapter, SchemaOntologyGenerator, XmlTransformer, Transformer},
};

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

/// Resource transformation utilities for XML data stored in the RSSD.
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct TransformXmlArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "true")]
    pub reduce_data_duplication: bool,
}

/// Resource transformation utilities for HTML data stored in the RSSD.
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

/// Resource transformation utilities for Markdown data stored in the RSSD.
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct TransformMarkdownArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "false")]
    pub reduce_data_duplication: bool,

    /// List of Markdown query selectors with names and values.
    /// e.g. --md-select="headers:# *" to select all headers
    /// i.e, select all markdown headers
    #[arg(long = "md-select")]
    pub md_select: Vec<String>,

    /// Format the content should be transformed into
    #[arg(short, long, default_value = "json")]
    pub format: Format,
}

/// Resource transformation utilities for Singer tap data stored in the RSSD.
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct TransformSingerArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "true")]
    pub reduce_data_duplication: bool,

    /// State mode: 'latest' (use final STATE bookmarks), 'full' (ignore STATE, process all), or specific bookmark timestamp
    #[arg(short, long, default_value = "full")]
    pub state: String,

    /// Stream prefix for table/view names (e.g., 'github_' creates 'github_issues' table)
    #[arg(long)]
    pub stream_prefix: Option<String>,

    /// Filter streams by schema name (e.g., "schema_name='issues'" to process only issues stream)
    #[arg(long)]
    pub filter: Option<String>,
}

/// Resource transformation utilities for OWL ontology data stored in the RSSD.
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct TransformOwlArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "false")]
    pub reduce_data_duplication: bool,
}

/// Auto-generate OWL ontology from database schema
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct GenerateOntologyArgs {
    /// Indicates if all current transforms should be deleted before running the transform.
    #[arg(short, long, default_value = "false")]
    pub reset_transforms: bool,

    /// Nulls out the `content` table in `uniform_resource` for those content which were transformed to tables.
    #[arg(short = 'm', long, default_value = "false")]
    pub reduce_data_duplication: bool,

    /// Include system tables (sqlite_*) in ontology generation
    #[arg(long, default_value = "false")]
    pub include_system_tables: bool,

    /// Generate ontology for specific tables only (comma-separated list)
    #[arg(long)]
    pub tables: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Clone, ValueEnum, Default, Deserialize)]
/// Format the content should be transformed into
pub enum Format {
    #[default]
    Json,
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
                    None,
                    None,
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
            OrchestrationCommands::TransformXml(xml_args) => {
                let transformer = XmlTransformer::new(
                    state_db_fs_path,
                    cmd,
                    xml_args.reduce_data_duplication,
                    xml_args.reset_transforms,
                );
                Box::new(transformer)
            }
            OrchestrationCommands::TransformMarkdown(md_args) => {
                let mut tr = MarkdownTransformer::new(
                    md_args.md_select.to_vec(),
                    state_db_fs_path.to_string(),
                    cmd.to_string(),
                );
                tr.set_reduce_data_duplication(md_args.reduce_data_duplication);
                tr.set_resource_transforms(md_args.reset_transforms);
                Box::new(tr)
            }
            OrchestrationCommands::TransformSinger(singer_args) => {
                let transformer = SingerTransformer::new(
                    state_db_fs_path,
                    cmd,
                    singer_args.reduce_data_duplication,
                    singer_args.reset_transforms,
                    singer_args.state.clone(),
                    singer_args.stream_prefix.clone(),
                    singer_args.filter.clone(),
                );
                Box::new(transformer)
            }
            OrchestrationCommands::AdaptSinger(singer_args) => {
                let adapter = SingerAdapter::new(
                    state_db_fs_path,
                    cmd,
                    singer_args.reduce_data_duplication,
                    singer_args.reset_transforms,
                    singer_args.state.clone(),
                    singer_args.stream_prefix.clone(),
                    singer_args.filter.clone(),
                );
                Box::new(adapter)
            }
            OrchestrationCommands::AdaptOwl(owl_args) => {
                let adapter = OwlAdapter::new(
                    state_db_fs_path,
                    cmd,
                    owl_args.reduce_data_duplication,
                    owl_args.reset_transforms,
                );
                Box::new(adapter)
            }
            OrchestrationCommands::GenerateOntology(gen_args) => {
                let generator = SchemaOntologyGenerator::new(
                    state_db_fs_path,
                    cmd,
                    gen_args.include_system_tables,
                    gen_args.tables.clone(),
                    gen_args.reduce_data_duplication,
                    gen_args.reset_transforms,
                );
                Box::new(generator)
            }
            _ => return Err(anyhow!("Unsupported transformer type")),
        };
        Ok(transformer)
    }
}
