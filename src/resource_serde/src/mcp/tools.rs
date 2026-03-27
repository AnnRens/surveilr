use anyhow::{anyhow, Context, Result};
use rusqlite::{Connection, OptionalExtension};
use serde_json::json;

const MAX_QUERY_LENGTH: usize = 5000;
const DEFAULT_LIMIT: usize = 10;
const MAX_LIMIT: usize = 50;
const MAX_TEXT_LENGTH: usize = 200;

/// Truncate text values to reduce token usage for small LLMs
fn truncate_text(text: String) -> serde_json::Value {
    if text.len() > MAX_TEXT_LENGTH {
        serde_json::json!(format!("{}... ({} chars total)", &text[..MAX_TEXT_LENGTH], text.len()))
    } else {
        serde_json::json!(text)
    }
}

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
                    truncate_text(String::from_utf8_lossy(v).to_string())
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
    // Validate table or view exists
    let object_type: Option<String> = conn
        .query_row(
            "SELECT type FROM sqlite_master WHERE (type='table' OR type='view') AND name=?",
            [table_name],
            |row| row.get(0),
        )
        .optional()
        .context("Failed to check if table/view exists")?;

    let object_type = object_type.ok_or_else(|| anyhow!("Table or view '{}' not found", table_name))?;

    // Get row count
    let row_count: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM {}", table_name), [], |row| {
            row.get(0)
        })
        .context("Failed to get row count")?;

    // Get column information (works for both tables and views)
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
        "name": table_name,
        "type": object_type,
        "row_count": row_count,
        "columns": columns
    }))
}

/// Query ontology for information about a concept or class
pub fn query_ontology_concept(conn: &Connection, concept_name: &str) -> Result<serde_json::Value> {
    // Query ontology_classes view for the concept
    let query = format!(
        "SELECT class_uri, label, comment, definition, example, scope_note, subclass_of_full
         FROM ontology_classes
         WHERE label LIKE '%{}%' OR class_uri LIKE '%{}%'
         LIMIT 10",
        concept_name, concept_name
    );

    let mut stmt = conn.prepare(&query)?;
    let mut results = Vec::new();

    let rows = stmt.query_map([], |row| {
        Ok(json!({
            "class_uri": row.get::<_, Option<String>>(0)?,
            "label": row.get::<_, Option<String>>(1)?,
            "comment": row.get::<_, Option<String>>(2)?,
            "definition": row.get::<_, Option<String>>(3)?,
            "example": row.get::<_, Option<String>>(4)?,
            "scope_note": row.get::<_, Option<String>>(5)?,
            "subclass_of_full": row.get::<_, Option<String>>(6)?,
        }))
    })?;

    for row in rows {
        results.push(row?);
    }

    if results.is_empty() {
        return Ok(json!({
            "message": format!("No ontology concept found matching '{}'", concept_name),
            "results": []
        }));
    }

    Ok(json!({
        "concept": concept_name,
        "results": results
    }))
}

/// Explore relationships for a given class
pub fn explore_ontology_relationships(conn: &Connection, class_name: &str) -> Result<serde_json::Value> {
    // Find the class URI first
    let class_query = format!(
        "SELECT class_uri FROM ontology_classes
         WHERE label LIKE '%{}%' OR class_uri LIKE '%{}%'
         LIMIT 1",
        class_name, class_name
    );

    let class_uri: String = conn.query_row(&class_query, [], |row| row.get(0))
        .context(format!("Class '{}' not found in ontology", class_name))?;

    // Get object properties where this class is domain or range
    let props_query = format!(
        "SELECT property_uri, label, comment, domain, range, inverse_of, definition
         FROM ontology_object_properties
         WHERE domain = '{}' OR range = '{}'",
        class_uri, class_uri
    );

    let mut stmt = conn.prepare(&props_query)?;
    let mut properties = Vec::new();

    let rows = stmt.query_map([], |row| {
        Ok(json!({
            "property_uri": row.get::<_, Option<String>>(0)?,
            "label": row.get::<_, Option<String>>(1)?,
            "comment": row.get::<_, Option<String>>(2)?,
            "domain": row.get::<_, Option<String>>(3)?,
            "range": row.get::<_, Option<String>>(4)?,
            "inverse_of": row.get::<_, Option<String>>(5)?,
            "definition": row.get::<_, Option<String>>(6)?,
        }))
    })?;

    for row in rows {
        properties.push(row?);
    }

    Ok(json!({
        "class": class_name,
        "class_uri": class_uri,
        "relationships": properties
    }))
}

