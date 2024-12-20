use axum::{extract::State, Json};
use rusqlite::params;

use crate::server::AppState;

use super::{LogRequest, LogResponse, OSQUERY_MS_LOG_INSERT_SQL};

pub async fn log(
    State(state): State<AppState>,
    Json(payload): Json<LogRequest>,
) -> Json<LogResponse> {
    let db = state.db.clone();
    // println!("{}", payload.node_key);
    let mut db = db.lock().unwrap();

    let tx = db.init(None, None).unwrap();

    let insert_result = tx.execute(
        OSQUERY_MS_LOG_INSERT_SQL,
        params![
            payload.node_key,
            payload.log_type,
            serde_json::to_string_pretty(&payload.data).unwrap()
        ],
    );

    if let Err(err) = insert_result {
        eprintln!("Failed to insert log entry: {}", err);
        return Json(LogResponse { node_invalid: true });
    }

    if let Err(err) = tx.commit() {
        eprintln!("Failed to commit transaction for logging: {}", err);
        return Json(LogResponse { node_invalid: true });
    };

    Json(LogResponse {
        node_invalid: false,
    })
}
