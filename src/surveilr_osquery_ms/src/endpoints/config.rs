use axum::{extract::State, Json};
use resource_serde::behaviour::Behaviour;
use rusqlite::{params, OptionalExtension};
use serde_json::Value;

use crate::server::AppState;

use super::{ConfigRequest, ConfigResponse, BEHAVIOUR_CONFIG_SELECT_SQL};

pub async fn config(
    State(state): State<AppState>,
    Json(payload): Json<ConfigRequest>,
) -> Json<ConfigResponse> {
    let db = state.db.clone();
    let mut db = db.lock().unwrap();

    let tx = db.init(None, None).unwrap();

    let behavior_id: String = match tx.query_row(
        "SELECT behavior_id FROM surveilr_osquery_ms_node WHERE node_key = ?",
        params![payload.node_key],
        |row| row.get(0),
    ) {
        Ok(id) => id,
        Err(err) => {
            eprintln!(
                "Failed to retrieve behavior_id for node {}. Err: {}",
                payload.node_key, err
            );
            return Json(ConfigResponse {
                node_invalid: true,
                schedule: serde_json::json!({}),
            });
        }
    };

    let config_json: Value = tx
        .query_row(BEHAVIOUR_CONFIG_SELECT_SQL, params![behavior_id], |row| {
            let config_str: String = row.get(0)?;
            let full_behaviour = Behaviour::from_surveilr_cli_json(&config_str)
                .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))?;
            serde_json::from_value(full_behaviour.surveilr_cli.osquery_ms)
                .map_err(|err| rusqlite::Error::UserFunctionError(Box::new(err)))
        })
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
