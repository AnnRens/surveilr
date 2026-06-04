use anyhow::{Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

const MAX_TEXT_LENGTH: usize = 200;

/// Truncate text values to reduce token usage for small LLMs
fn truncate_text(text: String) -> serde_json::Value {
    if text.len() > MAX_TEXT_LENGTH {
        serde_json::json!(format!("{}... ({} chars total)", &text[..MAX_TEXT_LENGTH], text.len()))
    } else {
        serde_json::json!(text)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TableInfo {
    pub name: String,
    pub columns: Vec<ColumnInfo>,
    pub row_count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
    pub pk: bool,
    pub notnull: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseSchema {
    pub tables: Vec<TableInfo>,
}

pub fn get_database_schema(conn: &Connection) -> Result<DatabaseSchema> {
    let mut tables = Vec::new();

    // Get all table names (ordered by rowid DESC to show most recently created tables first)
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY rowid DESC"
    )?;

    let table_names: Vec<String> = stmt
        .query_map([], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    for table_name in table_names {
        let columns = get_table_columns(conn, &table_name)?;
        let row_count = get_table_row_count(conn, &table_name)?;

        tables.push(TableInfo {
            name: table_name,
            columns,
            row_count,
        });
    }

    Ok(DatabaseSchema { tables })
}

fn get_table_columns(conn: &Connection, table_name: &str) -> Result<Vec<ColumnInfo>> {
    let mut columns = Vec::new();
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table_name))?;

    let column_iter = stmt.query_map([], |row| {
        Ok(ColumnInfo {
            name: row.get(1)?,
            data_type: row.get(2)?,
            notnull: row.get::<_, i32>(3)? == 1,
            pk: row.get::<_, i32>(5)? == 1,
        })
    })?;

    for column in column_iter {
        columns.push(column?);
    }

    Ok(columns)
}

fn get_table_row_count(conn: &Connection, table_name: &str) -> Result<i64> {
    let count: i64 = conn
        .query_row(&format!("SELECT COUNT(*) FROM {}", table_name), [], |row| {
            row.get(0)
        })
        .context("Failed to get row count")?;

    Ok(count)
}

pub fn get_sample_rows(conn: &Connection, table_name: &str, limit: usize) -> Result<Vec<serde_json::Value>> {
    let query = format!("SELECT * FROM {} LIMIT {}", table_name, limit);
    let mut stmt = conn.prepare(&query)?;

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
                rusqlite::types::ValueRef::Blob(_) => {
                    serde_json::json!("<binary data>")
                }
            };
            map.insert(col_name.clone(), value);
        }
        Ok(serde_json::Value::Object(map))
    })?;

    rows.collect::<Result<Vec<_>, _>>()
        .context("Failed to collect sample rows")
}
