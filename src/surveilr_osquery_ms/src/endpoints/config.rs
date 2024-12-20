use axum::{extract::State, Json};
use rusqlite::{params, OptionalExtension};
use serde_json::Value;

use crate::server::AppState;

use super::{ConfigRequest, ConfigResponse, OSQUERY_MS_CONFIG_SELECT_SQL};

pub async fn config(
    State(state): State<AppState>,
    Json(payload): Json<ConfigRequest>,
) -> Json<ConfigResponse> {
    let db = state.db.clone();
    let mut db = db.lock().unwrap();

    let tx = db.init(None, None).unwrap();

    let config_json: Value = tx
        .query_row(
            OSQUERY_MS_CONFIG_SELECT_SQL,
            params![payload.node_key],
            |row| {
                let config_str: String = row.get(0)?;
                serde_json::from_str(&config_str)
                    .map_err(|err| rusqlite::Error::UserFunctionError(Box::new(err)))
            },
        )
        .optional()
        .map_err(|err| {
            eprintln!("Failed to retrieve configuration: {}", err);
            err
        })
        .ok()
        .flatten()
        .unwrap_or_else(|| serde_json::json!({}));

    Json(ConfigResponse {
        node_invalid: config_json.is_null(),
        schedule: config_json,
    })
}
