use std::path::PathBuf;

use anyhow::Context;
use clap::{command, Parser, Subcommand, ValueEnum};
use common::DEVICE;
use doctor::DoctorArgs;
use osquery::OsqueryCtlArgs;
use resource_serde::{
    cmd::{AdminArgs, AskAiArgs, CapturableExecArgs, IngestArgs, NotebooksArgs, WebUiArgs},
    script::process_script,
    shell::{orchestration::orchestration_args::OrchestrationArgs, ShellArgs},
};
use serde::Serialize;
#[cfg(feature = "deno")]
use surveilr_deno_core::DenoRunArgs;
use surveilr_osquery_ms::OsqueryMsArgs;
#[cfg(feature = "surveilr_snmp")]
use surveilr_snmp::SnmpArgs;
use udi::UdiArgs;
use upgrade::UpgradeArgs;

pub mod admin;
pub mod askai;
pub mod capexec;
pub mod doctor;
pub mod ingest;
pub mod notebooks;
pub mod osquery;
pub mod service_management;
pub mod udi;
pub mod upgrade;
pub mod webui;

#[derive(Debug, Clone, Copy, ValueEnum, Default, Serialize)]
pub enum LogMode {
    Full,
    Json,
    #[default]
    Compact,
}

#[derive(Debug, Serialize, Parser, Clone)]
#[command(author, version, about, long_about = None)]
#[command(args_conflicts_with_subcommands = true)]
pub struct Cli {
    /// How to identify this device
    #[arg(long, num_args = 0..=1, default_value = DEVICE.name(), default_missing_value = "always", env="SURVEILR_DEVICE_NAME")]
    pub device_name: Option<String>,

    /// Pass custom SQL for surveilr initialization instead of default bootstrap.sql
    #[arg(long, env = "SURVEILR_LIFECYCLE_SQL")]
    pub lifecycle_sql: Option<String>,

    /// Turn debugging information on (repeat for higher levels)
    #[arg(long, action = clap::ArgAction::Count, env="SURVEILR_DEBUG")]
    pub debug: u8,

    /// Output logs in json format.
    #[clap(long, value_enum)]
    pub log_mode: Option<LogMode>,

    /// File for logs to be written to
    #[arg(long, value_parser)]
    pub log_file: Option<PathBuf>,

