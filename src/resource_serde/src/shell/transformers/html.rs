use anyhow::anyhow;
use html_parser::Dom;
use rusqlite::Transaction;
use scraper::{Html, Selector};

use super::{
    ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration,
};

#[derive(Debug, Clone)]
pub struct HtmlTransformer {
    /// The select query name is first, followed by the selector itself
    pub css_selectors: Vec<(String, String)>,
    /// The RSSD path.
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    pub reduce_data_duplication: bool,
    /// Reset the transformations
    pub reset_transforms: bool,
}

impl HtmlTransformer {
    pub fn new(css_select: Vec<String>, db_path: String, cmd: String) -> Self {
        let css_selectors = css_select
            .iter()
            .filter_map(|s| {
                let parts: Vec<&str> = s.splitn(2, ':').collect();
                if parts.len() == 2 {
                    Some((parts[0].to_string(), parts[1].to_string()))
                } else {
                    eprintln!(
                        "Warning: Invalid css_select format '{}'. Expected format 'name:selector'.",
                        s
                    );
                    None
                }
            })
            .collect::<Vec<_>>();
        HtmlTransformer {
            css_selectors,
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

    fn convert_html_to_value(&self, html: &str) -> anyhow::Result<serde_json::Value> {
        let html = ammonia::clean(html);
        let parsed_html = Dom::parse(&html)
            .map_err(|err| anyhow!("Failed to parse HTML element.\nError: {err:#?}"))?;
        let json_string = parsed_html.to_json_pretty()?;

        let mut json_value: serde_json::Value = serde_json::from_str(&json_string)
            .map_err(|err| anyhow!("Failed to parse JSON string.\nError: {err:#?}"))?;

        if let Some(children) = json_value["children"].take().as_array_mut() {
            if !children.is_empty() {
                // Take the first element from the array
                let first_child = children.remove(0);
                Ok(first_child)
            } else {
                Err(anyhow!("No children found in the parsed HTML JSON."))
            }
        } else {
            Err(anyhow!(
                "Expected a 'children' array in the parsed HTML JSON."
            ))
        }
    }
}

impl Transformer for HtmlTransformer {
    fn nature(&self) -> &'static str {
        "html"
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
                content: html,
                uri,
            } = resource;

            let ur_transform_elaboration = UniformResourceTransformerElaboration {
                uniform_resource_id: ur_id.clone(),
                new_table: None,
                from_nature: String::from("html"),
                to_nature: String::from("json"),
                cmd: self.cli_command().clone(),
            };

            if self.css_selectors.is_empty() {
                let content = self.convert_html_to_value(&html)?;
                tcs.push(TransformedContent {
                    ur_id: ur_id.clone(),
                    uri: format!("{uri}/json"),
                    content: vec![content],
                    elaboration: ur_transform_elaboration,
                });
            } else {
                for (select_query_name, css_selector) in &self.css_selectors {
                    let fragment = Html::parse_fragment(&html);
                    let selector = Selector::parse(css_selector)
                        .map_err(|err| anyhow!("Failed to parse CSS selector.\nError: {err:#?}"))?;

                    let elements_json_values = fragment
                        .select(&selector)
                        .map(|el| {
                            let element_html = el.html();
                            self.convert_html_to_value(&element_html)
                        })
                        .collect::<anyhow::Result<Vec<serde_json::Value>>>()?;

                    let uri = format!("css-select:{}", select_query_name);
                    tcs.push(TransformedContent {
                        ur_id: ur_id.clone(),
                        uri,
                        content: elements_json_values,
                        elaboration: ur_transform_elaboration.clone(),
                    });
                }
            }
        }

        Ok(tcs)
    }
}
