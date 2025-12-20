use super::{ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration};
use anyhow::{Context, Result};
use rusqlite::Transaction;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SingerAdapter {
    /// The RSSD path
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    /// Reduce data duplication
    pub reduce_data_duplication: bool,
    /// Reset transforms
    pub reset_transforms: bool,
    /// State mode for incremental processing
    pub state_mode: String,
}

impl SingerAdapter {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
        state_mode: String,
    ) -> Self {
        SingerAdapter {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
            state_mode,
        }
    }
}

impl Transformer for SingerAdapter {
    fn nature(&self) -> &'static str {
        "json"
    }

    fn db_path(&self) -> String {
        self.db_path.clone()
    }

    fn cli_command(&self) -> String {
        self.cmd.clone()
    }

    fn reduce_data_duplication(&self) -> bool {
        self.reduce_data_duplication
    }

    fn reset_transforms(&self) -> bool {
        self.reset_transforms
    }

    fn resources(&self, tx: &Transaction) -> anyhow::Result<Vec<ResourceContent>> {
        let mut results = Vec::new();
        
        // Get both JSON and JSONL resources for Singer adaptation
        let sql = "SELECT content, uniform_resource_id, uri FROM uniform_resource WHERE nature IN ('json', 'jsonl')";
        let mut stmt = tx.prepare_cached(sql)?;
        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            results.push(ResourceContent {
                content: row.get(0)?,
                ur_id: row.get(1)?,
                uri: row.get(2)?,
            });
        }

        Ok(results)
    }

    fn transform(&mut self, tx: &Transaction) -> Result<Vec<TransformedContent>> {
        let mut results = Vec::new();
        let resources = self.resources(tx)?;

        // Group resources by their base URI (without #L suffix) to process Singer messages together
        let mut grouped_resources: std::collections::HashMap<String, Vec<ResourceContent>> = std::collections::HashMap::new();
        
        for resource in resources {
            if self.is_singer_content(&resource.content) {
                // Extract base URI by removing #L suffix
                let base_uri = if let Some(pos) = resource.uri.rfind("#L") {
                    resource.uri[..pos].to_string()
                } else {
                    resource.uri.clone()
                };
                
                grouped_resources.entry(base_uri).or_insert_with(Vec::new).push(resource);
            }
        }

        // Process each group of Singer messages
        for (base_uri, group_resources) in grouped_resources {
            // Combine all Singer messages from the same source
            let combined_content = group_resources.iter()
                .map(|r| r.content.as_str())
                .collect::<Vec<&str>>()
                .join("\n");
            
            // Create a virtual resource with combined content
            let combined_resource = ResourceContent {
                content: combined_content,
                ur_id: group_resources[0].ur_id.clone(),
                uri: base_uri,
            };
            
            // Parse combined Singer content and extract STATE info
            let (final_state, should_process) = self.analyze_singer_state(&combined_resource.content)?;
            
            if should_process {
                let transformed_data = self.adapt_singer_content(&combined_resource, tx, &final_state)?;
                if !transformed_data.is_empty() {
                    results.push(TransformedContent {
                        ur_id: combined_resource.ur_id.clone(),
                        uri: combined_resource.uri.clone(),
                        content: transformed_data,
                        elaboration: UniformResourceTransformerElaboration {
                            uniform_resource_id: combined_resource.ur_id.clone(),
                            new_table: None,
                            from_nature: "jsonl".to_string(),
                            to_nature: "json".to_string(),
                            cmd: self.cmd.clone(),
                        },
                    });
                }
            }
        }

        Ok(results)
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
enum SingerMessage {
    #[serde(rename = "SCHEMA")]
    Schema {
        stream: String,
        schema: SingerSchema,
        key_properties: Vec<String>,
    },
    #[serde(rename = "RECORD")]
    Record {
        stream: String,
        record: Value,
        time_extracted: Option<String>,
    },
    #[serde(rename = "STATE")]
    State { value: Value },
}

#[derive(Debug, Deserialize)]
struct SingerSchema {
    #[serde(rename = "type")]
    pub schema_type: Option<Value>,
    pub properties: HashMap<String, SingerProperty>,
}

#[derive(Debug, Deserialize, Clone)]
struct SingerProperty {
    #[serde(rename = "type")]
    pub property_type: Value,
}

impl SingerAdapter {
    fn extract_filename_prefix(&self, uri: &str) -> Option<String> {
        use std::path::Path;
        let filename = Path::new(uri).file_name()?.to_str()?;
        
        // Look for patterns like "prefix.*.surveilr[jsonl].*" or "prefix.surveilr[jsonl].*"
        if let Some(pos) = filename.find(".surveilr[jsonl]") {
            let prefix_part = &filename[..pos];
            // Get the first part before any dots
            if let Some(first_dot) = prefix_part.find('.') {
                Some(prefix_part[..first_dot].to_string())
            } else {
                Some(prefix_part.to_string())
            }
        } else {
            None
        }
    }

    fn analyze_singer_state(&self, content: &str) -> Result<(Option<Value>, bool)> {
        let mut final_state: Option<Value> = None;
        let mut has_bookmarks = false;
        
        // Find the final STATE message with complete bookmarks
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            
            if let Ok(message) = serde_json::from_str::<SingerMessage>(line) {
                if let SingerMessage::State { value } = message {
                    final_state = Some(value.clone());
                    // Check if this STATE has bookmarks (indicating completion)
                    if let Some(obj) = value.as_object() {
                        if obj.contains_key("bookmarks") {
                            has_bookmarks = true;
                        }
                    }
                }
            }
        }
        
        // Determine if we should process based on state_mode
        let should_process = match self.state_mode.as_str() {
            "full" => true, // Always process everything, ignore STATE
            "latest" => has_bookmarks, // Only process if we have complete bookmarks
            _ => {
                // Check if state_mode is a timestamp - for future incremental support
                true // For now, default to processing
            }
        };
        
        Ok((final_state, should_process))
    }

    fn is_singer_content(&self, content: &str) -> bool {
        // Check if content contains Singer message types
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            
            if let Ok(message) = serde_json::from_str::<SingerMessage>(line) {
                match message {
                    SingerMessage::Schema { .. } | 
                    SingerMessage::Record { .. } | 
                    SingerMessage::State { .. } => return true,
                }
            }
        }
        false
    }

    fn adapt_singer_content(
        &self,
        resource: &ResourceContent,
        tx: &Transaction,
        _final_state: &Option<Value>,
    ) -> Result<Vec<Value>> {
        let content = &resource.content;
        let mut schemas: HashMap<String, SingerSchema> = HashMap::new();
        let mut views_created = Vec::new();

        // First pass: collect schemas
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            if let Ok(message) = serde_json::from_str::<SingerMessage>(line) {
                if let SingerMessage::Schema { stream, schema, .. } = message {
                    schemas.insert(stream, schema);
                }
            }
        }

        // Second pass: create views based on schemas
        for (stream_name, _schema) in &schemas {
            let view_name = if let Some(prefix) = self.extract_filename_prefix(&resource.uri) {
                let sanitized_prefix = self.sanitize_table_name(&prefix);
                let sanitized_stream = self.sanitize_table_name(stream_name);
                format!("{}_{}_{}", sanitized_prefix, sanitized_stream, "view")
            } else {
                format!("{}_view", self.sanitize_table_name(stream_name))
            };

            // Create view that selects from the actual table created by transform-singer
            let table_name = if let Some(prefix) = self.extract_filename_prefix(&resource.uri) {
                let sanitized_prefix = self.sanitize_table_name(&prefix);
                let sanitized_stream = self.sanitize_table_name(stream_name);
                format!("{}_{}", sanitized_prefix, sanitized_stream)
            } else {
                self.sanitize_table_name(stream_name)
            };

            // Check if the table exists first
            let table_exists_sql = format!(
                "SELECT name FROM sqlite_master WHERE type='table' AND name='{}';",
                table_name
            );
            
            let table_exists = tx.prepare(&table_exists_sql)
                .and_then(|mut stmt| stmt.query_row([], |_| Ok(true)))
                .is_ok();

            let create_view_sql = if table_exists {
                // Create view from the actual Singer table
                format!(
                    "CREATE VIEW IF NOT EXISTS {} AS 
                     SELECT *, 'view' as source_type
                     FROM {}",
                    view_name, table_name
                )
            } else {
                // Fallback: create view from uniform_resource_transform
                format!(
                    "CREATE VIEW IF NOT EXISTS {} AS 
                     SELECT 
                       uniform_resource_id,
                       uri,
                       content as transformed_content,
                       'transform' as source_type
                     FROM uniform_resource_transform 
                     WHERE uri LIKE '%{}%'",
                    view_name, resource.uri.split("#").next().unwrap_or(&resource.uri)
                )
            };

            tx.execute(&create_view_sql, [])
                .with_context(|| format!("Failed to create Singer view: {}", view_name))?;

            views_created.push(view_name);
        }

        // Return metadata about what was processed
        Ok(vec![serde_json::json!({
            "processed_streams": schemas.keys().collect::<Vec<_>>(),
            "views_created": views_created,
            "total_lines_processed": content.lines().count(),
            "uniform_resource_id": resource.ur_id
        })])
    }

    fn sanitize_table_name(&self, name: &str) -> String {
        name.chars()
            .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
            .collect()
    }
}