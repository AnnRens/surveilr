use clap::Args;
use serde::Serialize;

#[derive(Debug, Args, Clone, Serialize)]
pub struct OsqueryMsArgs {
    #[arg(short, long, default_value = "8080")]
    port: u16,

    #[arg(short, long, default_value = "key.pem")]
    key: String,

    // path to certificate for server
    #[arg(short, long, default_value = "cert.pem")]
    certificate: String,

    #[arg(long)]
    use_enroll_secret: String,
}

impl OsqueryMsArgs {
    pub fn start_osquery_ms_server(&self) -> anyhow::Result<()> {
        todo!()
    }
}