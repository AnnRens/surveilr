use anyhow::anyhow;
use rusqlite::Transaction;
use serde_json::Value;
use tracing::error;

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
                    None
                }
            })
            .collect::<Vec<_>>();
        MarkdownTransformer {
            md_selectors,
            db_path,
            cmd,
            reduce_data_duplication: false,
            reset_transforms: false,
        }
    }

    pub fn set_reduce_data_duplication(&mut self, duplicate: bool) {
        self.reduce_data_duplication = duplicate
    }

    pub fn set_resource_transforms(&mut self, reset: bool) {
        self.reset_transforms = reset
    }

    /// Recursively sanitizes JSON values to ensure proper escaping for SQL JSON functions
    #[allow(dead_code)]
    fn sanitize_json_value(value: &mut Value) {
        match value {
            Value::String(s) => {
                // Properly escape newlines, carriage returns, and other control characters
                *s = s.replace('\n', "\\n")
                     .replace('\r', "\\r")
                     .replace('\t', "\\t")
                     .replace('\\', "\\\\")
                     .replace('"', "\\\"")
                     .replace('\u{08}', "\\b")
                     .replace('\u{0C}', "\\f");
            }
            Value::Array(arr) => {
                for item in arr {
                    Self::sanitize_json_value(item);
                }
            }
            Value::Object(obj) => {
                for (_, v) in obj {
                    Self::sanitize_json_value(v);
                }
            }
            _ => {} // Numbers, booleans, and null don't need escaping
        }
    }

    fn convert_md_to_json(&self, md: &str) -> anyhow::Result<Value> {
        let parsed_md = mdq::md_elem::MdDoc::parse(md, &mdq::md_elem::ParseOptions::default())
            .map_err(|e| anyhow!("Failed to parse markdown: {}", e))?;
        
        let opts = mdq::output::InlineElemOptions {
            link_format: mdq::output::LinkTransform::Keep,
            renumber_footnotes: false,
        };
        let serializable = mdq::output::SerializableMd::new(&parsed_md.roots, &parsed_md.ctx, opts);
        
        let json_value = serde_json::to_value(serializable)
            .map_err(|err| anyhow!("Failed to serialize to JSON: {}", err))?;
        
        // Sanitize the JSON to ensure proper escaping for SQL JSON functions
        //Self::sanitize_json_value(&mut json_value);
        
        Ok(json_value)
    }
    
    /// Query specific elements in a Markdown document using mdq selectors
    fn query_markdown(&self, md: &str, selector: &str) -> anyhow::Result<Vec<Value>> {
        let parsed_md = mdq::md_elem::MdDoc::parse(md, &mdq::md_elem::ParseOptions::default())
            .map_err(|e| anyhow!("Failed to parse markdown: {}", e))?;
        
        let selector: mdq::select::Selector = selector.try_into()
            .map_err(|e| anyhow!("Failed to parse selector '{}': {}", selector, e))?;
        
        let (found_nodes, found_nodes_ctx) = selector.find_nodes(parsed_md)
            .map_err(|e| anyhow!("Failed to find nodes with selector: {}", e))?;
        
        if found_nodes.is_empty() {
            return Ok(vec![]);
        }
        
        let opts = mdq::output::InlineElemOptions {
            link_format: mdq::output::LinkTransform::Keep,
            renumber_footnotes: false,
        };
        let serializable = mdq::output::SerializableMd::new(&found_nodes, &found_nodes_ctx, opts);
        
        let json_value = serde_json::to_value(serializable)
            .map_err(|err| anyhow!("Failed to serialize to JSON: {}", err))?;
        
        // Sanitize the JSON to ensure proper escaping for SQL JSON functions
       // Self::sanitize_json_value(&mut json_value);
        
        match json_value.get("items").and_then(|items| items.as_array()) {
            Some(array) => {
                // Now we just return the array content as-is, since it is 
                Ok(array.clone())
            },
            None => Ok(vec![json_value]),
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
                ..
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
                    Err(_err) => {
                        error!("Error transforming file {uri}: {_err}");
                    }
                }
            } else {
                for (select_query_name, md_selector) in &self.md_selectors {
                    match self.query_markdown(&markdown, md_selector) {
                        Ok(elements_json_values) => {
                            if !elements_json_values.is_empty() {
                                let uri = format!("{uri}/md-select:{select_query_name}");
                                tcs.push(TransformedContent {
                                    ur_id: ur_id.clone(),
                                    uri,
                                    content: elements_json_values,
                                    elaboration: ur_transform_elaboration.clone(),
                                });
                            }
                        }
                        Err(_err) => {
                            error!("Error querying file {uri} with selector {select_query_name}: {_err}");                        
                        }
                    }
                }
            }
        }

        Ok(tcs)
    }
}
