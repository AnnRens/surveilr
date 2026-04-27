use clap::{Args, Subcommand};
use serde::Serialize;

use self::pgp::PgpArgs;

pub mod pgp;

/// Proxy external data sources as SQL databases for querying
#[derive(Debug, Serialize, Args, Clone)]
pub struct UdiArgs {
    #[command(subcommand)]
    commands: UdiCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum UdiCommands {
    Pgp(PgpArgs),
    /// Administrative and configuration utilities for UDI
    Admin,
}

impl UdiArgs {
    pub async fn execute(&self) -> anyhow::Result<()> {
        match &self.commands {
            UdiCommands::Pgp(args) => {
                args.register_suppliers().await;
                args.execute().await
            }
            UdiCommands::Admin => Ok(()),
        }
    }
}
