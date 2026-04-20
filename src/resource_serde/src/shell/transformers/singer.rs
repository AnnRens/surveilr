use super::{ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration};
use anyhow::{Context, Result};
use rusqlite::Transaction;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SingerTransformer {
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
    /// Stream prefix for table names
    pub stream_prefix: Option<String>,
    /// Filter streams by criteria
    pub filter: Option<String>,
}

impl SingerTransformer {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
        state_mode: String,
        stream_prefix: Option<String>,
        filter: Option<String>,
    ) -> Self {
        SingerTransformer {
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

impl Transformer for SingerTransformer {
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
        
        // Get all JSON and JSONL resources and filter for Singer service dynamically
        let sql = "SELECT content, uniform_resource_id, uri FROM uniform_resource WHERE nature IN ('json', 'jsonl')";
        let mut stmt = tx.prepare_cached(sql)?;
        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            let uri: String = row.get(2)?;
            
            // Only process if this is a Singer service file or regular JSON/JSONL
            if self.is_singer_service(&uri) || !self.has_service_bracket(&uri) {
                results.push(ResourceContent {
                    content: row.get(0)?,
                    ur_id: row.get(1)?,
                    uri,
                    file_path_abs: None,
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
                file_path_abs: None,
            };
            
            // Parse combined Singer content and extract STATE info
            let (final_state, should_process) = self.analyze_singer_state(&combined_resource.content)?;
            
            if should_process {
                let transformed_data = self.transform_singer_content_with_state(&combined_resource, tx, &final_state)?;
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
        stream: String,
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
    pub property_type: Value,
}

impl SingerProperty {
    fn to_sql_type(&self) -> &str {
        match &self.property_type {
            Value::String(type_str) => match type_str.as_str() {
                "string" => "TEXT",
                "number" | "integer" => "REAL",
                "boolean" => "INTEGER",
                _ => "TEXT",
            },
            Value::Array(types) => {
                for type_val in types {
                    if let Value::String(type_str) = type_val {
                        if type_str != "null" {
                            return match type_str.as_str() {
                                "string" => "TEXT",
                                "number" | "integer" => "REAL",
                                "boolean" => "INTEGER",
                                _ => "TEXT",
                            };
                        }
                    }
                }
                "TEXT"
            }
            _ => "TEXT",
        }
    }
}

impl SingerTransformer {
    fn extract_filename_prefix(&self, uri: &str) -> Option<String> {
        // Extract filename prefix from URIs like:
        // - "github.singer.surveilr[singer].sh" -> "github"  
        // - "/path/to/csv.meltano.surveilr[meltano].py" -> "csv"
        // - "database.postgres.surveilr[airbyte].js" -> "database"
        
        use std::path::Path;
        let filename = Path::new(uri).file_name()?.to_str()?;
        
        // Look for patterns like "prefix.*.surveilr[service].*" or "prefix.surveilr[service].*"
        if let Some(pos) = filename.find(".surveilr[") {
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
    
    fn flatten_schema_properties(&self, properties: &HashMap<String, SingerProperty>) -> HashMap<String, SingerProperty> {
        let mut flattened = HashMap::new();
        
        for (key, prop) in properties {
            // For now, keep properties as-is. In a full implementation, we'd recursively
            // flatten nested objects using double underscore notation (object__property)
            flattened.insert(key.clone(), prop.clone());
        }
        
        flattened
    }
    
    fn flatten_record_data(&self, record: &Value) -> HashMap<String, Value> {
        let mut flattened = HashMap::new();
        
        if let Value::Object(obj) = record {
            for (key, value) in obj {
                match value {
                    Value::Object(nested_obj) => {
                        // Flatten nested objects with double underscore
                        for (nested_key, nested_value) in nested_obj {
                            let flattened_key = format!("{}__{}",  key, nested_key);
                            flattened.insert(flattened_key, nested_value.clone());
                        }
                    }
                    Value::Array(_) => {
                        // Store arrays as JSON strings (target-sqlite style)
                        flattened.insert(key.clone(), Value::String(value.to_string()));
                    }
                    _ => {
                        flattened.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        
        flattened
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

    fn transform_singer_content_with_state(
        &self,
        resource: &ResourceContent,
        tx: &Transaction,
        _final_state: &Option<Value>,
    ) -> Result<Vec<Value>> {
        // For now, use the same logic as before
        // TODO: Implement incremental processing using final_state bookmarks
        self.transform_singer_content(resource, tx)
    }

    fn transform_singer_content(
        &self,
        resource: &ResourceContent,
        tx: &Transaction,
    ) -> Result<Vec<Value>> {
        let content = &resource.content;
        let mut schemas: HashMap<String, SingerSchema> = HashMap::new();
        let mut tables_created = Vec::new();

        // First pass: create tables from SCHEMA messages
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            if let Ok(message) = serde_json::from_str::<SingerMessage>(line) {
                if let SingerMessage::Schema { stream, schema, .. } = message {
                    self.create_singer_table(tx, &stream, &schema, &resource.uri)?;
                    let table_name = if let Some(prefix) = self.extract_filename_prefix(&resource.uri) {
                        let sanitized_prefix = self.sanitize_table_name(&prefix);
                        let sanitized_stream = self.sanitize_table_name(&stream);
                        format!("{}_{}", sanitized_prefix, sanitized_stream)
                    } else {
                        self.sanitize_table_name(&stream)
                    };
                    tables_created.push(table_name);
                    schemas.insert(stream, schema);
                }
            }
        }

        // Second pass: insert records
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            if let Ok(message) = serde_json::from_str::<SingerMessage>(line) {
                if let SingerMessage::Record { stream, record, .. } = message {
                    if let Some(schema) = schemas.get(&stream) {
                        self.insert_singer_record(tx, &stream, &record, schema, &resource.uri)?;
                    }
                }
            }
        }

        // Return metadata about what was processed
        Ok(vec![serde_json::json!({
            "processed_streams": schemas.keys().collect::<Vec<_>>(),
            "tables_created": tables_created,
            "total_lines_processed": content.lines().count(),
            "uniform_resource_id": resource.ur_id
        })])
    }

    fn create_singer_table(
        &self,
        tx: &Transaction,
        stream_name: &str,
        schema: &SingerSchema,
        uri: &str,
    ) -> Result<()> {
        let mut columns = Vec::new();

        // Flatten nested properties target-sqlite style
        let flattened_properties = self.flatten_schema_properties(&schema.properties);
        
        for (prop_name, prop_def) in flattened_properties {
            let sql_type = prop_def.to_sql_type();
            let safe_name = self.sanitize_column_name(&prop_name);
            columns.push(format!("\"{}\" {}", safe_name, sql_type));
        }

        // Add __loaded_at timestamp column (target-sqlite compatibility)
        columns.push("\"__loaded_at\" TIMESTAMP DEFAULT CURRENT_TIMESTAMP".to_string());

        // Create table name with filename prefix if available
        let table_name = if let Some(prefix) = self.extract_filename_prefix(uri) {
            let sanitized_prefix = self.sanitize_table_name(&prefix);
            let sanitized_stream = self.sanitize_table_name(stream_name);
            format!("{}_{}", sanitized_prefix, sanitized_stream)
        } else {
            // Use stream name directly (no singer_ prefix for target-sqlite compatibility)
            self.sanitize_table_name(stream_name)
        };
        let create_sql = format!(
            "CREATE TABLE IF NOT EXISTS {} ({})",
            table_name,
            columns.join(", ")
        );

        tx.execute(&create_sql, [])
            .with_context(|| format!("Failed to create Singer table for stream: {}", stream_name))?;

        Ok(())
    }

    fn insert_singer_record(
        &self,
        tx: &Transaction,
        stream_name: &str,
        record: &Value,
        schema: &SingerSchema,
        uri: &str,
    ) -> Result<()> {
        // Create table name with filename prefix if available
        let table_name = if let Some(prefix) = self.extract_filename_prefix(uri) {
            let sanitized_prefix = self.sanitize_table_name(&prefix);
            let sanitized_stream = self.sanitize_table_name(stream_name);
            format!("{}_{}", sanitized_prefix, sanitized_stream)
        } else {
            // Use stream name directly (target-sqlite compatibility)
            self.sanitize_table_name(stream_name)
        };

        // Flatten the record data target-sqlite style
        let flattened_record = self.flatten_record_data(record);
        let flattened_properties = self.flatten_schema_properties(&schema.properties);

        let mut column_names = Vec::new();
        let mut placeholders = Vec::new();
        let mut value_strings = Vec::new();

        // Build values using flattened properties
        for prop_name in flattened_properties.keys() {
            let safe_name = self.sanitize_column_name(prop_name);
            column_names.push(safe_name);
            placeholders.push("?");

            let value_str = match flattened_record.get(prop_name) {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Number(n)) => {
                    if let Some(i) = n.as_i64() {
                        i.to_string()
                    } else if let Some(f) = n.as_f64() {
                        f.to_string()
                    } else {
                        n.to_string()
                    }
                }
                Some(Value::Bool(b)) => {
                    if *b {
                        "1".to_string()
                    } else {
                        "0".to_string()
                    }
                }
                Some(value) => serde_json::to_string(value).unwrap_or_default(),
                None => "".to_string(),
            };
            value_strings.push(value_str);
        }

        // Add __loaded_at timestamp
        column_names.push("__loaded_at".to_string());
        placeholders.push("CURRENT_TIMESTAMP");

        // Convert to refs
        let values: Vec<&dyn rusqlite::ToSql> = value_strings
            .iter()
            .map(|s| s as &dyn rusqlite::ToSql)
            .collect();

        let insert_sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            table_name,
            column_names.iter().map(|name| format!("\"{}\"", name)).collect::<Vec<_>>().join(", "),
            placeholders.join(", ")
        );

        tx.execute(&insert_sql, &values[..])
                .with_context(|| {
                    format!(
                        "Failed to insert record into Singer table: {}",
                        table_name
                    )
                })?;

        Ok(())
    }

    fn is_singer_service(&self, uri: &str) -> bool {
        // Check if URI contains [singer] service bracket
        uri.contains(".surveilr[singer].")
    }

    fn has_service_bracket(&self, uri: &str) -> bool {
        // Check if URI has any service bracket pattern
        use regex::Regex;
        let pattern = Regex::new(r"\.surveilr\[(?P<service>\w+)\]\.").unwrap();
        pattern.is_match(uri)
    }

    fn sanitize_table_name(&self, name: &str) -> String {
        name.chars()
            .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
            .collect()
    }

    fn sanitize_column_name(&self, name: &str) -> String {
        let sanitized = name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
            .collect::<String>();

        // Check for SQL reserved keywords and handle them
        match sanitized.to_lowercase().as_str() {
            "order" | "group" | "table" | "select" | "where" | "from" | "join" | "index" | 
            "default" | "commit" | "primary" | "key" | "foreign" | "references" => {
                format!("{}_", sanitized) // Add underscore suffix for reserved keywords
            }
            _ => {
                // For target-sqlite compatibility, don't add col_ prefix
                if sanitized.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                    format!("_{}", sanitized) // Add underscore prefix only if starts with number
                } else {
                    sanitized
                }
            }
        }
    }
}