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
    pub accelerate: Option<String>,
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
