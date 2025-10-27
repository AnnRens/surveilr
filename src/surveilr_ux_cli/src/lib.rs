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
    use surveilr_snmp::implementation::{register_snmp_device, ensure_device_and_session};
    use surveilr_snmp::{SnmpDevice};
    use resource_serde::persist::DbConn;

    match &args.command {
        SnmpCommands::Discover { 
            network, 
            community: _, 
            version: _, 
            timeout: _, 
            retries: _, 
            state_db_fs_path: _, 
            save_behavior: _ 
        } => {
            println!("🔍 Discovering SNMP devices on network: {} (placeholder implementation)", network);
            Ok(())
        },
        
        SnmpCommands::Walk { 
            host, 
            oids: _, 
            state_db_fs_path: _, 
            behavior: _, 
            store_in_uniform_resource: _, 
            json_output: _ 
        } => {
            if let Some(host) = host {
                println!("🚶 Walking SNMP device: {} (placeholder implementation)", host);
            } else {
                println!("🚶 Walking all configured SNMP devices (placeholder implementation)");
            }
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
                    
                    // Create database connection
                    let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                    let tx = db_conn.conn.transaction()?;
                    
                    // Create device and session
                    let (device_id, _session_id) = ensure_device_and_session(&tx, host)?;
                    
                    // Create SNMP device structure
                    let snmp_device = SnmpDevice {
                        host: host.clone(),
                        port: *port,
                        community: community.clone(),
                        version: version.clone(),
                        timeout: 5,
                        retries: 3,
                        device_type: device_type.clone(),
                        description: description.clone(),
                    };
                    
                    // Register SNMP device
                    let device_key = register_snmp_device(&tx, &snmp_device, &device_id, None)?;
                    
                    // Commit transaction
                    tx.commit()?;
                    
                    println!("✅ Device added successfully!");
                    println!("  Device ID: {}", device_id);
                    println!("  Device Key: {}", device_key);
                    println!("  Host: {}:{}", host, port);
                    println!("  Community: {}", community);
                    println!("  Version: {}", version);
                    
                    if let Some(dtype) = device_type {
                        println!("  Type: {}", dtype);
                    }
                    
                    if let Some(desc) = description {
                        println!("  Description: {}", desc);
                    }
                    
                    Ok(())
                },
                
                DeviceCommands::List { state_db_fs_path, active_only, format } => {
                    println!("📋 Listing SNMP devices");
                    
                    // Create database connection
                    let db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                    let conn = &db_conn.conn;
                    
                    // Build SQL query
                    let sql = if *active_only {
                        "SELECT sd.snmp_host, sd.snmp_port, sd.snmp_community, sd.snmp_version, 
                                sd.device_type, sd.device_description, sd.status, sd.created_at,
                                d.name as device_name
                         FROM surveilr_snmp_device sd 
                         JOIN device d ON sd.device_id = d.device_id 
                         WHERE sd.status = 'active' 
                         ORDER BY sd.created_at DESC"
                    } else {
                        "SELECT sd.snmp_host, sd.snmp_port, sd.snmp_community, sd.snmp_version, 
                                sd.device_type, sd.device_description, sd.status, sd.created_at,
                                d.name as device_name
                         FROM surveilr_snmp_device sd 
                         JOIN device d ON sd.device_id = d.device_id 
                         ORDER BY sd.created_at DESC"
                    };
                    
                    let mut stmt = conn.prepare(sql)?;
                    let device_iter = stmt.query_map([], |row| {
                        Ok((
                            row.get::<_, String>("snmp_host")?,
                            row.get::<_, i64>("snmp_port")?,
                            row.get::<_, String>("snmp_community")?,
                            row.get::<_, String>("snmp_version")?,
                            row.get::<_, Option<String>>("device_type")?,
                            row.get::<_, Option<String>>("device_description")?,
                            row.get::<_, String>("status")?,
                            row.get::<_, String>("created_at")?,
                            row.get::<_, String>("device_name")?,
                        ))
                    })?;
                    
                    let mut devices = Vec::new();
                    for device_result in device_iter {
                        devices.push(device_result?);
                    }
                    
                    if devices.is_empty() {
                        println!("No SNMP devices found.");
                        return Ok(());
                    }
                    
                    let device_count = devices.len();
                    
                    // Display results
                    if format == "json" {
                        let json_devices: Vec<_> = devices.iter().map(|(host, port, community, version, device_type, description, status, created_at, device_name)| {
                            serde_json::json!({
                                "host": host,
                                "port": port,
                                "community": community,
                                "version": version,
                                "device_type": device_type,
                                "description": description,
                                "status": status,
                                "created_at": created_at,
                                "device_name": device_name
                            })
                        }).collect();
                        println!("{}", serde_json::to_string_pretty(&json_devices)?);
                    } else {
                        // Table format
                        println!("╭─────────────────┬──────┬───────────┬─────────┬──────────────┬────────────────┬─────────╮");
                        println!("│ Host            │ Port │ Community │ Version │ Type         │ Description    │ Status  │");
                        println!("├─────────────────┼──────┼───────────┼─────────┼──────────────┼────────────────┼─────────┤");
                        
                        for (host, port, community, version, device_type, description, status, _created_at, _device_name) in &devices {
                            println!("│ {:<15} │ {:<4} │ {:<9} │ {:<7} │ {:<12} │ {:<14} │ {:<7} │", 
                                host,
                                port,
                                community,
                                version,
                                device_type.as_ref().unwrap_or(&String::new()).chars().take(12).collect::<String>(),
                                description.as_ref().unwrap_or(&String::new()).chars().take(14).collect::<String>(),
                                status
                            );
                        }
                        
                        println!("╰─────────────────┴──────┴───────────┴─────────┴──────────────┴────────────────┴─────────╯");
                    }
                    
                    if *active_only {
                        println!("  Filter: Active devices only");
                    }
                    
                    println!("✅ Found {} devices", device_count);
                    Ok(())
                },
                
                DeviceCommands::Remove { host, port, state_db_fs_path } => {
                    println!("🗑️  Removing SNMP device: {}:{}", host, port);
                    
                    // Create database connection
                    let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                    let tx = db_conn.conn.transaction()?;
                    
                    // Check if device exists and get device key
                    let device_key_result = {
                        let check_sql = "SELECT device_key FROM surveilr_snmp_device WHERE snmp_host = ? AND snmp_port = ?";
                        let mut check_stmt = tx.prepare(check_sql)?;
                        check_stmt.query_row([host, &port.to_string()], |row| {
                            Ok(row.get::<_, String>("device_key")?)
                        })
                    };
                    
                    match device_key_result {
                        Ok(device_key) => {
                            // Update device status to 'removed' instead of deleting
                            let update_sql = "UPDATE surveilr_snmp_device SET status = 'removed', updated_at = CURRENT_TIMESTAMP WHERE device_key = ?";
                            let affected_rows = tx.execute(update_sql, [&device_key])?;
                            
                            if affected_rows > 0 {
                                // Commit transaction
                                tx.commit()?;
                                
                                println!("✅ Device removed successfully!");
                                println!("  Host: {}:{}", host, port);
                                println!("  Device Key: {}", device_key);
                                println!("  Status: Marked as removed (historical data preserved)");
                            } else {
                                println!("❌ Failed to remove device");
                            }
                            
                            Ok(())
                        },
                        Err(_) => {
                            println!("❌ Device not found: {}:{}", host, port);
                            println!("   Use 'surveilr snmp device list' to see available devices");
                            Ok(())
                        }
                    }
                }
            }
        }
        
        SnmpCommands::Correlate { state_db_fs_path, format, store, min_confidence } => {
            println!("🔗 Correlating SNMP devices with osQuery endpoints");
            
            // Create database connection
            let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
            
            // Run correlation analysis
            let correlations = surveilr_snmp::implementation::correlation::correlate_devices(&mut db_conn)?;
            
            // Filter by confidence score
            let filtered_correlations: Vec<_> = correlations.iter()
                .filter(|c| c.confidence_score >= *min_confidence)
                .collect();
            
            if filtered_correlations.is_empty() {
                println!("No device correlations found with confidence >= {:.2}", min_confidence);
                return Ok(());
            }
            
            // Display results
            if format == "json" {
                let json_correlations: Vec<_> = filtered_correlations.iter().map(|c| {
                    serde_json::json!({
                        "snmp_device_key": c.snmp_device_key,
                        "osquery_node_key": c.osquery_node_key,
                        "correlation_type": c.correlation_type.to_string(),
                        "confidence_score": c.confidence_score,
                        "evidence": c.evidence
                    })
                }).collect();
                println!("{}", serde_json::to_string_pretty(&json_correlations)?);
            } else {
                // Simple format
                for correlation in &filtered_correlations {
                    println!("• {} ↔ {} ({}): {:.2}", 
                        correlation.snmp_device_key,
                        correlation.osquery_node_key,
                        correlation.correlation_type,
                        correlation.confidence_score
                    );
                }
            }
            
            println!("✅ Found {} device correlations", filtered_correlations.len());
            
            // Store correlations if requested
            if *store {
                let tx = db_conn.conn.transaction()?;
                let edge_ids = surveilr_snmp::implementation::correlation::store_device_correlations(&tx, &correlations)?;
                tx.commit()?;
                
                println!("💾 Stored {} device graph edges", edge_ids.len());
                println!("   Device graph updated with correlation relationships");
            }
            
            Ok(())
        }
    }
}
