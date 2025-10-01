use std::collections::HashMap;

use crate::{
    implementation::{
        carve::{continue_carve, start_carve},
        distributed::{create_distributed_query, distributed_read, distributed_write},
        enroll_node, fetch_config, process_log, EnrollNodeRequestConfig,
    },
    server::AppState,
    CarveBlockRequest, CarveBlockResponse, CarveInitRequest, CarveInitResponse, ConfigRequest,
    ConfigResponse, DistributedReadRequest, DistributedReadResponse, DistributedWriteRequest,
    DistributedWriteResponse, LogRequest, LogResponse,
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
            eprintln!("Enrollment failed: {err}");
            return Json(EnrollResponse {
                node_key: None,
                node_invalid: true,
            });
        }
    };

    if let Some(node_key) = &response.node_key {
        if let Some(carve_paths) = &state.carver.carve_path {
            if !carve_paths.is_empty() {
                println!(
                    "Node {} enrolled, initiating file carves for {} paths",
                    node_key,
                    carve_paths.len()
                );

                for file_path in carve_paths {
                    let query_sql = format!(
                        "SELECT * FROM carves WHERE path = '{file_path}' AND carve = 1"
                    );
                    let safe_name = file_path.replace("/", "_").replace("\\", "_");

                    match create_distributed_query(
                        &tx,
                        node_key,
                        &format!("carve_{safe_name}"),
                        &query_sql,
                        None,
                    ) {
                        Ok(query_id) => {
                            println!(
                                "Carve request initiated for node {node_key} path: {file_path}"
                            );
                            println!("Query ID: {query_id}");
                        }
                        Err(err) => {
                            eprintln!(
                                "Failed to create carve query for path {file_path}: {err}"
                            );
                        }
                    }
                }
            }
        }
    }

    if let Err(err) = tx.commit() {
        eprintln!("Failed to commit transaction: {err}");
        return Json(EnrollResponse {
            node_key: None,
            node_invalid: true,
        });
    }

    Json(response)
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

    match process_log(
        tx,
        &payload,
        state.persist_status_logs,
        state.persist_raw_result_logs,
    ) {
        Ok(response) => Json(response),
        Err(err) => {
            eprintln!("Failed to process log: {err}");
            Json(LogResponse { node_invalid: true })
        }
    }
}

pub async fn enrollment_secret_prime(State(state): State<AppState>) -> String {
    state.enroll_secret
}

pub async fn distributed_read_endpoint(
    State(state): State<AppState>,
    Json(payload): Json<DistributedReadRequest>,
) -> Json<DistributedReadResponse> {
    let db = state.db.clone();
    
    let mut db_lock = match db.lock() {
        Ok(lock) => lock,
        Err(e) => {
            eprintln!("Failed to acquire database lock: {e}");
            return Json(DistributedReadResponse {
                queries: HashMap::new(),
                discovery: None,
                accelerate: None,
                node_invalid: true,
            });
        }
    };
    
    let tx = match db_lock.init(None, None) {
        Ok(tx) => tx,
        Err(e) => {
            eprintln!("Database initialization failed: {e}",);
            return Json(DistributedReadResponse {
                queries: HashMap::new(),
                discovery: None,
                accelerate: None,
                node_invalid: true,
            });
        }
    };

    match distributed_read(&tx, &payload) {
        Ok(response) => {
            if let Err(err) = tx.commit() {
                eprintln!("Failed to commit transaction: {err}");
                return Json(DistributedReadResponse {
                    queries: HashMap::new(),
                    discovery: None,
                    accelerate: None,
                    node_invalid: true,
                });
            }
            Json(response)
        }
        Err(err) => {
            eprintln!("Failed to process distributed read: {err}");
            Json(DistributedReadResponse {
                queries: HashMap::new(),
                discovery: None,
                accelerate: None,
                node_invalid: true,
            })
        }
    }
}

pub async fn distributed_write_endpoint(
    State(state): State<AppState>,
    Json(payload): Json<DistributedWriteRequest>,
) -> Json<DistributedWriteResponse> {
    let db = state.db.clone();
    
    let mut db_lock = match db.lock() {
        Ok(lock) => lock,
        Err(e) => {
            eprintln!("Failed to acquire database lock in distributed_write: {e}");
            return Json(DistributedWriteResponse { node_invalid: true });
        }
    };
    
    let tx = match db_lock.init(None, None) {
        Ok(tx) => tx,
        Err(e) => {
            eprintln!("Database initialization failed in distributed_write: {e}");
            return Json(DistributedWriteResponse { node_invalid: true });
        }
    };

    match distributed_write(&tx, &payload) {
        Ok(response) => {
            if let Err(err) = tx.commit() {
                eprintln!("Failed to commit transaction: {err}");
                return Json(DistributedWriteResponse { node_invalid: true });
            }
            Json(response)
        }
        Err(err) => {
            eprintln!("Failed to process distributed write: {err}");
            Json(DistributedWriteResponse { node_invalid: true })
        }
    }
}

pub async fn carve_init(
    State(state): State<AppState>,
    Json(payload): Json<CarveInitRequest>,
    // Json(payload): Json<serde_json::Value>,
) -> Json<CarveInitResponse> {
    // println!("{payload:#?}");
    let db = state.db.clone();
    let mut db_lock = db.lock().unwrap();
    let tx = db_lock.init(None, None).unwrap();

    match start_carve(&tx, &payload, &state.carver) {
        Ok(response) => {
            if let Err(err) = tx.commit() {
                eprintln!("Failed to commit transaction: {err}");
                return Json(CarveInitResponse {
                    session_id: String::new(),
                });
            }
            Json(response)
        }
        Err(err) => {
            eprintln!("Failed to initialize carve: {err}");
            Json(CarveInitResponse {
                session_id: String::new(),
            })
        }
    }
    // todo!()
}

pub async fn carve_block(
    State(state): State<AppState>,
    Json(payload): Json<CarveBlockRequest>,
) -> Json<CarveBlockResponse> {
    // println!("{payload:#?}");
    let db = state.db.clone();
    let mut db_lock = db.lock().unwrap();
    let tx = db_lock.init(None, None).unwrap();

    match continue_carve(
        &tx,
        &payload,
        &state.carver.carved_content_home,
        &state.carver.file_carve_map,
    ) {
        Ok(response) => {
            if let Err(err) = tx.commit() {
                eprintln!("Failed to commit transaction: {err}");
                return Json(CarveBlockResponse { success: false });
            }
            Json(response)
        }
        Err(err) => {
            eprintln!("Failed to process carve block: {err}");
            Json(CarveBlockResponse { success: false })
        }
    }
}
