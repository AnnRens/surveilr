use axum::{extract::State, Json};
use rusqlite::{params, OptionalExtension};

use crate::server::AppState;

use super::{ConfigRequest, ConfigResponse, OSQUERY_MS_CONFIG_SELECT_SQL};

pub async fn config(
    State(state): State<AppState>,
    Json(payload): Json<ConfigRequest>,
) -> Json<ConfigResponse> {
    let db = state.db.clone();
    let mut db = db.lock().unwrap();

    let tx = db.init(None, None).unwrap();

    let config_json: Option<String> = tx
        .query_row(
            OSQUERY_MS_CONFIG_SELECT_SQL,
            params![payload.node_key],
            |row| row.get(0),
        )
        .optional()
        .map_err(|err| {
            eprintln!("Failed to retrieve configuration: {}", err);
            err
        })
        .ok()
        .flatten();

    Json(ConfigResponse {
        node_invalid: config_json.is_none(),
        config_json,
    })
}
