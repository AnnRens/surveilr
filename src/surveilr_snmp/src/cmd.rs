use clap::{Args, Subcommand};
use serde::Serialize;

/// SNMP device discovery and monitoring utilities
#[derive(Debug, Serialize, Args, Clone)]
pub struct SnmpArgs {
    #[command(subcommand)]
    pub command: SnmpCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum SnmpCommands {
    /// Discover SNMP devices on the network
    Discover {
        /// Network range to scan (e.g., 192.168.1.0/24)
        #[arg(short, long)]
        network: String,

        /// SNMP community string
        #[arg(short, long, default_value = "public")]
        community: String,

        /// SNMP version (1, 2c, 3)
        #[arg(short, long, default_value = "2c")]
        version: String,

        /// Connection timeout in seconds
        #[arg(short, long, default_value = "5")]
        timeout: u32,

        /// Number of retries
        #[arg(short, long, default_value = "3")]
        retries: u32,

        /// Target SQLite database
        #[arg(short='d', long, default_value = "resource-surveillance.sqlite.db", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,

        /// Save discovered devices to behavior
        #[arg(long)]
        save_behavior: Option<String>,
    },

    /// Walk SNMP devices for OID data
    Walk {
        /// Specific device host to walk (if not provided, walks all configured devices)
        #[arg(long)]
        host: Option<String>,

        /// Specific OIDs to walk (if not provided, uses behavior configuration)
        #[arg(long)]
        oids: Vec<String>,

        /// Target SQLite database
        #[arg(short='d', long, default_value = "resource-surveillance.sqlite.db", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,

        /// Behavior name to use for device and OID configuration
        #[arg(short, long)]
        behavior: Option<String>,

        /// Store results in uniform_resource table
        #[arg(long)]
        store_in_uniform_resource: bool,

        /// Show collected data as JSON
        #[arg(long)]
        json_output: bool,
    },

    /// Manage SNMP device configurations
    Device {
        #[command(subcommand)]
        device_command: DeviceCommands,
    },

    /// Correlate SNMP devices with osQuery endpoints for device graph
    Correlate {
        /// Target SQLite database
        #[arg(short='d', long, default_value = "resource-surveillance.sqlite.db", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,

        /// Output format
        #[arg(long, default_value = "table")]
        format: String,

        /// Store correlations in device graph
        #[arg(long)]
        store: bool,

        /// Minimum correlation confidence score (0.0-1.0)
        #[arg(long, default_value = "0.7")]
        min_confidence: f64,
    },
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum DeviceCommands {
    /// Add a new SNMP device
    Add {
        /// Device hostname or IP address
        #[arg(long)]
        host: String,

        /// SNMP port
        #[arg(short, long, default_value = "161")]
        port: u16,

        /// SNMP community string
        #[arg(short, long, default_value = "public")]
        community: String,

        /// SNMP version
        #[arg(short, long, default_value = "2c")]
        version: String,

        /// Device type description
        #[arg(long)]
        device_type: Option<String>,

        /// Device description
        #[arg(long)]
        description: Option<String>,

        /// Target SQLite database
        #[arg(short='d', long, default_value = "resource-surveillance.sqlite.db", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,
    },

    /// List configured SNMP devices
    List {
        /// Target SQLite database
        #[arg(short='d', long, default_value = "resource-surveillance.sqlite.db", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,

        /// Show only active devices
        #[arg(long)]
        active_only: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: String,
    },

    /// Remove an SNMP device
    Remove {
        /// Device hostname or IP address
        #[arg(long)]
        host: String,

        /// SNMP port
        #[arg(short, long, default_value = "161")]
        port: u16,

        /// Target SQLite database
        #[arg(short='d', long, default_value = "resource-surveillance.sqlite.db", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,
    },
}