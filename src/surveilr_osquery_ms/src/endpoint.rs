use crate::{
    implementation::{enroll_node, fetch_config, process_log, EnrollNodeRequestConfig},
    server::AppState,
    ConfigRequest, ConfigResponse, LogRequest, LogResponse,
};
use axum::{extract::State, Json};

use super::{EnrollRequest, EnrollResponse};

pub async fn enroll(
    State(state): State<AppState>,
    Json(payload): Json<EnrollRequest>,
    // Json(payload): Json<serde_json::Value>,
) -> Json<EnrollResponse> {
    // println!("{payload:#?}");
    let db = state.db.clone();
    let db_clone = db.clone();
    let mut db = db_clone.lock().unwrap();
    let tx = db.init(None, None).unwrap();

    let response = match enroll_node(
        &tx,
        &payload,
        &state.enroll_secret,
        EnrollNodeRequestConfig {
            behaviour_name: state.behavior_name,
            notebook_name: state.notebook_name,
            result_filters_notebook_name: state.result_filters_notebook_name,
            policy_notebook_name: state.policy_notebook_name,
        },
    ) {
        Ok(response) => response,
        Err(err) => {
            eprintln!("Enrollment failed: {}", err);
            return Json(EnrollResponse {
                node_key: None,
                node_invalid: true,
            });
        }
    };

    if let Err(err) = tx.commit() {
        eprintln!("Failed to commit transaction: {}", err);
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    }

    Json(response)
    // todo!()
}

pub async fn config(
    State(state): State<AppState>,
    Json(payload): Json<ConfigRequest>,
) -> Json<ConfigResponse> {
    let db = state.db.clone();
    let mut db = db.lock().unwrap();

    let tx = db.init(None, None).unwrap();

    match fetch_config(&tx, &payload.node_key) {
        Ok(response) => Json(response),
        Err(err) => {
            eprintln!(
                "Failed to fetch config for node {}: {}",
                payload.node_key, err
            );
            Json(ConfigResponse {
                node_invalid: true,
                schedule: serde_json::json!({}),
            })
        }
    }
}

pub async fn logger(
    State(state): State<AppState>,
    Json(payload): Json<LogRequest>,
) -> Json<LogResponse> {
    let arc_db = state.db.clone();
    let mut db = arc_db.lock().unwrap();
    let tx = db.init(None, None).unwrap();

    match process_log(tx, &payload, state.persist_status_logs, state.persist_raw_result_logs) {
        Ok(response) => Json(response),
        Err(err) => {
            eprintln!("Failed to process log: {}", err);
            Json(LogResponse { node_invalid: true })
        }
    }
}

pub async fn enrollment_secret_prime(State(state): State<AppState>) -> String {
    state.enroll_secret
}