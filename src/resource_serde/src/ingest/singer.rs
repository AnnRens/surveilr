use anyhow::{Context, Result};
use rusqlite::{Connection, Transaction};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum SingerMessage {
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
pub struct SingerSchema {
    #[serde(rename = "type")]
    pub schema_type: Option<Value>,
    pub properties: HashMap<String, SingerProperty>,
}

#[derive(Debug, Deserialize)]
pub struct SingerProperty {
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
            }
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

pub fn ingest_singer_tap(
    tx: &Transaction,
    jsonl_file_path: &str,
    _device_id: &str,
    _ingest_session_id: &str,
) -> Result<()> {
    let content = std::fs::read_to_string(jsonl_file_path)
        .with_context(|| format!("Failed to read Singer tap file: {}", jsonl_file_path))?;

    let mut schemas: HashMap<String, SingerSchema> = HashMap::new();

    // First pass: create tables from schemas
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if let Ok(message) = serde_json::from_str::<SingerMessage>(line) {
            if let SingerMessage::Schema { stream, schema, .. } = message {
                create_singer_table(tx, &stream, &schema)?;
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
                    insert_singer_record(tx, &stream, &record, schema)?;
                }
            }
        }
    }

    Ok(())
}

fn create_singer_table(tx: &Transaction, stream_name: &str, schema: &SingerSchema) -> Result<()> {
    let mut columns = Vec::new();
    
    for (prop_name, prop_def) in &schema.properties {
        let sql_type = prop_def.to_sql_type();
        let safe_name = sanitize_column_name(prop_name);
        columns.push(format!("{} {}", safe_name, sql_type));
    }

    let table_name = format!("singer_{}", sanitize_table_name(stream_name));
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
    tx: &Transaction,
    stream_name: &str,
    record: &Value,
    schema: &SingerSchema,
) -> Result<()> {
    let table_name = format!("singer_{}", sanitize_table_name(stream_name));
    
    if let Value::Object(record_obj) = record {
        let mut column_names = Vec::new();
        let mut placeholders = Vec::new();
        let mut value_strings = Vec::new();

        // Build values as strings first
        for (prop_name, _) in &schema.properties {
            let safe_name = sanitize_column_name(prop_name);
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
                },
                Some(Value::Bool(b)) => if *b { "1".to_string() } else { "0".to_string() },
                Some(value) => serde_json::to_string(value).unwrap_or_default(),
                None => "".to_string(),
            };
            value_strings.push(value_str);
        }

        // Convert to refs
        let values: Vec<&dyn rusqlite::ToSql> = value_strings.iter()
            .map(|s| s as &dyn rusqlite::ToSql)
            .collect();

        let insert_sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            table_name,
            column_names.join(", "),
            placeholders.join(", ")
        );

        tx.execute(&insert_sql, &values[..])
            .with_context(|| format!("Failed to insert record into Singer table: {}", table_name))?;
    }

    Ok(())
}

fn sanitize_table_name(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

fn sanitize_column_name(name: &str) -> String {
    let sanitized = name.chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect::<String>();
    
    // Add col_ prefix to avoid any SQL reserved keyword conflicts
    if sanitized.chars().next().map_or(false, |c| c.is_ascii_digit()) {
        format!("col_{}", sanitized)
    } else {
        format!("col_{}", sanitized)
    }
}