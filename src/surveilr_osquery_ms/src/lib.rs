use std::{collections::HashMap, sync::{Arc, Mutex}};

use rusqlite::Transaction;
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod cmd;
mod endpoint;
mod functions;
mod implementation;
mod server;

pub use cmd::OsqueryMsArgs;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";
const OSQUERY_MS_NODE_INSERT_SQL: &str = "INSERT INTO surveilr_osquery_ms_node (
    surveilr_osquery_ms_node_id, node_key, host_identifier, tls_cert_subject, os_version, platform, last_seen, device_id, behavior_id, osquery_version, osquery_build_platform
) VALUES (ulid(), ulid(), ?, NULL, ?, ?, CURRENT_TIMESTAMP, ?, ?, ?, ?) ON CONFLICT (host_identifier, os_version) DO UPDATE SET last_seen = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP, osquery_version = EXCLUDED.osquery_version RETURNING node_key;";
const BEHAVIOUR_CONFIG_SELECT_SQL: &str =
    "SELECT behavior_conf_json FROM behavior WHERE behavior_id = ?;";
// const OSQUERY_MS_CONFIG_INSERT_SQL: &str = "INSERT INTO surveilr_osquery_ms_configuration (surveilr_osquery_ms_configuration_id, node_key, config_json) VALUES (ulid(), ?, ?);";
const OSQUERY_MS_LOG_INSERT_SQL: &str = "INSERT INTO ur_ingest_session_osquery_ms_log (ur_ingest_session_osquery_ms_log_id, node_key, log_type, log_data, updated_at, applied_jq_filters) VALUES (ulid(), ?, ?, ?, CURRENT_TIMESTAMP, ?) 
ON CONFLICT (node_key, log_data, log_type) DO UPDATE SET updated_at = CURRENT_TIMESTAMP
RETURNING ur_ingest_session_osquery_ms_log_id;";
const OSQUERY_DISTRIBUTED_INSERT_SQL: &str = "
INSERT INTO surveilr_osquery_ms_distributed_query (
            query_id,
            node_key,
            query_name,
            query_sql,
            discovery_query,
            elaboration,
            interval,
            status,
            created_at,
            updated_at
        ) VALUES (
            ?1,
            ?2,
            ?3,
            ?4,
            ?5,
            ?6,
            ?7,
            'PENDING',
            CURRENT_TIMESTAMP,
            CURRENT_TIMESTAMP
)
";
#[derive(Deserialize)]
pub struct EnrollRequest {
    pub enroll_secret: String,
    host_identifier: String,
    host_details: HostDetails,
}

#[derive(Deserialize)]
struct HostDetails {
    os_version: Option<OsVersion>,
    osquery_info: Option<OsqueryInfo>,
    // system_info: Option<SystemInfo>,
}

#[derive(Deserialize)]
struct OsVersion {
    platform: String,
    version: String,
}

#[derive(Deserialize)]
pub struct OsqueryInfo {
    version: String,
    build_platform: String,
}

// #[derive(Deserialize)]
// pub struct SystemInfo {
//     hostname: String,
//     uuid: String,
// }

#[derive(Serialize)]
pub struct EnrollResponse {
    node_key: Option<String>,
    node_invalid: bool,
}

#[derive(Deserialize)]
pub struct ConfigRequest {
    node_key: String,
}

#[derive(Serialize)]
pub struct ConfigResponse {
    schedule: Value,
    node_invalid: bool,
}

#[derive(Deserialize)]
pub struct LogRequest {
    node_key: String,
    log_type: String,
    data: serde_json::Value,
}

#[derive(Serialize)]
pub struct LogResponse {
    node_invalid: bool,
}

#[derive(Deserialize)]
pub struct DistributedReadRequest {
    pub node_key: String,
}

#[derive(Serialize)]
pub struct DistributedReadResponse {
    pub queries: std::collections::HashMap<String, String>,
    pub discovery: Option<std::collections::HashMap<String, String>>,
    pub accelerate: Option<i32>,
    pub node_invalid: bool,
}

#[derive(Deserialize)]
pub struct DistributedWriteRequest {
    pub node_key: String,
    pub queries: std::collections::HashMap<String, serde_json::Value>,
    pub statuses: std::collections::HashMap<String, i32>,
}

#[derive(Serialize)]
pub struct DistributedWriteResponse {
    pub node_invalid: bool,
}

#[derive(Deserialize, Debug)]
pub struct CarveInitRequest {
    pub node_key: String,
    pub carve_id: String,
    pub block_count: u32,
    pub block_size: u32,
    pub carve_size: u64,
    pub request_id: String, 
}

#[derive(Serialize)]
pub struct CarveInitResponse {
    pub session_id: String,
}

#[derive(Deserialize, Debug)]
pub struct CarveBlockRequest {
    pub session_id: String,
    pub block_id: u32,
    pub request_id: String, 
    pub data: String,
    #[serde(skip, default)]
    pub node_key: String,
}

#[derive(Serialize)]
pub struct CarveBlockResponse {
    pub success: bool,
}

#[derive(Debug, Clone)]
pub struct CarveSession {
    pub block_count: u32,
    pub block_size: u32,
    pub blocks_received: HashMap<u32, String>,
    pub carve_size: u64,
    pub carve_guid: String,
    pub node_key: String,
}

#[derive(Debug, Clone)]

pub struct Carver {
    pub carved_content_home: String,
    pub file_carve_map: Arc<Mutex<HashMap<String, CarveSession>>>,
    pub carve_max_size: u64,
    pub carve_max_blocks: u32,
    pub carve_path: Option<Vec<String>>
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub enum PostProcessType {
    #[serde(rename = "sqlite")]
    Sqlite,
    #[serde(rename = "capturable-executable")]
    CapturableExecutable,
    #[serde(rename = "log-typical")]
    LogTypical,
}

#[derive(Deserialize, Debug)]
struct FileCarvingGovernance {
    #[serde(rename = "osquery-ms-interval")]
    interval: u64,
    targets: Vec<String>,
    #[serde(rename = "postProcessCarved")]
    post_process_carved: Option<PostProcessType>,
    #[serde(rename = "persistCarvedAsUR")]
    persist_carved_as_ur: Option<bool>,
}


fn get_all_node_keys(tx: &Transaction) -> rusqlite::Result<Vec<String>> {
    let mut stmt = tx.prepare("SELECT node_key FROM surveilr_osquery_ms_node WHERE last_seen > datetime('now', '-1 day')")?;
    
    let node_keys_iter = stmt.query_map([], |row| row.get::<_, String>(0))?;
    
    let mut node_keys = Vec::new();
    for node_key_result in node_keys_iter {
        node_keys.push(node_key_result?);
    }
    
    Ok(node_keys)
}