    // #[command(flatten)]
    // pub web_ui: Option<WebUiArgs>,
    #[command(subcommand)]
    pub command: Option<CliCommands>,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum CliCommands {
    Admin(AdminArgs),
    #[clap(name = "ask-ai")]
    AskAi(AskAiArgs),
    CapturableExec(CapturableExecArgs),
    Ingest(IngestArgs),
    Notebooks(NotebooksArgs),
    #[clap(name = "web-ui")]
    WebUi(WebUiArgs),
    Udi(UdiArgs),
    Upgrade(UpgradeArgs),
    Orchestrate(OrchestrationArgs),
    Doctor(DoctorArgs),
    Shell(ShellArgs),
    #[clap(name = "osquery-ms")]
    OsqueryMs(OsqueryMsArgs),
    Osqueryctl(OsqueryCtlArgs),
    #[cfg(feature = "surveilr_snmp")]
    Snmp(SnmpArgs),
    #[cfg(feature = "deno")]
    Deno(DenoRunArgs),
}

pub async fn execute(cli: &Cli) -> anyhow::Result<()> {
    let script = match &cli.lifecycle_sql {
        Some(lifecycle) => {
            let script = process_script(lifecycle).await.with_context(|| {
                format!(
                    "[cli initialization] failed to process lifecycle sql: {lifecycle}"
                )
            })?;
            Some(script)
        }
        None => None,
    };

    match &cli.command {
        #[cfg(feature = "deno")]
        Some(CliCommands::Deno(args)) => args.run().await,
        Some(CliCommands::Admin(args)) => admin::Admin::default().execute(args, script.clone()),
        Some(CliCommands::AskAi(args)) => askai::AskAi::default().execute(cli, args).await,
        Some(CliCommands::CapturableExec(args)) => {
            capexec::CapturableExec::default().execute(cli, args)
        }
        Some(CliCommands::Ingest(args)) => {
            ingest::Ingest::default()
                .execute(cli, args, script.clone())
                .await
        }
        Some(CliCommands::Notebooks(args)) => notebooks::Notebooks::default().execute(cli, args),
        Some(CliCommands::WebUi(args)) => webui::WebUi::default().execute(args).await,
        Some(CliCommands::Udi(args)) => args.execute().await,
        Some(CliCommands::Upgrade(args)) => args.upgrade().await,
        Some(CliCommands::Orchestrate(args)) => args.orchestrate(script.clone()).await,
        Some(CliCommands::Doctor(args)) => args.external_deps(),
        Some(CliCommands::Shell(args)) => args.parse(script.clone()).await,
        Some(CliCommands::OsqueryMs(args)) => args.handle().await,
        Some(CliCommands::Osqueryctl(args)) => args.execute().await,
        #[cfg(feature = "surveilr_snmp")]
        Some(CliCommands::Snmp(args)) => execute_snmp_command(args).await,
        None => {
            let default_args = WebUiArgs {
                state_db_fs_path: String::from("resource-surveillance.sqlite.db"),
                url_base_path: String::from("/"),
                port: 5000,
                host: String::from("localhost"),
                otel: None,
                metrics: None,
                open: true,
                oidc_issuer_url: None,
                oidc_client_id: None,
                oidc_client_secret: None,
            };
            webui::WebUi::default().execute(&default_args).await
        }
    }
}

#[cfg(feature = "surveilr_snmp")]
async fn execute_snmp_command(args: &SnmpArgs) -> anyhow::Result<()> {
    use surveilr_snmp::cmd::{SnmpCommands, DeviceCommands};
    use resource_serde::persist::DbConn;

    match &args.command {
        SnmpCommands::Discover { 
            network, 
            community, 
            version, 
            timeout, 
            retries, 
            state_db_fs_path, 
            save_behavior 
        } => {
            println!("🔍 Discovering SNMP devices on network: {}", network);
            
            // TODO: Implement actual discovery
            println!("  Network: {}", network);
            println!("  Community: {}", community);
            println!("  Version: {}", version);
            println!("  Timeout: {}s", timeout);
            println!("  Retries: {}", retries);
            
            if let Some(behavior) = save_behavior {
                println!("  Saving to behavior: {}", behavior);
            }
            
            println!("✅ Discovery completed (placeholder implementation)");
            Ok(())
        },
        
        SnmpCommands::Walk { 
            host, 
            oids, 
            state_db_fs_path, 
            behavior, 
            store_in_uniform_resource, 
            json_output 
        } => {
            if let Some(host) = host {
                println!("🚶 Walking SNMP device: {}", host);
            } else {
                println!("🚶 Walking all configured SNMP devices");
            }
            
            if !oids.is_empty() {
                println!("  OIDs: {:?}", oids);
            }
            
            if let Some(behavior) = behavior {
                println!("  Using behavior: {}", behavior);
            }
            
            if *store_in_uniform_resource {
                println!("  Storing results in uniform_resource table");
            }
            
            println!("✅ SNMP walk completed (placeholder implementation)");
            Ok(())
        },
        
        SnmpCommands::Device { device_command } => {
            match device_command {
                DeviceCommands::Add { 
                    host, 
                    port, 
                    community, 
                    version, 
                    device_type, 
                    description, 
                    state_db_fs_path 
                } => {
                    println!("➕ Adding SNMP device: {}:{}", host, port);
                    println!("  Community: {}", community);
                    println!("  Version: {}", version);
                    
                    if let Some(dtype) = device_type {
                        println!("  Type: {}", dtype);
                    }
                    
                    if let Some(desc) = description {
                        println!("  Description: {}", desc);
                    }
                    
                    println!("✅ Device added (placeholder implementation)");
                    Ok(())
                },
                
                DeviceCommands::List { state_db_fs_path, active_only, format } => {
                    println!("📋 Listing SNMP devices");
                    
                    if *active_only {
                        println!("  Filter: Active devices only");
                    }
                    
                    println!("  Format: {}", format);
                    println!("✅ Device list completed (placeholder implementation)");
                    Ok(())
                },
                
                DeviceCommands::Remove { host, port, state_db_fs_path } => {
                    println!("🗑️  Removing SNMP device: {}:{}", host, port);
                    println!("✅ Device removed (placeholder implementation)");
                    Ok(())
                }
            }
        }
    }
}
