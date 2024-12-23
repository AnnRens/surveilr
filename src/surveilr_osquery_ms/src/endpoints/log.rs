use axum::{extract::State, Json};
use resource_serde::ingest::{INS_UR_INGEST_SESSION_SQL, INS_UR_SQL, UR_GRAPH_EDGE_INS_SQL};
use rusqlite::{params, Transaction};
use serde_json::json;
use sha1::{Digest, Sha1};

use crate::server::AppState;

use super::{LogRequest, LogResponse, OSQUERY_MS_LOG_INSERT_SQL};

fn add_log(tx: &Transaction, payload: &LogRequest) -> rusqlite::Result<String> {
    tx.query_row(
        OSQUERY_MS_LOG_INSERT_SQL,
        params![
            payload.node_key,
            payload.log_type,
            serde_json::to_string_pretty(&payload.data).unwrap()
        ],
        |row| row.get(0),
    )
}

pub async fn log(
    State(state): State<AppState>,
    Json(payload): Json<LogRequest>,
) -> Json<LogResponse> {
    let db = state.db.clone();
    let mut db = db.lock().unwrap();
    let tx = db.init(None, None).unwrap();

    if payload.log_type == "status" {
        if let Err(err) = add_log(&tx, &payload) {
            eprintln!("Failed to insert log entry: {}", err);
            return Json(LogResponse { node_invalid: true });
        }

        if let Err(err) = tx.commit() {
            eprintln!("Failed to commit transaction for status logging: {}", err);
            return Json(LogResponse { node_invalid: true });
        }

        return Json(LogResponse {
            node_invalid: false,
        });
    }

    if payload.log_type == "result" {
        let (behavior_conf_json, device_id, behavior_id) =
            match get_behaviour_and_device_id(&payload.node_key, &tx) {
                Ok(res) => res,
                Err(err) => {
                    eprintln!("Failed to retrieve node details: {}", err);
                    return Json(LogResponse { node_invalid: true });
                }
            };

        let ingest_session_id =
            match start_session(&tx, &behavior_id, &device_id, &behavior_conf_json) {
                Ok(res) => res,
                Err(err) => {
                    eprintln!("Failed to start ingest session for node: {}", err);
                    return Json(LogResponse { node_invalid: true });
                }
            };

        let surveilr_osquery_ms_log_id = match add_log(&tx, &payload) {
            Ok(result) => result,
            Err(err) => {
                eprintln!("Failed to insert log entry: {}", err);
                return Json(LogResponse { node_invalid: true });
            }
        };

        let uniform_resource_id: String = match tx.query_row(
            INS_UR_SQL,
            params![
                &device_id,
                &ingest_session_id,
                &None::<String>,
                "",
                "json",
                payload.data,
                {
                    let mut hasher = Sha1::new();
                    hasher.update(payload.data.to_string().as_bytes());
                    format!("{:x}", hasher.finalize())
                },
                &payload.data.to_string().as_bytes().len(),
                &None::<String>,
                &None::<String>,
                &None::<String>,
                &None::<String>,
                &None::<String>,
            ],
            |row| row.get(0),
        ) {
            Ok(id) => id,
            Err(err) => {
                eprintln!("Failed to add data to uniform resource: {}", err);
                return Json(LogResponse { node_invalid: true });
            }
        };

        {
            let mut stmt = tx.prepare(UR_GRAPH_EDGE_INS_SQL).unwrap();
            if let Err(err) = stmt.execute(params![
                "osquery-ms",
                "ingest_osquery-ms",
                surveilr_osquery_ms_log_id,
                uniform_resource_id,
                None::<&String>
            ]) {
                eprintln!(
                    "Failed to insert log entry into uniform resource graph: {}",
                    err
                );
                return Json(LogResponse { node_invalid: true });
            };
        }

        if let Err(err) = tx.commit() {
            eprintln!("Failed to commit transaction for result logging: {}", err);
            return Json(LogResponse { node_invalid: true });
        }

        return Json(LogResponse {
            node_invalid: false,
        });
    }

    // Default case for unsupported log types
    Json(LogResponse { node_invalid: true })
}

fn get_behaviour_and_device_id(
    node_key: &str,
    tx: &rusqlite::Transaction,
) -> rusqlite::Result<(String, String, String)> {
    tx.query_row(
        "SELECT b.behavior_conf_json, n.device_id, n.behavior_id
         FROM surveilr_osquery_ms_node n
         JOIN behavior b ON n.behavior_id = b.behavior_id
         WHERE n.node_key = ?1",
        rusqlite::params![node_key],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )
}

fn start_session(
    tx: &Transaction,
    behaviour_id: &str,
    device_id: &str,
    behavior_json: &str,
) -> rusqlite::Result<String> {
    tx.query_row(
        INS_UR_INGEST_SESSION_SQL,
        params![device_id, behaviour_id, behavior_json, json!({})],
        |row| row.get(0),
    )
}
