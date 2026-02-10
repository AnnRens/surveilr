use anyhow::Result;
use rusqlite::Connection;
use serde_json::json;

use super::schema::{get_database_schema, get_sample_rows};

pub fn get_schema_resource(conn: &Connection) -> Result<serde_json::Value> {
    let schema = get_database_schema(conn)?;

    Ok(json!({
        "uri": "rssd://schema",
        "name": "RSSD Schema",
        "description": "Complete Resource Surveillance State Database schema",
        "mimeType": "application/json",
        "content": schema
    }))
}

pub fn get_table_resource(conn: &Connection, table_name: &str) -> Result<serde_json::Value> {
    let schema = get_database_schema(conn)?;

    let table_info = schema
        .tables
        .iter()
        .find(|t| t.name == table_name)
        .ok_or_else(|| anyhow::anyhow!("Table '{}' not found", table_name))?;

    Ok(json!({
        "uri": format!("rssd://tables/{}", table_name),
        "name": format!("{} table", table_name),
        "description": format!("Table metadata for {}", table_name),
        "mimeType": "application/json",
        "content": {
            "columns": table_info.columns,
            "row_count": table_info.row_count
        }
    }))
}

pub fn get_sample_resource(conn: &Connection, table_name: &str) -> Result<serde_json::Value> {
    let sample_rows = get_sample_rows(conn, table_name, 10)?;

    Ok(json!({
        "uri": format!("rssd://sample/{}", table_name),
        "name": format!("Sample data from {}", table_name),
        "description": format!("First 10 rows from {} for AI to understand data format", table_name),
        "mimeType": "application/json",
        "content": sample_rows
    }))
}

pub fn list_available_resources(conn: &Connection) -> Result<Vec<serde_json::Value>> {
    let schema = get_database_schema(conn)?;
    let mut resources = Vec::new();

    // Schema resource
    resources.push(json!({
        "uri": "rssd://schema",
        "name": "RSSD Schema",
        "description": "Complete database schema",
        "mimeType": "application/json"
    }));

    // Table resources
    for table in &schema.tables {
        resources.push(json!({
            "uri": format!("rssd://tables/{}", table.name),
            "name": format!("{} table", table.name),
            "description": format!("Metadata for {} table", table.name),
            "mimeType": "application/json"
        }));

        resources.push(json!({
            "uri": format!("rssd://sample/{}", table.name),
            "name": format!("Sample from {}", table.name),
            "description": format!("Sample rows from {} table", table.name),
            "mimeType": "application/json"
        }));
    }

    Ok(resources)
}
