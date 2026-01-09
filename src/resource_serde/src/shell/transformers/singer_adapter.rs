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
    /// Stream prefix for view names
    pub stream_prefix: Option<String>,
    /// Filter streams by criteria
    pub filter: Option<String>,
}

impl SingerAdapter {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
        state_mode: String,
        stream_prefix: Option<String>,
        filter: Option<String>,
    ) -> Self {
        SingerAdapter {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
            state_mode,
            stream_prefix,
            filter,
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
        // Views need the original content to remain available, so never reduce data
        false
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
            let uri: String = row.get(2)?;
            
            // If CLI prefix is specified, only process files that match the prefix
            if let Some(cli_prefix) = &self.stream_prefix {
                if let Some(file_prefix) = self.extract_filename_prefix(&uri) {
                    // Only process if file prefix matches CLI prefix (e.g., gitlab_ matches gitlab)
                    if file_prefix == cli_prefix.trim_end_matches('_') {
                        results.push(ResourceContent {
                            content: row.get(0)?,
                            ur_id: row.get(1)?,
                            uri,
                        });
                    }
                }
            } else {
                // No CLI prefix specified, process all Singer files
                results.push(ResourceContent {
                    content: row.get(0)?,
                    ur_id: row.get(1)?,
                    uri,
                });
            }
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
                
                grouped_resources.entry(base_uri).or_default().push(resource);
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
        #[allow(dead_code)]
        key_properties: Vec<String>,
    },
    #[serde(rename = "RECORD")]
    Record {
        #[allow(dead_code)]
        stream: String,
        #[allow(dead_code)]
        record: Value,
        #[allow(dead_code)]
        time_extracted: Option<String>,
    },
    #[serde(rename = "STATE")]
    State { value: Value },
}

#[derive(Debug, Deserialize)]
struct SingerSchema {
    #[serde(rename = "type")]
    #[allow(dead_code)]
    pub schema_type: Option<Value>,
    pub properties: HashMap<String, SingerProperty>,
}

#[derive(Debug, Deserialize, Clone)]
struct SingerProperty {
    #[serde(rename = "type")]
    pub property_type: Option<Value>,
    #[serde(rename = "anyOf")]
    pub any_of: Option<Vec<Value>>,
    #[serde(rename = "items")]
    #[allow(dead_code)]
    pub items: Option<Value>,
    #[serde(rename = "properties")]
    #[allow(dead_code)]
    pub properties: Option<HashMap<String, Value>>,
    #[serde(flatten)]
    #[allow(dead_code)]
    pub additional: HashMap<String, Value>,
}

