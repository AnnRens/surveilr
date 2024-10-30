use std::path::PathBuf;

use anyhow::Context;
use clap::{Parser, Subcommand, ValueEnum};
use common::DEVICE;
use doctor::DoctorArgs;
use resource_serde::{
    cmd::{AdminArgs, CapturableExecArgs, IngestArgs, NotebooksArgs, SQLPageArgs},
    script::process_script,
    shell::{orchestration::orchestration_args::OrchestrationArgs, ShellArgs},
};
use serde::Serialize;
// #[cfg(feature = "deno")]
// use surveilr_deno_core::DenoRunArgs;
use udi::UdiArgs;
use upgrade::UpgradeArgs;

pub mod admin;
pub mod capexec;
pub mod doctor;
pub mod ingest;
pub mod notebooks;
pub mod service_management;
pub mod sql_page;
pub mod udi;
pub mod upgrade;

#[derive(Debug, Clone, Copy, ValueEnum, Default, Serialize)]
pub enum LogMode {
    Full,
    Json,
    #[default]
    Compact,
}

#[derive(Debug, Serialize, Parser, Clone)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    /// How to identify this device
    #[arg(long, num_args = 0..=1, default_value = DEVICE.name(), default_missing_value = "always", env="SURVEILR_DEVICE_NAME")]
    pub device_name: Option<String>,

    /// Pass custom SQL for surveilr initialization instead of default bootstrap.sql
    #[arg(long, env = "SURVEILR_LIFECYCLE_SQL")]
    pub lifecycle_sql: Option<String>,

    /// Turn debugging information on (repeat for higher levels)
    #[arg(short, long, action = clap::ArgAction::Count, env="SURVEILR_DEBUG")]
    pub debug: u8,

    #[command(subcommand)]
    pub command: CliCommands,

    /// Output logs in json format.
    #[clap(long, value_enum)]
    pub log_mode: Option<LogMode>,

    /// File for logs to be written to
    #[arg(long, value_parser)]
    pub log_file: Option<PathBuf>,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum CliCommands {
    Admin(AdminArgs),
    CapturableExec(CapturableExecArgs),
    Ingest(IngestArgs),
    Notebooks(NotebooksArgs),
    #[clap(name = "web-ui")]
    SQLPage(SQLPageArgs),
    #[clap(name = "udi")]
    Udi(UdiArgs),
    Upgrade(UpgradeArgs),
    Orchestrate(OrchestrationArgs),
    Doctor(DoctorArgs),
    // #[cfg(feature = "deno")]
    // Run(DenoRunArgs),
    Shell(ShellArgs),
}

pub async fn execute(cli: &Cli) -> anyhow::Result<()> {

    let script = match &cli.lifecycle_sql {
        Some(lifecycle) => {
            let script = process_script(lifecycle).await.with_context(|| {
                format!(
                    "[cli initialization] failed to process lifecycle sql: {}",
                    lifecycle
                )
            })?;
            Some(script)
        }
        None => None,
    };

    match &cli.command {
        CliCommands::Admin(args) => admin::Admin::default().execute(args,  script.clone()),
        CliCommands::CapturableExec(args) => capexec::CapturableExec::default().execute(cli, args),
        CliCommands::Ingest(args) => ingest::Ingest::default().execute(cli, args, script.clone()).await,
        CliCommands::Notebooks(args) => notebooks::Notebooks::default().execute(cli, args),
        CliCommands::SQLPage(args) => sql_page::SqlPage::default().execute(args).await,
        CliCommands::Udi(args) => args.execute().await,
        CliCommands::Upgrade(args) => args.upgrade().await,
        CliCommands::Orchestrate(args) => args.orchestrate(script.clone()).await,
        CliCommands::Doctor(args) => args.external_deps(),
        CliCommands::Shell(args) => args.parse(script.clone()).await,
        // #[cfg(feature = "deno")]
        // CliCommands::Run(dra) => dra.run().await,
    }
}
