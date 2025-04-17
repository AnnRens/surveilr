// Add these functions to your implementation.rs file

use rusqlite::{params, Error, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    DistributedReadRequest, DistributedReadResponse, DistributedWriteRequest,
    DistributedWriteResponse, OSQUERY_DISTRIBUTED_INSERT_SQL,
};

use super::update_node_last_seen;

#[derive(Debug, Serialize, Deserialize)]
pub struct DistributedQueryStatus {
    pub query_id: String,
    pub node_key: String,
    pub query_name: String,
    pub query_sql: String,
    pub discovery_query: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DistributedQueryResult {
    pub result_id: String,
    pub query_id: String,
    pub node_key: String,
    pub results: serde_json::Value,
    pub status_code: i32,
    pub created_at: String,
}

pub fn distributed_read(
    tx: &Transaction,
    payload: &DistributedReadRequest,
) -> rusqlite::Result<DistributedReadResponse> {
    let exists: bool = tx
        .query_row(
            "SELECT 1 FROM surveilr_osquery_ms_node WHERE node_key = ?1",
            params![payload.node_key],
            |_| Ok(true),
        )
        .optional()?
        .unwrap_or(false);

    if !exists {
        return Ok(DistributedReadResponse {
            queries: HashMap::new(),
            discovery: None,
            accelerate: None,
            node_invalid: true,
        });
    }

    update_node_last_seen(tx, &payload.node_key)?;

    // pending distributed queries for this node
    let mut queries = HashMap::new();
    let mut discovery = HashMap::new();
    let mut has_discovery = false;

    let mut stmt = tx.prepare(
        "
        SELECT 
            query_id, 
            query_sql, 
            discovery_query 
        FROM 
            surveilr_osquery_ms_distributed_query 
        WHERE 
            node_key = ?1 AND 
            status = 'PENDING'
    ",
    )?;

    let rows = stmt.query_map(params![payload.node_key], |row| {
        let query_id: String = row.get(0)?;
        let query_sql: String = row.get(1)?;
        let discovery_query: Option<String> = row.get(2)?;

        Ok((query_id, query_sql, discovery_query))
    })?;

    for row_result in rows {
        let (query_id, query_sql, discovery_query) = row_result?;

        queries.insert(query_id.clone(), query_sql);

        if let Some(disc_query) = discovery_query {
            discovery.insert(query_id, disc_query);
            has_discovery = true;
        }
    }

    // accelerate this node or not
    let accelerate: Option<i32> = tx
        .query_row(
            "SELECT accelerate FROM surveilr_osquery_ms_node WHERE node_key = ?1",
            params![payload.node_key],
            |row| row.get(0),
        )
        .optional()?;

    // update queries to mark them as sent
    if !queries.is_empty() {
        let query_ids = queries
            .keys()
            .map(|k| format!("'{}'", k))
            .collect::<Vec<_>>()
            .join(",");
        let update_sql = format!(
            "UPDATE surveilr_osquery_ms_distributed_query 
            SET status = 'SENT', updated_at = CURRENT_TIMESTAMP 
            WHERE query_id IN ({}) AND status = 'PENDING'",
            query_ids
        );
        tx.execute(&update_sql, [])?;
    }

    Ok(DistributedReadResponse {
        queries,
        discovery: if has_discovery { Some(discovery) } else { None },
        accelerate,
        node_invalid: false,
    })
}

pub fn distributed_write(
    tx: &Transaction,
    payload: &DistributedWriteRequest,
) -> rusqlite::Result<DistributedWriteResponse> {
    // check if the node key is valid
    let exists: bool = tx
        .query_row(
            "SELECT 1 FROM surveilr_osquery_ms_node WHERE node_key = ?1",
            params![payload.node_key],
            |_| Ok(true),
        )
        .optional()?
        .unwrap_or(false);

    if !exists {
        return Ok(DistributedWriteResponse { node_invalid: true });
    }

    update_node_last_seen(tx, &payload.node_key)?;

    for (query_id, results) in &payload.queries {
        let _query_name: String = tx
            .query_row(
                "SELECT query_name FROM surveilr_osquery_ms_distributed_query WHERE query_id = ?1",
                params![query_id],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or_else(|| "unknown".to_string());

        let results_json = serde_json::to_string(results).unwrap();

        tx.execute(
            "INSERT INTO surveilr_osquery_ms_distributed_result (
                surveilr_osquery_ms_distributed_result_id,
                query_id,
                node_key,
                results,
                status_code
            ) VALUES (
                ulid(),
                ?1,
                ?2,
                ?3,
                ?4
            )",
            params![
                query_id,
                payload.node_key,
                results_json,
                payload.statuses.get(query_id).unwrap_or(&0)
            ],
        )?;

        tx.execute(
            "UPDATE surveilr_osquery_ms_distributed_query 
             SET status = 'COMPLETE', updated_at = CURRENT_TIMESTAMP 
             WHERE query_id = ?1",
            params![query_id],
        )?;
    }

    Ok(DistributedWriteResponse {
        node_invalid: false,
    })
}

pub fn create_distributed_query(
    tx: &Transaction,
    node_key: &str,
    query_name: &str,
    query_sql: &str,
    discovery_query: Option<&str>,
) -> rusqlite::Result<String> {
    let exists: bool = tx
        .query_row(
            "SELECT 1 FROM surveilr_osquery_ms_node WHERE node_key = ?1",
            params![node_key],
            |_| Ok(true),
        )
        .optional()?
        .unwrap_or(false);

    if !exists {
        return Err(Error::ModuleError(format!(
            "Invalid node key: {}",
            node_key
        )));
    }

    let query_id = Uuid::new_v4().to_string();

    tx.execute(
        OSQUERY_DISTRIBUTED_INSERT_SQL,
        params![
            query_id,
            node_key,
            query_name,
            query_sql,
            discovery_query,
            &None::<String>,
            3600
        ],
    )?;

    Ok(query_id)
}

pub fn create_scheduled_distributed_query(
    tx: &Transaction,
    node_key: &str,
    query_name: &str,
    query_sql: &str,
    discovery_query: Option<&str>,
    interval: i64,
    elaboration: &str,
) -> rusqlite::Result<String> {
    let exists: bool = tx
        .query_row(
            "SELECT 1 FROM surveilr_osquery_ms_node WHERE node_key = ?1",
            params![node_key],
            |_| Ok(true),
        )
        .optional()?
        .unwrap_or(false);

    if !exists {
        return Err(Error::ModuleError(format!(
            "Invalid node key: {}",
            node_key
        )));
    }

    let query_id = Uuid::new_v4().to_string();

    tx.execute(
        OSQUERY_DISTRIBUTED_INSERT_SQL,
        params![
            query_id,
            node_key,
            query_name,
            query_sql,
            discovery_query,
            elaboration,
            interval,
        ],
    )?;

    Ok(query_id)
}

pub fn create_distributed_query_for_platform(
    tx: &Transaction,
    query_name: &str,
    query_sql: &str,
    discovery_query: Option<&str>,
    platform: Option<&str>,
) -> rusqlite::Result<Vec<String>> {
    let sql = if platform.is_some() {
        "SELECT node_key FROM surveilr_osquery_ms_node WHERE LOWER(platform) = LOWER(?1)"
    } else {
        "SELECT node_key FROM surveilr_osquery_ms_node"
    };

    let mut stmt = tx.prepare(sql)?;

    let map_fn = |row: &rusqlite::Row| -> rusqlite::Result<String> { row.get(0) };

    let node_keys_iter = if let Some(platform_filter) = platform {
        stmt.query_map(params![platform_filter], map_fn)?
    } else {
        stmt.query_map(params![], map_fn)?
    };

    let mut query_ids = Vec::new();

    for node_key_result in node_keys_iter {
        let node_key = node_key_result?;
        let query_id =
            create_distributed_query(tx, &node_key, query_name, query_sql, discovery_query)?;
        query_ids.push(query_id);
    }

    Ok(query_ids)
}

pub fn set_node_accelerate(
    tx: &Transaction,
    node_key: &str,
    accelerate_seconds: Option<i32>,
) -> rusqlite::Result<()> {
    match accelerate_seconds {
        Some(seconds) => {
            tx.execute(
                "UPDATE surveilr_osquery_ms_node SET accelerate = ?1 WHERE node_key = ?2",
                params![seconds.to_string(), node_key],
            )?;
        }
        None => {
            tx.execute(
                "UPDATE surveilr_osquery_ms_node SET accelerate = NULL WHERE node_key = ?1",
                params![node_key],
            )?;
        }
    }

    Ok(())
}

pub fn list_distributed_queries(
    conn: &rusqlite::Connection,
    status_filter: Option<&str>,
) -> rusqlite::Result<Vec<DistributedQueryStatus>> {
    let mut sql = "SELECT query_id, node_key, query_name, query_sql, discovery_query, status, created_at, updated_at 
                  FROM surveilr_osquery_ms_distributed_query".to_string();

    if status_filter.is_some() {
        sql.push_str(" WHERE status = ?1");
    }

    sql.push_str(" ORDER BY created_at DESC");

    let mut stmt = conn.prepare(&sql)?;

    let map_fn = |row: &rusqlite::Row| -> rusqlite::Result<DistributedQueryStatus> {
        Ok(DistributedQueryStatus {
            query_id: row.get(0)?,
            node_key: row.get(1)?,
            query_name: row.get(2)?,
            query_sql: row.get(3)?,
            discovery_query: row.get(4)?,
            status: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        })
    };

    let query_iter = if let Some(status) = status_filter {
        stmt.query_map(params![status], map_fn)?
    } else {
        stmt.query_map([], map_fn)?
    };

    let mut queries = Vec::new();
    for query in query_iter {
        queries.push(query?);
    }

    Ok(queries)
}

pub fn get_query_results(
    conn: &rusqlite::Connection,
    query_id: &str,
) -> rusqlite::Result<Vec<DistributedQueryResult>> {
    let mut stmt = conn.prepare(
        "SELECT 
            surveilr_osquery_ms_distributed_result_id,
            query_id,
            node_key,
            results,
            status_code,
            created_at
         FROM 
            surveilr_osquery_ms_distributed_result
         WHERE 
            query_id = ?1
         ORDER BY 
            created_at DESC",
    )?;

    let result_iter = stmt.query_map(params![query_id], |row| {
        let results_str: String = row.get(3)?;
        let results: serde_json::Value =
            serde_json::from_str(&results_str).unwrap_or(serde_json::Value::Null);

        Ok(DistributedQueryResult {
            result_id: row.get(0)?,
            query_id: row.get(1)?,
            node_key: row.get(2)?,
            results,
            status_code: row.get(4)?,
            created_at: row.get(5)?,
        })
    })?;

    let mut results = Vec::new();
    for result in result_iter {
        results.push(result?);
    }

    Ok(results)
}
