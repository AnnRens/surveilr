use std::{env, fs::File, io::BufReader};

use clap::{Args, Subcommand};
use rand::{distributions::Alphanumeric, thread_rng, Rng};
use resource_serde::{
    behaviour::{Behaviour, OsqueryMsBehavior},
    persist::{upserted_device, DbConn},
};
use serde::Serialize;
use serde_json::Value;

use crate::{
    get_all_node_keys,
    implementation::{
        carve::list_carves,
        distributed::{
            create_distributed_query, create_distributed_query_for_platform, get_query_results,
            list_distributed_queries, set_node_accelerate,
        },
    },
    server, DEFAULT_STATEDB_FS_PATH,
};

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum OsqueryMsCommands {
    /// create and manage behaviors for osQuery node query configurations
    Behaviour {
        /// name of the behavior
        #[arg(long, short)]
        name: String,

        /// file path to the queries
        #[arg(long, short)]
        file_path: String,
    },

    /// create a distributed query for nodes
    DistributedQuery {
        /// name of the query
        #[arg(long, short)]
        name: String,

        /// SQL query to execute
        #[arg(long, short)]
        query: String,

        /// optional discovery query to determine if the query should run
        #[arg(long)]
        discovery: Option<String>,

        /// filter by platform (e.g., 'windows', 'darwin', 'linux')
        #[arg(long)]
        platform: Option<String>,

        /// specific node key to target (overrides platform)
        #[arg(long)]
        node_key: Option<String>,
    },

    /// list distributed queries
    ListQueries {
        /// filter by status (e.g., 'PENDING', 'SENT', 'COMPLETE')
        #[arg(long)]
        status: Option<String>,

        /// show results for a specific query ID
        #[arg(long)]
        query_id: Option<String>,
    },

    /// accelerate a node's check-in interval
    Accelerate {
        /// node key to accelerate
        #[arg(long)]
        node_key: String,

        /// seconds to set for accelerated check-ins (omit to clear acceleration)
        #[arg(long)]
        seconds: Option<i32>,
    },

    /// initiate a file carve request on a node
    RequestCarve {
        /// node key to request the carve from (optional - if omitted, carve from all nodes)
        #[arg(short, long)]
        node_key: Option<String>,

        /// paths to the files or directories to carve (can specify multiple times)
        #[arg(short, long, required = true)]
        request_carve_path: Vec<String>,
    },

    /// list file carves
    ListCarves {
        /// filter by status (e.g., 'STARTING', 'IN_PROGRESS', 'COMPLETED')
        #[arg(long)]
        status: Option<String>,
    },
}

#[derive(Debug, Args, Clone, Serialize)]
pub struct OsqueryMsArgs {
    /// Host to bind the server to
    #[arg(long, default_value = "localhost")]
    pub host: String,

    /// HTTPS port to bind the server to
    #[arg(short, long, default_value = "3000")]
    pub port: u16,

    /// http port to bind the server to
    #[arg(long, default_value = "8080")]
    pub http_port: u16,

    /// Path to the certificate file
    #[arg(short, long, default_value = "cert.pem")]
    pub cert: String,

    /// Path to the private key file
    #[arg(short, long, default_value = "key.pem")]
    pub key: String,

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
    /// Note: when enabled, the RSSD size balloons.
    #[arg(long, default_value = "false")]
    pub persist_raw_result_logs: bool,

    /// the secret key to be sent by nodes during enrollment. Defaults to a random generated secret.
    #[arg(short='e', long, env="SURVEILR_OSQUERY_MS_ENROLL_SECRET", default_value_t = OsqueryMsArgs::default_enroll_secret())]
    pub enroll_secret: String,

    /// Directory to store carved files
    #[arg(
        long,
        env = "SURVEILR_OSQUERY_CARVED_CONTENT_HOME",
        default_value_t = OsqueryMsArgs::default_carved_content_home()
    )]
    pub carved_content_home: String,

    #[arg(
        long,
        env = "SURVEILR_OSQUERY_CARVED_POST_PROCESS_CAP_EXEC_HOME",
        default_value_t = OsqueryMsArgs::default_carved_cap_exec_home()
    )]
    pub carved_post_process_cap_exec_home: String,

    /// Maximum size in bytes for carved files (default 100MB)
    #[arg(
        long,
        env = "SURVEILR_OSQUERY_CARVE_MAX_SIZE",
        default_value = "104857600"
    )]
    pub carve_max_size: u64,

    /// Maximum number of blocks per carved file (default 10000)
    #[arg(
        long,
        env = "SURVEILR_OSQUERY_CARVE_MAX_BLOCKS",
        default_value = "10000"
    )]
    pub carve_max_blocks: u32,

    /// Paths to files to be carved when starting the server (can specify multiple times)
    #[arg(long)]
    pub request_carve_path: Option<Vec<String>>,

    #[command(subcommand)]
    pub command: Option<OsqueryMsCommands>,
}

impl OsqueryMsArgs {
    fn default_carved_content_home() -> String {
        let tmp_dir = env::temp_dir().join("surveilr-osquery-ms-carved/node");
        tmp_dir.to_str().unwrap().to_string()
    }

