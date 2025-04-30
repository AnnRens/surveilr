use anyhow::anyhow;
use clap::Parser;
use mdq::cli::Cli;
use mdq::run_in_memory;
use rusqlite::Transaction;
use serde_json::Value;

use super::{
    ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration,
};

#[derive(Debug, Clone)]
pub struct MarkdownTransformer {
    /// The query name is first, followed by the selector itself
    pub md_selectors: Vec<(String, String)>,
    /// The RSSD path.
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    pub reduce_data_duplication: bool,
    /// Reset the transformations
    pub reset_transforms: bool,
}

impl MarkdownTransformer {
    pub fn new(md_select: Vec<String>, db_path: String, cmd: String) -> Self {
        let md_selectors = md_select
            .iter()
            .filter_map(|s| {
                let parts: Vec<&str> = s.splitn(2, ':').collect();
                if parts.len() == 2 {
                    Some((parts[0].to_string(), parts[1].to_string()))
                } else {
                    eprintln!(
                        "Warning: Invalid md_select format '{}'. Expected format 'name:selector'.",
                        s
                    );
                    None
                }
            })
            .collect::<Vec<_>>();
        MarkdownTransformer {
            md_selectors,
            db_path,
            cmd,
            reduce_data_duplication: true,
            reset_transforms: false,
        }
    }

    pub fn set_reduce_data_duplication(&mut self, duplicate: bool) {
        self.reduce_data_duplication = duplicate
    }

    pub fn set_resource_transforms(&mut self, reset: bool) {
        self.reset_transforms = reset
    }

    fn convert_md_to_json(&self, md: &str) -> anyhow::Result<Value> {
        let cli = Cli::try_parse_from(["mdq", "--output", "json"])
            .map_err(|e| anyhow!("Failed to parse CLI arguments: {}", e))?;
        
        let (success, output) = run_in_memory(&cli, md);
        
        if success {
            serde_json::from_str(&output)
                .map_err(|err| anyhow!("Failed to parse JSON output from mdq: {}", err))
        } else {
            Err(anyhow!("Failed to convert markdown to JSON"))
        }
    }
    
    /// Query specific elements in a Markdown document using mdq selectors
    fn query_markdown(&self, md: &str, selector: &str) -> anyhow::Result<Vec<Value>> {
        let args = vec!["mdq", selector, "--output", "json"];
        
        let cli = Cli::try_parse_from(args)
            .map_err(|e| anyhow!("Failed to parse CLI arguments: {}", e))?;
        
        let (success, output) = run_in_memory(&cli, md);
        
        if success {
            let json_value: Value = serde_json::from_str(&output)
                .map_err(|err| anyhow!("Failed to parse JSON output from mdq: {}", err))?;
            
            match json_value {
                Value::Array(elements) => Ok(elements),
                _ => Ok(vec![json_value]),
            }
        } else {
            Err(anyhow!("Failed to query markdown with selector: {}", selector))
        }
    }
}

impl Transformer for MarkdownTransformer {
    fn nature(&self) -> &'static str {
        "md"
    }

    fn db_path(&self) -> String {
        self.db_path.clone()
    }

    fn cli_command(&self) -> String {
        self.cmd.clone()
    }

    fn reset_transforms(&self) -> bool {
        self.reset_transforms
    }

    fn reduce_data_duplication(&self) -> bool {
        self.reduce_data_duplication
    }

    fn transform(&mut self, tx: &Transaction) -> anyhow::Result<std::vec::Vec<TransformedContent>> {
        let resources = self.resources(tx)?;
        let mut tcs = Vec::new();
        
        for resource in resources {
            let ResourceContent {
                ur_id,
                content: markdown,
                uri,
            } = resource;

            let ur_transform_elaboration = UniformResourceTransformerElaboration {
                uniform_resource_id: ur_id.clone(),
                new_table: None,
                from_nature: String::from("md"),
                to_nature: String::from("json"),
                cmd: self.cli_command().clone(),
            };

            if self.md_selectors.is_empty() {
                match self.convert_md_to_json(&markdown) {
                    Ok(content) => {
                        tcs.push(TransformedContent {
                            ur_id: ur_id.clone(),
                            uri: format!("{uri}/json"),
                            content: vec![content],
                            elaboration: ur_transform_elaboration,
                        });
                    }
                    Err(err) => {
                        eprintln!("Error converting Markdown to JSON: {}", err);
                        continue; 
                    }
                }
            } else {
                for (select_query_name, md_selector) in &self.md_selectors {
                    match self.query_markdown(&markdown, md_selector) {
                        Ok(elements_json_values) => {
                            if !elements_json_values.is_empty() {
                                let uri = format!("md-select:{}", select_query_name);
                                tcs.push(TransformedContent {
                                    ur_id: ur_id.clone(),
                                    uri,
                                    content: elements_json_values,
                                    elaboration: ur_transform_elaboration.clone(),
                                });
                            } else {
                                eprintln!("Warning: Selector '{}' matched no elements", md_selector);
                            }
                        }
                        Err(err) => {
                            eprintln!(
                                "Error applying selector '{}': {}",
                                md_selector, err
                            );
                            continue; 
                        }
                    }
                }
            }
        }

        Ok(tcs)
    }
}
