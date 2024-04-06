use clap::Args;
use serde::Serialize;

/// Update `surveilr` to latest or specific version
#[derive(Debug, Serialize, Args, Clone)]
pub struct UpgradeArgs {
    /// The version to update to. If not present, it defaults to the latest.
    #[arg(short, long)]
    pub version: Option<String>,
}

impl UpgradeArgs {
    pub fn upgrade(&self) -> anyhow::Result<()> {
        Ok(())
    }
}