    fn default_carved_cap_exec_home() -> String {
        let tmp_dir = env::temp_dir().join("surveilr-osquery-ms-carved/cap-exec");
        tmp_dir.to_str().unwrap().to_string()
    }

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
                OsqueryMsCommands::DistributedQuery {
                    name,
                    query,
                    discovery,
                    platform,
                    node_key,
                } => {
                    let mut conn = DbConn::new(self.state_db_fs_path.clone(), 0, None)?;
                    let tx = conn.conn.transaction()?;

                    let query_ids = if let Some(node) = node_key {
                        let query_id =
                            create_distributed_query(&tx, node, name, query, discovery.as_deref())?;
                        vec![query_id]
                    } else {
                        create_distributed_query_for_platform(
                            &tx,
                            name,
                            query,
                            discovery.as_deref(),
                            platform.as_deref(),
                        )?
                    };

                    tx.commit()?;

                    if query_ids.is_empty() {
                        println!("No matching nodes found for the distributed query");
                    } else {
                        println!("Created distributed query for {} node(s)", query_ids.len());
                        for id in &query_ids {
                            println!("Query ID: {}", id);
                        }
                    }

                    Ok(())
                }
                OsqueryMsCommands::ListQueries { status, query_id } => {
                    let conn = DbConn::new(self.state_db_fs_path.clone(), 0, None)?;

                    if let Some(qid) = query_id {
                        let results = get_query_results(&conn.conn, qid)?;

                        if results.is_empty() {
                            println!("No results found for query ID: {}", qid);
                        } else {
                            println!("Results for query ID: {}", qid);
                            for result in results {
                                println!("Node: {}", result.node_key);
                                println!("Status code: {}", result.status_code);
                                println!(
                                    "Results: {}",
                                    serde_json::to_string_pretty(&result.results)?
                                );
                                println!("---");
                            }
                        }
                    } else {
                        let queries = list_distributed_queries(&conn.conn, status.as_deref())?;

                        if queries.is_empty() {
                            println!("No distributed queries found");
                        } else {
                            println!("Distributed Queries:");
                            for query in queries {
                                println!("ID: {}", query.query_id);
                                println!("Name: {}", query.query_name);
                                println!("Node: {}", query.node_key);
                                println!("Status: {}", query.status);
                                println!("SQL: {}", query.query_sql);
                                println!("Created: {}", query.created_at);
                                println!("---");
                            }
                        }
                    }

                    Ok(())
                }
                OsqueryMsCommands::Accelerate { node_key, seconds } => {
                    let mut conn = DbConn::new(self.state_db_fs_path.clone(), 0, None)?;
                    let tx = conn.conn.transaction()?;

                    set_node_accelerate(&tx, node_key, *seconds)?;
                    tx.commit()?;

                    if let Some(secs) = seconds {
                        println!("Node {} will check in every {} seconds", node_key, secs);
                    } else {
                        println!("Node {} acceleration cleared", node_key);
                    }

                    Ok(())
                }
                OsqueryMsCommands::RequestCarve {
                    node_key,
                    request_carve_path,
                } => {
                    let mut conn = DbConn::new(self.state_db_fs_path.clone(), 0, None)?;
                    let tx = conn.conn.transaction()?;

                    if let Some(specific_node) = node_key {
                        for file_path in request_carve_path {
                            let query_sql = format!(
                                "SELECT * FROM carves WHERE path = '{}' AND carve = 1",
                                file_path
                            );
                            let query_id = create_distributed_query(
                                &tx,
                                specific_node,
                                &format!(
                                    "carve_{}",
                                    file_path.replace("/", "_").replace("\\", "_")
                                ),
                                &query_sql,
                                None,
                            )?;

                            println!(
                                "Carve request initiated for node {} path: {}",
                                specific_node, file_path
                            );
                            println!("Query ID: {}", query_id);
                        }
                    } else {
                        // carve from all nodes
                        let node_keys = get_all_node_keys(&tx)?;

                        if node_keys.is_empty() {
                            println!("No active nodes found.");
                            return Ok(());
                        }

                        println!("Initiating carve request on {} nodes", node_keys.len());

                        for node_key in node_keys {
                            for file_path in request_carve_path {
                                let query_sql = format!(
                                    "SELECT * FROM carves WHERE path = '{}' AND carve = 1",
                                    file_path
                                );
                                let query_id = create_distributed_query(
                                    &tx,
                                    &node_key,
                                    &format!(
                                        "carve_{}",
                                        file_path.replace("/", "_").replace("\\", "_")
                                    ),
                                    &query_sql,
                                    None,
                                )?;

                                println!(
                                    "Carve request initiated for node {} path: {}",
                                    node_key, file_path
                                );
                                println!("Query ID: {}", query_id);
                            }
                        }
                    }

                    tx.commit()?;
                    println!("The carve(s) will begin when the node(s) check in next");
                    println!("Monitor carve status with: surveilr osquery-ms list-carves");

                    Ok(())
                }
                OsqueryMsCommands::ListCarves { status } => {
                    let conn = DbConn::new(self.state_db_fs_path.clone(), 0, None)?;

                    let carves = list_carves(&conn.conn, status.as_deref())?;

                    if carves.is_empty() {
                        println!("No file carves found");
                    } else {
                        println!("File Carves:");
                        for carve in carves {
                            println!("ID: {}", carve["id"]);
                            println!("Node: {}", carve["node_key"]);
                            println!("Carve GUID: {}", carve["carve_guid"]);
                            println!("Status: {}", carve["status"]);
                            println!("Size: {} bytes", carve["carve_size"]);
                            println!(
                                "Blocks: {}/{}",
                                carve["received_blocks"], carve["block_count"]
                            );
                            if let Some(path) = carve["carve_path"].as_str() {
                                println!("Path: {}", path);
                            }
                            println!("Started: {}", carve["start_time"]);
                            if let Some(completion) = carve["completion_time"].as_str() {
                                println!("Completed: {}", completion);
                            }
                            println!("---");
                        }
                    }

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
