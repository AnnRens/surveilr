use axum::{extract::State, Json};
use rusqlite::params;

use crate::server::AppState;

use super::{
    EnrollRequest, EnrollResponse, OSQUERY_MS_CONFIG_INSERT_SQL, OSQUERY_MS_NODE_INSERT_SQL,
};

pub async fn enroll(
    State(state): State<AppState>,
    Json(payload): Json<EnrollRequest>,
) -> Json<EnrollResponse> {
    let db = state.db.clone();
    let enroll_secret = "secret123";

    if payload.enroll_secret != enroll_secret {
        eprintln!(
            "Failed verification with secret key, got: {}",
            payload.enroll_secret
        );
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    }

    let node_key = uuid::Uuid::new_v4().to_string();
    let db_clone = db.clone();
    let node_key_clone = node_key.clone();

    let mut db = db_clone.lock().unwrap();
    let tx = db.init(None, None).unwrap();

    let insert_result = tx.execute(
        OSQUERY_MS_NODE_INSERT_SQL,
        params![
            node_key_clone,
            payload.host_identifier,
            payload
                .host_details
                .os_version
                .as_ref()
                .map(|os| os.version.clone())
                .unwrap_or_default(),
            payload
                .host_details
                .os_version
                .as_ref()
                .map(|os| os.platform.clone())
                .unwrap_or_default(),
        ],
    );  

    if let Err(err) = insert_result {
        eprintln!("Failed to insert node into database: {}", err);
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    };

    let config_json = r#"{ "schedule": { "example_query": { "query": "SELECT * FROM processes;", "interval": 60 } } }"#;

    if let Err(err) = tx.execute(OSQUERY_MS_CONFIG_INSERT_SQL, params![node_key, config_json]) {
        eprintln!("Failed to add config data for node: {err}",);
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    }

    if let Err(err) = tx.commit() {
        eprintln!("Failed to commit transaction: {}", err);
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    };

    Json(EnrollResponse {
        node_key: Some(node_key),
        node_invalid: false,
    })
}
