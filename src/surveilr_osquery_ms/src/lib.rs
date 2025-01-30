use clap::Args;
use rand::{distributions::Alphanumeric, thread_rng, Rng};
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod endpoint;
mod functions;
mod implementation;
mod server;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";
const OSQUERY_MS_NODE_INSERT_SQL: &str = "INSERT INTO surveilr_osquery_ms_node (
    surveilr_osquery_ms_node_id, node_key, host_identifier, tls_cert_subject, os_version, platform, last_seen, device_id, behavior_id
) VALUES (ulid(), ulid(), ?, NULL, ?, ?, CURRENT_TIMESTAMP, ?, ?) ON CONFLICT (host_identifier, os_version) DO UPDATE SET last_seen = CURRENT_TIMESTAMP RETURNING node_key;";
const BEHAVIOUR_CONFIG_SELECT_SQL: &str =
    "SELECT behavior_conf_json FROM behavior WHERE behavior_id = ?;";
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

#[derive(Debug, Args, Clone, Serialize)]
pub struct OsqueryMsArgs {
    /// Host to bind the server to
    #[arg(long, default_value = "localhost")]
    host: String,

    /// HTTPS port to bind the server to
    #[arg(short, long, default_value = "3000")]
    port: u16,

    /// http port to bind the server to
    #[arg(long, default_value = "8080")]
    http_port: u16,

    /// Path to the certificate file
    #[arg(short, long, default_value = "cert.pem")]
    cert: String,

    /// Path to the private key file
    #[arg(short, long, default_value = "key.pem")]
    key: String,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// the behavior name in `behavior` table to configure the queries the node will execute,
    /// if absent, it will default to a simpe `select * from processes` query for all nodes.
    #[arg(short, long, env = "SURVEILR_INGEST_BEHAVIOR_NAME")]
    pub behavior: Option<String>,

    /// the secret key to be sent by nodes during enrollment. Defaults to a random generated secret.
    #[arg(short='e', long, env="SURVEILR_OSQUERY_MS_ENROLL_SECRET", default_value_t = OsqueryMsArgs::default_enroll_secret())]
    enroll_secret: String,
}

impl OsqueryMsArgs {
    fn default_enroll_secret() -> String {
        thread_rng()
            .sample_iter(&Alphanumeric)
            .take(32)
            .map(char::from)
            .collect()
    }

    pub async fn start_osquery_ms_server(&self) -> anyhow::Result<()> {
        server::start(self).await
    }
}
