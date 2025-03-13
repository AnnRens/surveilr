use std::{fs::File, io::BufReader};

use clap::{Args, Subcommand};
use rand::{distributions::Alphanumeric, thread_rng, Rng};
use resource_serde::{
    behaviour::{Behaviour, OsqueryMsBehavior},
    persist::{upserted_device, DbConn},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod endpoint;
mod functions;
mod implementation;
mod server;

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

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum OsqueryMsCommands {
    /// create and manage behaviors for osQuery node query configurations`
    Behaviour {
        /// name of the behavior
        #[arg(long, short)]
        name: String,

        /// file path to the queries
        #[arg(long, short)]
        file_path: String,
    },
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
    /// if absent, it will default to a query for all nodes.
    #[arg(short, long, env = "SURVEILR_INGEST_BEHAVIOR_NAME")]
    pub behavior: Option<String>,

    /// this defines the code notebook cell name to fetch the configuration queries from.
    /// Takes a regex expression.
    #[arg(long, default_value = "osQuery Management Server (Prime)")]
    pub notebook_name: String,

    /// this defines the code notebook cell name to use as the post query filter.
    #[arg(
        long,
        default_value = "osQuery Management Server Default Filters (Prime)"
    )]
    pub result_filters_notebook_name: String,

    /// this defines the code notebook cell name to use as the policy execution.
    #[arg(long, default_value = "osQuery Management Server (Policy)")]
    pub policy_notebook_name: String,

    /// Denotes whether the server should store osQuery status logs in the RSSD.
    #[arg(long, default_value = "false")]
    pub persist_status_logs: bool,

    /// Specifies whether the server should store the raw result logs in the RSSD.
    /// Note: when enaabled, the RSSD size balloons.
    #[arg(long, default_value = "false")]
    pub persist_raw_result_logs: bool,

    /// the secret key to be sent by nodes during enrollment. Defaults to a random generated secret.
    #[arg(short='e', long, env="SURVEILR_OSQUERY_MS_ENROLL_SECRET", default_value_t = OsqueryMsArgs::default_enroll_secret())]
    enroll_secret: String,

    #[command(subcommand)]
    pub command: Option<OsqueryMsCommands>,
}

impl OsqueryMsArgs {
    fn default_enroll_secret() -> String {
        thread_rng()
            .sample_iter(&Alphanumeric)
            .take(32)
            .map(char::from)
            .collect()
    }

    fn create_osquery_ms_behavior_from_file(
        &self,
        name: &String,
        path: &str,
    ) -> anyhow::Result<String> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let value: Value = serde_json::from_reader(reader)?;

        let behavior = Behaviour {
            osquery_ms: OsqueryMsBehavior {
                code_notebook_name: Some(self.notebook_name.clone()),
                query: Some(value),
                result_filters_notebook_name: Some(self.result_filters_notebook_name.clone()),
                policy_notebook_name: Some(self.policy_notebook_name.clone()),
            },
            ..Default::default()
        };

        let conn = DbConn::new(self.state_db_fs_path.clone(), 0, None)?;
        let (device_id, _) = upserted_device(&conn.conn, &common::DEVICE)?;

        behavior.save(&conn.conn, &device_id, name)
    }

    pub async fn handle(&self) -> anyhow::Result<()> {
        match &self.command {
            Some(cmd) => match cmd {
                OsqueryMsCommands::Behaviour { name, file_path } => {
                    let behavior_id = self.create_osquery_ms_behavior_from_file(name, file_path)?;
                    println!("Behavior: {name} has been created with id: {behavior_id}");
                    Ok(())
                }
            },
            None => self.start_osquery_ms_server().await,
        }
    }

    async fn start_osquery_ms_server(&self) -> anyhow::Result<()> {
        server::start(self).await
    }
}
