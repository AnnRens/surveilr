use clap::Args;
use serde::Serialize;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

mod server;
mod endpoints;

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

    // #[arg(long)]
    // use_enroll_secret: String,
}

impl OsqueryMsArgs {
    pub async fn start_osquery_ms_server(&self) -> anyhow::Result<()> {
        server::start(self).await
    }
}