/// List all available ontology classes
pub fn list_ontology_classes(conn: &Connection) -> Result<serde_json::Value> {
    let query = "SELECT class_uri, label, comment FROM ontology_classes ORDER BY label";

    let mut stmt = conn.prepare(query)?;
    let mut classes = Vec::new();

    let rows = stmt.query_map([], |row| {
        Ok(json!({
            "class_uri": row.get::<_, Option<String>>(0)?,
            "label": row.get::<_, Option<String>>(1)?,
            "comment": row.get::<_, Option<String>>(2)?,
        }))
    })?;

    for row in rows {
        classes.push(row?);
    }

    Ok(json!({
        "classes": classes,
        "total": classes.len()
    }))
}

/// List all table and view names (lightweight for text-to-SQL)
pub fn list_tables(conn: &Connection) -> Result<serde_json::Value> {
    let mut stmt = conn.prepare(
        "SELECT name, type FROM sqlite_master WHERE (type='table' OR type='view') AND name NOT LIKE 'sqlite_%' ORDER BY name"
    )?;

    let objects: Vec<serde_json::Value> = stmt
        .query_map([], |row| {
            Ok(json!({
                "name": row.get::<_, String>(0)?,
                "type": row.get::<_, String>(1)?
            }))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(json!({
        "objects": objects,
        "count": objects.len()
    }))
}

/// Get column names for a specific table or view (lightweight for text-to-SQL)
pub fn get_table_columns(conn: &Connection, table_name: &str) -> Result<serde_json::Value> {
    // Validate table or view exists
    let object_type: Option<String> = conn
        .query_row(
            "SELECT type FROM sqlite_master WHERE (type='table' OR type='view') AND name=?",
            [table_name],
            |row| row.get(0),
        )
        .optional()
        .context("Failed to check if table/view exists")?;

    if object_type.is_none() {
        return Err(anyhow!("Table or view '{}' not found", table_name));
    }

    // Get column information (PRAGMA works for both tables and views)
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table_name))?;
    let columns: Vec<serde_json::Value> = stmt
        .query_map([], |row| {
            Ok(json!({
                "name": row.get::<_, String>(1)?,
                "type": row.get::<_, String>(2)?,
            }))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(json!({
        "name": table_name,
        "type": object_type.unwrap(),
        "columns": columns
    }))
}

/// Get compact schema for all tables and views (optimized for text-to-SQL with small LLMs)
pub fn get_schema_compact(conn: &Connection) -> Result<serde_json::Value> {
    let mut stmt = conn.prepare(
        "SELECT name, type FROM sqlite_master WHERE (type='table' OR type='view') AND name NOT LIKE 'sqlite_%' ORDER BY name"
    )?;

    let objects: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;

    let mut schema_objects = Vec::new();
    for (object_name, object_type) in objects {
        let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", object_name))?;
        let columns: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?;

        schema_objects.push(json!({
            "name": object_name,
            "type": object_type,
            "columns": columns
        }));
    }

    Ok(json!({
        "schema": schema_objects,
        "note": "Compact schema for text-to-SQL including tables and views. Use list_tables() and get_table_columns() for progressive discovery."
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
                        "description": "Maximum rows to return (default: 10, max: 50)",
                        "default": 10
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
