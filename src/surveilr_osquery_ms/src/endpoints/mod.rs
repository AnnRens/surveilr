use serde::{Deserialize, Serialize};
use serde_json::Value;

// pub mod enroll;
// pub mod config;
// pub mod log;

const OSQUERY_MS_NODE_INSERT_SQL: &str = "INSERT INTO surveilr_osquery_ms_node (
    surveilr_osquery_ms_node_id, node_key, host_identifier, tls_cert_subject, os_version, platform, last_seen, device_id, behavior_id
) VALUES (ulid(), ulid(), ?, NULL, ?, ?, CURRENT_TIMESTAMP, ?, ?) ON CONFLICT (host_identifier, os_version) DO UPDATE SET last_seen = CURRENT_TIMESTAMP RETURNING node_key;";
const BEHAVIOUR_CONFIG_SELECT_SQL: &str = "SELECT behavior_conf_json FROM behavior WHERE behavior_id = ?;";
// const OSQUERY_MS_CONFIG_INSERT_SQL: &str = "INSERT INTO surveilr_osquery_ms_configuration (surveilr_osquery_ms_configuration_id, node_key, config_json) VALUES (ulid(), ?, ?);";
const OSQUERY_MS_LOG_INSERT_SQL: &str = "INSERT INTO ur_ingest_session_surveilr_osquery_ms_log (ur_ingest_session_surveilr_osquery_ms_log_id, node_key, log_type, log_data) VALUES (ulid(), ?, ?, ?) RETURNING ur_ingest_session_surveilr_osquery_ms_log_id;";

#[derive(Deserialize)]
pub struct EnrollRequest {
    pub enroll_secret: String,
    host_identifier: String,
    host_details: HostDetails,
}

#[derive(Deserialize)]
struct HostDetails {
    os_version: Option<OsVersion>,
    // osquery_info: Option<OsqueryInfo>,
    // system_info: Option<SystemInfo>,
}

#[derive(Deserialize)]
struct OsVersion {
    platform: String,
    version: String,
}

// #[derive(Deserialize)]
// pub struct OsqueryInfo {
//     version: String,
// }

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