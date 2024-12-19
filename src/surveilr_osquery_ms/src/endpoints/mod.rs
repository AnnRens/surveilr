use serde::{Deserialize, Serialize};

pub mod enroll;
pub mod config;
pub mod log;

const OSQUERY_MS_NODE_INSERT_SQL: &str = "INSERT INTO osquery_ms_node (
    osquery_ms_node_id, node_key, host_identifier, tls_cert_subject, os_version, platform, last_seen
) VALUES (ulid(), ?, ?, NULL, ?, ?, CURRENT_TIMESTAMP);";
const OSQUERY_MS_CONFIG_SELECT_SQL: &str = "SELECT config_json FROM osquery_ms_configuration WHERE node_key = ?;";
const OSQUERY_MS_CONFIG_INSERT_SQL: &str = "INSERT INTO osquery_ms_configuration (osquery_ms_configuration_id, node_key, config_json) VALUES (ulid(), ?, ?);";
const OSQUERY_MS_LOG_INSERT_SQL: &str = "INSERT INTO osquery_ms_log (osquery_ms_log_id, node_key, log_type, log_data) VALUES (ulid(), ?, ?, ?);";

#[derive(Deserialize)]
pub struct EnrollRequest {
    enroll_secret: String,
    host_identifier: String,
    host_details: HostDetails,
}

#[derive(Deserialize)]
struct HostDetails {
    os_version: Option<OsVersion>,
    osquery_info: Option<OsqueryInfo>,
    system_info: Option<SystemInfo>,
}

#[derive(Deserialize)]
struct OsVersion {
    platform: String,
    version: String,
}

#[derive(Deserialize)]
pub struct OsqueryInfo {
    version: String,
}

#[derive(Deserialize)]
pub struct SystemInfo {
    hostname: String,
    uuid: String,
}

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
    config_json: Option<String>,
    node_invalid: bool,
}

#[derive(Deserialize)]
pub struct LogRequest {
    node_key: String,
    log_type: String,
    log_data: String,
}

#[derive(Serialize)]
pub struct LogResponse {
    node_invalid: bool,
}