impl SingerAdapter {
    fn extract_filename_prefix(&self, uri: &str) -> Option<String> {
        use std::path::Path;
        let filename = Path::new(uri).file_name()?.to_str()?;
        
        // Look for patterns like "prefix.*.surveilr[service].*" - works for singer, meltano, airbyte
        if let Some(pos) = filename.find(".surveilr[") {
            if let Some(end_pos) = filename[pos..].find("]") {
                let service_part = &filename[pos..pos + end_pos + 1];
                // Extract service type from brackets - support multiple ELT services
                if service_part.contains("singer") || service_part.contains("meltano") || service_part.contains("airbyte") {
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
            } else {
                None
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
            
            if let Ok(SingerMessage::State { value }) = serde_json::from_str::<SingerMessage>(line) {
                final_state = Some(value.clone());
                // Check if this STATE has bookmarks (indicating completion)
                if let Some(_obj) = value.as_object().filter(|obj| obj.contains_key("bookmarks")) {
                    has_bookmarks = true;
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

            if let Ok(SingerMessage::Schema { stream, schema, .. }) = serde_json::from_str::<SingerMessage>(line) {
                schemas.insert(stream, schema);
            }
        }

        // Second pass: create views based on schemas
        for (stream_name, _schema) in &schemas {
            // Apply stream filtering if specified
            if let Some(filter) = &self.filter {
                if filter.contains("schema_name=") {
                    let filter_stream = filter.replace("schema_name=", "").replace("'", "").replace("\"", "");
                    if stream_name != &filter_stream {
                        continue; // Skip this stream
                    }
                }
            }
            
            // Use CLI prefix if specified, otherwise use filename prefix, or just stream name
            let view_name = if let Some(cli_prefix) = &self.stream_prefix {
                let sanitized_prefix = self.sanitize_table_name(cli_prefix);
                let sanitized_stream = self.sanitize_table_name(stream_name);
                format!("{}_{}", sanitized_prefix, sanitized_stream)
            } else if let Some(prefix) = self.extract_filename_prefix(&resource.uri) {
                let sanitized_prefix = self.sanitize_table_name(&prefix);
                let sanitized_stream = self.sanitize_table_name(stream_name);
                format!("{}_{}", sanitized_prefix, sanitized_stream)
            } else {
                self.sanitize_table_name(stream_name).to_string()
            };

            // Generate view SQL based on JSON schema
            let view_sql = self.generate_view_sql_from_schema(&view_name, stream_name, _schema, &resource.uri)?;

            // Execute DROP and CREATE as separate statements
            let drop_sql = format!("DROP VIEW IF EXISTS {}", view_name);
            tx.execute(&drop_sql, [])
                .with_context(|| format!("Failed to drop existing view: {}", view_name))?;
                
            tx.execute(&view_sql, [])
                .with_context(|| format!("Failed to create Singer view: {}", view_name))?;

            // Create performance indexes for this view
            // Note: Index creation is now handled generically without base_uri parsing
            
            // URI index for exact equality matching
            let index_name = format!("idx_singer_uri_{}", view_name);
            let create_index_sql = format!(
                "CREATE INDEX IF NOT EXISTS {} ON uniform_resource(uri)",
                index_name
            );
            tx.execute(&create_index_sql, [])
                .with_context(|| format!("Failed to create URI index for view: {}", view_name))?;
            
            // JSON type and stream composite index for performance
            let json_composite_index = format!("idx_singer_composite_{}", view_name);
            let create_composite_index = format!(
                "CREATE INDEX IF NOT EXISTS {} ON uniform_resource(JSON_EXTRACT(content, '$.type'), JSON_EXTRACT(content, '$.stream'), uri)",
                json_composite_index
            );
            tx.execute(&create_composite_index, [])
                .unwrap_or(0); // Non-critical, continue if fails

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

    fn determine_sqlite_type(&self, field_schema: &SingerProperty) -> &'static str {
        // Handle simple type field
        if let Some(type_val) = &field_schema.property_type {
            match type_val {
                Value::String(s) => match s.as_str() {
                    "integer" => "INTEGER",
                    "number" => "REAL",
                    "boolean" => "BOOLEAN",
                    _ => "TEXT",
                },
                Value::Array(arr) => {
                    // Handle array types like ["null", "integer"]
                    for item in arr {
                        if let Value::String(s) = item {
                            match s.as_str() {
                                "integer" => return "INTEGER",
                                "number" => return "REAL", 
                                "boolean" => return "BOOLEAN",
                                "string" => return "TEXT",
                                _ => continue,
                            }
                        }
                    }
                    "TEXT"
                },
                _ => "TEXT",
            }
        }
        // Handle anyOf field
        else if let Some(any_of) = &field_schema.any_of {
            for option in any_of {
                if let Some(obj) = option.as_object() {
                    if let Some(Value::String(s)) = obj.get("type") {
                        match s.as_str() {
                            "integer" => return "INTEGER",
                            "number" => return "REAL",
                            "boolean" => return "BOOLEAN", 
                            "string" => return "TEXT",
                            _ => continue,
                        }
                    }
                }
            }
            "TEXT"
        }
        // Default for complex objects, arrays, etc.
        else {
            "TEXT"
        }
    }

    fn generate_view_sql_from_schema(
        &self,
        view_name: &str,
        stream_name: &str,
        schema: &SingerSchema,
        source_uri: &str,
    ) -> anyhow::Result<String> {
        
        // Generate column selections from schema properties
        let mut column_selections = Vec::new();
        
        if !schema.properties.is_empty() {
            for (field_name, field_schema) in &schema.properties {
                let sanitized_field = self.sanitize_table_name(field_name);
                let json_path = format!("$.record.{}", field_name);
                
                // Determine SQLite type based on schema type
                let cast_type = self.determine_sqlite_type(field_schema);
                
                column_selections.push(format!(
                    "    CAST(JSON_EXTRACT(content, '{}') AS {}) as \"{}\"",
                    json_path, cast_type, sanitized_field
                ));
            }
        }
        
        // If no properties found, create basic columns
        if column_selections.is_empty() {
            column_selections.push("    JSON_EXTRACT(content, '$.record') as record_data".to_string());
            column_selections.push("    uniform_resource_id".to_string());
            column_selections.push("    uri".to_string());
        } else {
            // Add metadata columns
            column_selections.push("    uniform_resource_id".to_string());
            column_selections.push("    uri".to_string());
        }
        
        // Extract source URI base for exact filtering (remove #L suffixes)
        let base_uri = source_uri.split('#').next().unwrap_or(source_uri);
        
        // Performance optimization: Use exact equality by identifying the source file
        // Filter by the exact source file URI (without #L fragments) and let JSON filtering handle the rest
        let base_uri_escaped = base_uri.replace("'", "''");
        let uri_filter = format!(
            "SUBSTR(uri, 1, LENGTH('{}')) = '{}'",
            base_uri_escaped, base_uri_escaped
        );
        
        // Note: Indexes are created at the execution level, not here
        
        let create_view_sql = format!(
            "CREATE VIEW {} AS\nSELECT\n{}\nFROM uniform_resource\nWHERE {}\n  AND JSON_EXTRACT(content, '$.type') = 'RECORD'\n  AND JSON_EXTRACT(content, '$.stream') = '{}'",
            view_name,
            column_selections.join(",\n"),
            uri_filter,
            stream_name
        );
        
        // Return the view creation SQL - indexes will be created separately
        // Note: Index creation should be handled at the caller level
        
        Ok(create_view_sql)
    }
}