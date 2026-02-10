use anyhow::{anyhow, Context, Result};
use rusqlite::Connection;
use serde_json::json;

const MAX_QUERY_LENGTH: usize = 5000;
const DEFAULT_LIMIT: usize = 100;
const MAX_LIMIT: usize = 1000;

pub fn execute_query_sql(
    conn: &Connection,
    sql: &str,
    limit: Option<usize>,
) -> Result<serde_json::Value> {
    // Security: Only allow SELECT queries
    let trimmed_sql = sql.trim();
    if !trimmed_sql.to_uppercase().starts_with("SELECT") {
        return Err(anyhow!(
            "Only SELECT queries are allowed via MCP for security reasons"
        ));
    }

    // Check query length
    if sql.len() > MAX_QUERY_LENGTH {
        return Err(anyhow!(
            "Query too long. Maximum length is {} characters",
            MAX_QUERY_LENGTH
        ));
    }

    // Apply limit
    let actual_limit = limit.unwrap_or(DEFAULT_LIMIT).min(MAX_LIMIT);

    // Parse if the query already has a LIMIT clause
    let sql_with_limit = if trimmed_sql.to_uppercase().contains("LIMIT") {
        sql.to_string()
    } else {
        format!("{} LIMIT {}", sql, actual_limit)
    };

    // Execute query
    let mut stmt = conn
        .prepare(&sql_with_limit)
        .context("Failed to prepare SQL query")?;

    let column_count = stmt.column_count();
    let column_names: Vec<String> = (0..column_count)
        .map(|i| stmt.column_name(i).unwrap().to_string())
        .collect();

    let rows = stmt.query_map([], |row| {
        let mut map = serde_json::Map::new();
        for (i, col_name) in column_names.iter().enumerate() {
            let value: serde_json::Value = match row.get_ref(i)? {
                rusqlite::types::ValueRef::Null => serde_json::Value::Null,
                rusqlite::types::ValueRef::Integer(v) => serde_json::json!(v),
                rusqlite::types::ValueRef::Real(v) => serde_json::json!(v),
                rusqlite::types::ValueRef::Text(v) => {
                    serde_json::json!(String::from_utf8_lossy(v).to_string())
                }
                rusqlite::types::ValueRef::Blob(v) => {
                    // For binary data, provide hex representation
                    serde_json::json!(format!("<binary {} bytes>", v.len()))
                }
            };
            map.insert(col_name.clone(), value);
        }
        Ok(serde_json::Value::Object(map))
    })?;

    let results: Vec<serde_json::Value> = rows
        .collect::<Result<Vec<_>, _>>()
        .context("Failed to collect query results")?;

    Ok(json!({
        "rows": results,
        "row_count": results.len(),
        "columns": column_names
    }))
}

pub fn get_table_stats(conn: &Connection, table_name: &str) -> Result<serde_json::Value> {
    // Validate table name exists
    let table_exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?",
            [table_name],
            |row| row.get(0),
        )
        .context("Failed to check if table exists")?;

    if table_exists == 0 {
        return Err(anyhow!("Table '{}' not found", table_name));
    }

    // Get row count
    let row_count: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM {}", table_name), [], |row| {
            row.get(0)
        })
        .context("Failed to get row count")?;

    // Get column information
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table_name))?;
    let columns: Vec<serde_json::Value> = stmt
        .query_map([], |row| {
            Ok(json!({
                "name": row.get::<_, String>(1)?,
                "type": row.get::<_, String>(2)?,
                "notnull": row.get::<_, i32>(3)? == 1,
                "pk": row.get::<_, i32>(5)? == 1,
            }))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(json!({
        "table_name": table_name,
        "row_count": row_count,
        "columns": columns
    }))
}

pub fn list_available_tools() -> Vec<serde_json::Value> {
    vec![
        json!({
            "name": "query_sql",
            "description": "Execute a SQL query against the RSSD and return results. Only SELECT statements are allowed.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sql": {
                        "type": "string",
                        "description": "SQL query to execute (SELECT statements only)"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Maximum rows to return (default: 100, max: 1000)",
                        "default": 100
                    }
                },
                "required": ["sql"]
            }
        }),
        json!({
            "name": "get_table_stats",
            "description": "Get statistics and metadata for a specific table",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "table_name": {
                        "type": "string",
                        "description": "Name of the table to get statistics for"
                    }
                },
                "required": ["table_name"]
            }
        }),
    ]
}
