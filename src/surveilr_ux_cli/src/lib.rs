use std::path::PathBuf;

use anyhow::Context;
use clap::{Parser, Subcommand, ValueEnum};
use common::DEVICE;
use doctor::DoctorArgs;
use osquery::OsqueryCtlArgs;
use resource_serde::{
    cmd::{AdminArgs, AskAiArgs, CapturableExecArgs, IngestArgs, McpArgs, NotebooksArgs, ProfileArgs, WebUiArgs},
    script::process_script,
    shell::{orchestration::orchestration_args::OrchestrationArgs, ShellArgs},
};
use serde::Serialize;
use serde_json::json;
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
pub mod exit_codes;
pub mod ingest;
pub mod mcp;
pub mod notebooks;
pub mod osquery;
pub mod profile;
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

const LONG_ABOUT: &str = "\
surveilr - Resource Surveillance & Integration Engine

EXIT CODES:
  0   Success
  1   General error
  2   Invalid arguments or command usage
  3   Resource not found (file, database, etc.)
  4   Permission denied
  5   Database operation failed
  6   Network operation failed
  64  Configuration error
  65  Data format error
  66  I/O error
  78  Invalid state or precondition not met

For more information, visit: https://github.com/surveilr/surveilr";

#[derive(Debug, Serialize, Parser, Clone)]
#[command(author, version, about, long_about = LONG_ABOUT)]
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

    /// Suppress all output except errors (useful for agents checking success/failure via exit code)
    #[arg(long, global = true, env = "SURVEILR_QUIET")]
    pub quiet: bool,

    // #[command(flatten)]
    // pub web_ui: Option<WebUiArgs>,
    #[command(subcommand)]
    pub command: Option<CliCommands>,
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum CliCommands {
    Admin(AdminArgs),
    /// Output machine-readable CLI schema for agent introspection
    #[clap(name = "agent-context")]
    AgentContext,
    #[clap(name = "ask-ai")]
    AskAi(AskAiArgs),
    CapturableExec(CapturableExecArgs),
    Ingest(IngestArgs),
    Mcp(McpArgs),
    Notebooks(NotebooksArgs),
    Profile(ProfileArgs),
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

fn output_agent_context() -> anyhow::Result<()> {
    let context = json!({
        "schema_version": "1",
        "cli_version": env!("CARGO_PKG_VERSION"),
        "commands": {
            "admin": {
                "description": "Administrative database utilities",
                "subcommands": ["init", "merge", "cli-help-md", "test", "credentials"]
            },
            "agent-context": {
                "description": "Output machine-readable CLI schema for agent introspection"
            },
            "ask-ai": {
                "description": "Ask AI utilities for natural language database queries",
                "subcommands": ["sql"]
            },
            "capturable-exec": {
                "description": "Test and manage executable scripts",
                "subcommands": ["list", "test"]
            },
            "ingest": {
                "description": "Ingest content from device file system and other sources",
                "subcommands": ["files", "tasks", "imap"]
            },
            "mcp": {
                "description": "MCP (Model Context Protocol) server utilities",
                "subcommands": ["server", "list", "skill"]
            },
            "notebooks": {
                "description": "Notebooks maintenance utilities",
                "subcommands": ["cat", "list"]
            },
            "profile": {
                "description": "Save and reuse CLI configurations",
                "subcommands": ["save", "list", "show", "delete"]
            },
            "orchestrate": {
                "description": "Execute SQL-based validation and transformations",
                "subcommands": ["sessions", "notebooks", "transform-csv", "transform-html", "transform-xml", "transform-markdown", "transform-singer", "adapt-singer", "adapt-owl", "generate-ontology"]
            },
            "web-ui": {
                "description": "Start SQLPage web server"
            },
            "udi": {
                "description": "Proxy external data sources as SQL databases",
                "subcommands": ["pgp", "admin"]
            },
            "upgrade": {
                "description": "Upgrade surveilr to the latest version"
            },
            "doctor": {
                "description": "Check external dependencies and system configuration"
            },
            "shell": {
                "description": "Interactive SQL shell and command execution",
                "subcommands": ["diagnose"]
            },
            "osquery-ms": {
                "description": "Microsoft osquery management server integration",
                "subcommands": ["behaviour", "distributed-query", "list-queries", "accelerate", "request-carve", "list-carves"]
            },
            "osqueryctl": {
                "description": "Control osquery daemon and configuration"
            },
            "snmp": {
                "description": "SNMP network device monitoring and discovery",
                "subcommands": ["discover", "walk", "device", "correlate"]
            }
        },
        "output_formats": ["json", "csv", "table", "markdown"],
        "exit_codes": {
            "0": {
                "name": "Success",
                "description": "Command completed successfully"
            },
            "1": {
                "name": "GeneralError",
                "description": "Unclassified error condition"
            },
            "2": {
                "name": "UsageError",
                "description": "Invalid arguments or command usage"
            },
            "3": {
                "name": "NotFound",
                "description": "Resource not found (file, database, path)"
            },
            "4": {
                "name": "PermissionDenied",
                "description": "Cannot read file or directory"
            },
            "5": {
                "name": "DatabaseError",
                "description": "SQL error, connection failed, schema mismatch"
            },
            "6": {
                "name": "NetworkError",
                "description": "HTTP request failed, connection timeout"
            },
            "64": {
                "name": "ConfigError",
                "description": "Invalid config file, missing configuration"
            },
            "65": {
                "name": "DataFormatError",
                "description": "Invalid JSON, malformed CSV, unparseable data"
            },
            "66": {
                "name": "IoError",
                "description": "Read failure, write failure, disk full"
            },
            "78": {
                "name": "InvalidState",
                "description": "Database not initialized, service not running"
            }
        },
        "global_flags": {
            "--device-name": {
                "description": "Assign a distinct boundary to the device",
                "type": "string"
            },
            "--lifecycle-sql": {
                "description": "Execute lifecycle SQL before command",
                "type": "string"
            },
            "--debug": {
                "description": "Debug level (0-3, higher is more verbose)",
                "type": "int",
                "default": 0
            },
            "--quiet": {
                "description": "Suppress all output except errors",
                "type": "bool",
                "default": false
            },
            "--log-mode": {
                "description": "Logging output format",
                "type": "enum",
                "values": ["full", "json", "compact"]
            }
        },
        "conventions": {
            "vocabulary": {
                "verbs": ["get", "list", "create", "update", "delete"],
                "output_flag": "--output",
                "force_flag": "--force",
                "dry_run_flag": "--dry-run"
            },
            "stdin_stdout": {
                "data_to_stdout": true,
                "errors_to_stderr": true,
                "non_interactive_by_default": true
            }
        }
    });

    println!("{}", serde_json::to_string_pretty(&context)?);
    Ok(())
}

fn apply_profile_to_orchestration_args(
    args: &OrchestrationArgs,
    profile_name: &str,
) -> anyhow::Result<OrchestrationArgs> {
    use crate::profile::Profile;

    // Load profile
    let profile = Profile::load_profile(profile_name)?;

    // Clone args and apply profile values where CLI didn't override
    let mut merged_args = args.clone();

    // Apply database path if it wasn't explicitly set (check if it's still the default)
    if let Some(db_path) = profile.state_db_fs_path {
        // If args is using the default, replace with profile value
        if args.state_db_fs_path == "resource-surveillance.sqlite.db" {
            merged_args.state_db_fs_path = db_path;
        }
    }

    // Note: quiet and output are global CLI flags, not in OrchestrationArgs

    Ok(merged_args)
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
        Some(CliCommands::AgentContext) => output_agent_context(),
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
        Some(CliCommands::Mcp(args)) => mcp::Mcp::default().execute(cli, args).await,
        Some(CliCommands::Notebooks(args)) => notebooks::Notebooks::default().execute(cli, args),
        Some(CliCommands::Profile(args)) => profile::Profile::default().execute(cli, args),
        Some(CliCommands::WebUi(args)) => webui::WebUi::default().execute(args, script.clone()).await,
        Some(CliCommands::Udi(args)) => args.execute().await,
        Some(CliCommands::Upgrade(args)) => args.upgrade().await,
        Some(CliCommands::Orchestrate(args)) => {
            // Apply profile if specified
            let args = if let Some(profile_name) = &args.profile {
                apply_profile_to_orchestration_args(args, profile_name)?
            } else {
                args.clone()
            };
            args.orchestrate(script.clone()).await
        },
        Some(CliCommands::Doctor(args)) => args.external_deps(),
        Some(CliCommands::Shell(args)) => args.parse(script.clone()).await,
        Some(CliCommands::OsqueryMs(args)) => args.handle().await,
        Some(CliCommands::Osqueryctl(args)) => args.execute().await,
        #[cfg(feature = "surveilr_snmp")]
        Some(CliCommands::Snmp(args)) => execute_snmp_command(args).await,
        None => {
            let default_args = WebUiArgs {
                profile: None,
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
                allow_sql_eval: None,
                sql_eval_token: None,
            };
            webui::WebUi::default().execute(&default_args, script.clone()).await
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
            community, 
            version, 
            timeout, 
            retries, 
            state_db_fs_path, 
            save_behavior 
        } => {
            println!("Discovering SNMP devices on network: {}", network);
            
            // Perform real SNMP discovery
            let discovered_devices = surveilr_snmp::implementation::discovery::discover_snmp_devices(
                network, community, version, *timeout, *retries
            ).await?;
            
            if discovered_devices.is_empty() {
                println!("No SNMP devices found on network {}", network);
                return Ok(());
            }
            
            println!("Found {} SNMP devices", discovered_devices.len());
            
            // Store discovered devices if requested
            if save_behavior.is_some() || !discovered_devices.is_empty() {
                let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                let tx = db_conn.init(Some(&[]), None)?;
                
                let mut stored_count = 0;
                for device in &discovered_devices {
                    match surveilr_snmp::implementation::ensure_device_and_session(&tx, &device.host) {
                        Ok((device_id, _session_id)) => {
                            match surveilr_snmp::implementation::register_snmp_device(&tx, device, &device_id, None) {
                                Ok(device_key) => {
                                    println!("  Stored: {} -> {}", device.host, device_key);
                                    stored_count += 1;
                                },
                                Err(e) => println!("  Failed to store {}: {}", device.host, e),
                            }
                        },
                        Err(e) => println!("  Failed to create device entry for {}: {}", device.host, e),
                    }
                }
                
                tx.commit()?;
                println!("Stored {} of {} discovered devices", stored_count, discovered_devices.len());
            }
            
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
                println!("Walking SNMP device: {}", host);
                
                // Get device from database
                let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                let _init_tx = db_conn.init(Some(&[]), None)?;
                _init_tx.commit()?;
                let device_sql = "SELECT snmp_host, snmp_port, snmp_community, snmp_version, snmp_timeout, snmp_retries, device_type, device_description, device_key 
                                  FROM surveilr_snmp_device WHERE snmp_host = ? AND status = 'active'";
                let device = db_conn.conn.query_row(device_sql, [host], |row| {
                    Ok(SnmpDevice {
                        host: row.get("snmp_host")?,
                        port: row.get("snmp_port")?,
                        community: row.get("snmp_community")?,
                        version: row.get("snmp_version")?,
                        timeout: row.get("snmp_timeout")?,
                        retries: row.get("snmp_retries")?,
                        device_type: row.get("device_type")?,
                        description: row.get("device_description")?,
                    })
                }).map_err(|e| anyhow::anyhow!("Device {} not found in database: {}", host, e))?;
                
                let device_key: String = db_conn.conn.query_row(
                    "SELECT device_key FROM surveilr_snmp_device WHERE snmp_host = ? AND status = 'active'",
                    [host], |row| row.get("device_key")
                )?;
                
                // Determine OIDs to walk
                let walk_oids = if oids.is_empty() {
                    if let Some(_behavior_name) = behavior {
                        // TODO: Get OIDs from behavior configuration
                        surveilr_snmp::implementation::snmp_walk::get_default_oids()
                    } else {
                        surveilr_snmp::implementation::snmp_walk::get_default_oids()
                    }
                } else {
                    oids.clone()
                };
                
                // Perform SNMP walk
                let walk_result = surveilr_snmp::implementation::snmp_walk::perform_snmp_walk(
                    &device, &walk_oids, &device_key
                ).await?;
                
                println!("Walk completed: {} OIDs collected", walk_result.results.len());
                
                // Store results in database
                {
                    let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                    let tx = db_conn.init(Some(&[]), None)?;
                    
                    // Store individual OID results
                    let collection_ids = surveilr_snmp::implementation::store_snmp_collection(&tx, &device_key, &walk_result.results)?;
                    
                    // Store as uniform resource if requested
                    if *store_in_uniform_resource {
                        let (device_id, session_id) = surveilr_snmp::implementation::ensure_device_and_session(&tx, host)?;
                        let _ur_id = surveilr_snmp::implementation::store_snmp_as_uniform_resource(&tx, &walk_result, &device_id, &session_id)?;
                    }
                    
                    tx.commit()?;
                    println!("Stored {} OID results in database", collection_ids.len());
                }
                
                // Output results
                if *json_output {
                    println!("{}", serde_json::to_string_pretty(&walk_result)?);
                }
                
            } else {
                println!("Walking all configured SNMP devices");
                // TODO: Implement walk for all devices
                println!("Walking all devices not yet implemented. Use --host to specify a device.");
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
                    println!("Adding SNMP device: {}:{}", host, port);
                    
                    // Create database connection and initialize schema
                    let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                    let tx = db_conn.init(Some(&[]), None)?;
                    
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
                    
                    println!("Device added successfully");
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
                    println!("Listing SNMP devices");
                    
                    // Create database connection and initialize schema
                    let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                    let _init_tx = db_conn.init(Some(&[]), None)?;
                    _init_tx.commit()?;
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
                    
                    println!("Found {} devices", device_count);
                    Ok(())
                },
                
                DeviceCommands::Remove { host, port, state_db_fs_path } => {
                    println!("Removing SNMP device: {}:{}", host, port);
                    
                    // Create database connection and initialize schema
                    let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
                    let tx = db_conn.init(Some(&[]), None)?;
                    
                    // Check if device exists and get device key
                    let device_key_result = {
                        let check_sql = "SELECT device_key FROM surveilr_snmp_device WHERE snmp_host = ? AND snmp_port = ?";
                        let mut check_stmt = tx.prepare(check_sql)?;
                        check_stmt.query_row([host, &port.to_string()], |row| {
                            row.get::<_, String>("device_key")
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
                                
                                println!("Device removed successfully");
                                println!("  Host: {}:{}", host, port);
                                println!("  Device Key: {}", device_key);
                                println!("  Status: Marked as removed (historical data preserved)");
                            } else {
                                println!("Failed to remove device");
                            }
                            
                            Ok(())
                        },
                        Err(_) => {
                            println!("Device not found: {}:{}", host, port);
                            println!("   Use 'surveilr snmp device list' to see available devices");
                            Ok(())
                        }
                    }
                }
            }
        }
        
        SnmpCommands::Correlate { state_db_fs_path, format, store, min_confidence } => {
            println!("Correlating SNMP devices with osQuery endpoints");
            
            // Create database connection and initialize schema
            let mut db_conn = DbConn::new(state_db_fs_path, 0, None)?;
            let _init_tx = db_conn.init(Some(&[]), None)?;
            _init_tx.commit()?;
            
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
            
            println!("Found {} device correlations", filtered_correlations.len());
            
            // Store correlations if requested
            if *store {
                let tx = db_conn.conn.transaction()?;
                let edge_ids = surveilr_snmp::implementation::correlation::store_device_correlations(&tx, &correlations)?;
                tx.commit()?;
                
                println!("Stored {} device graph edges", edge_ids.len());
                println!("   Device graph updated with correlation relationships");
            }
            
            Ok(())
        }
    }
}
