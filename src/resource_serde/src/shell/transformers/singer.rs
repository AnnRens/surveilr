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
}

impl SingerTransformer {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
        state_mode: String,
    ) -> Self {
        SingerTransformer {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
            state_mode,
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
        
        // Always get all Singer JSON resources - we'll filter by STATE in transform logic
        let sql = "SELECT content, uniform_resource_id, uri FROM uniform_resource WHERE nature = ?";
        let mut stmt = tx.prepare_cached(sql)?;
        let mut rows = stmt.query([self.nature()])?;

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

        for resource in resources {
            // Only process if it contains Singer messages
            if self.is_singer_content(&resource.content) {
                // Parse Singer content and extract STATE info
                let (final_state, should_process) = self.analyze_singer_state(&resource.content)?;
                
                if should_process {
                    let transformed_data = self.transform_singer_content_with_state(&resource, tx, &final_state)?;
                    if !transformed_data.is_empty() {
                        results.push(TransformedContent {
                            ur_id: resource.ur_id.clone(),
                            uri: resource.uri.clone(),
                            content: transformed_data,
                            elaboration: UniformResourceTransformerElaboration {
                                uniform_resource_id: resource.ur_id.clone(),
                                new_table: None,
                                from_nature: "json".to_string(),
                                to_nature: "json".to_string(),
                                cmd: self.cmd.clone(),
                            },
                        });
                    }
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

#[derive(Debug, Deserialize)]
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
                    self.create_singer_table(tx, &stream, &schema)?;
                    tables_created.push(format!("singer_{}", self.sanitize_table_name(&stream)));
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
                        self.insert_singer_record(tx, &stream, &record, schema)?;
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
    ) -> Result<()> {
        let mut columns = Vec::new();

        for (prop_name, prop_def) in &schema.properties {
            let sql_type = prop_def.to_sql_type();
            let safe_name = self.sanitize_column_name(prop_name);
            columns.push(format!("{} {}", safe_name, sql_type));
        }

        let table_name = format!("singer_{}", self.sanitize_table_name(stream_name));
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
    ) -> Result<()> {
        let table_name = format!("singer_{}", self.sanitize_table_name(stream_name));

        if let Value::Object(record_obj) = record {
            let mut column_names = Vec::new();
            let mut placeholders = Vec::new();
            let mut value_strings = Vec::new();

            // Build values as strings
            for (prop_name, _) in &schema.properties {
                let safe_name = self.sanitize_column_name(prop_name);
                column_names.push(safe_name);
                placeholders.push("?");

                let value_str = match record_obj.get(prop_name) {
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

            // Convert to refs
            let values: Vec<&dyn rusqlite::ToSql> = value_strings
                .iter()
                .map(|s| s as &dyn rusqlite::ToSql)
                .collect();

            let insert_sql = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                table_name,
                column_names.join(", "),
                placeholders.join(", ")
            );

            tx.execute(&insert_sql, &values[..])
                .with_context(|| {
                    format!(
                        "Failed to insert record into Singer table: {}",
                        table_name
                    )
                })?;
        }

        Ok(())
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

        // Add col_ prefix to avoid SQL reserved keyword conflicts
        format!("col_{}", sanitized)
    }
}