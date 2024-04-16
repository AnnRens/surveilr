use anyhow::Context;
use rusqlite::params;
use serde_json::json;

use super::{upserted_device, DbConn, IngestContext, INS_UR_INGEST_SESSION_SQL};

/// Establishes a connection to the database.
pub fn establish_db_connection(state_db_fs_path: &str, command: &str) -> anyhow::Result<DbConn> {
    DbConn::new(state_db_fs_path, 0).with_context(|| {
        format!(
            "[ingest_{command}] SQLite transaction in {}",
            state_db_fs_path
        )
    })
}

pub fn start_transaction<'a>(
    dbc: &'a mut DbConn,
    state_db_fs_path: &'a Vec<String>,
    cmd: &str,
) -> anyhow::Result<rusqlite::Transaction<'a>> {
    dbc.init(Some(state_db_fs_path))
        .with_context(|| format!("[ingest_{cmd}] Failed to start a database transaction"))
}

pub fn upsert_device(tx: &rusqlite::Transaction, cmd: &str) -> anyhow::Result<(String, String)> {
    upserted_device(tx, &common::DEVICE)
        .with_context(|| format!("[ingest_{cmd}] upserted_device {}", common::DEVICE.name))
}

pub fn create_ingest_session(
    tx: &rusqlite::Transaction,
    device_id: &String,
    cmd: &str,
) -> anyhow::Result<String> {
    let session_agent = json!({
        "agent": "surveilr",
        "version": env!("CARGO_PKG_VERSION")
    });
    tx.query_row(
        INS_UR_INGEST_SESSION_SQL,
        params![
            device_id,
            None::<String>,
            None::<String>,
            session_agent.to_string()
        ],
        |row| row.get(0),
    )
    .with_context(|| format!("[ingest_{cmd}] Failed to create an ingest session"))
}

pub fn finalize_transaction(tx: rusqlite::Transaction, cmd: &str) -> anyhow::Result<()> {
    tx.commit()
        .with_context(|| format!("[ingest_{cmd}] Failed to commit the transaction"))
}

/// All ingestable resource should implement this
pub trait InsertableResource {
    /// Insert a resource and return the ID of that resource. 
    /// It takes in optional arguments that the query might need
    fn insert(&self, ingest_stmts: &mut IngestContext, args: Option<(String, String, String)>) -> anyhow::Result<String>;
}
