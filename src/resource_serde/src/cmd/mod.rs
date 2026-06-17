use self::imap::IngestImapArgs;
use anyhow::anyhow;
use clap::{Args, Subcommand, ValueEnum};
use rusqlite::Transaction;
use serde::Serialize;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";
const DEFAULT_MERGED_STATEDB_FS_PATH: &str = "resource-surveillance-aggregated.sqlite.db";

pub mod deidentify;
pub mod imap;
// pub mod orchestration;
pub mod transform;

#[derive(Debug, Clone)]
pub struct CarverTaskState {
    pub node_id: String,
    pub host_name: String,
    pub carved_file_path: String,
}

pub struct CarverTaskParams<'a> {
    pub tx: &'a Transaction<'a>,
    pub input_string: &'a str,
    pub db_path: &'a str,
    pub state: CarverTaskState
}

/// Admin / maintenance utilities
#[derive(Debug, Serialize, Args, Clone)]
pub struct AdminArgs {
    #[command(subcommand)]
    pub command: AdminCommands,
}

/// merge multiple surveillance state databases into a single one
///
/// EXAMPLES:
///
///     # Merge all .db files into aggregated database
///
///     surveilr admin merge -d resource-surveillance-aggregated.sqlite.db
///
///     # Merge specific pattern with custom output
///
///     surveilr admin merge -c "evidence-*.db" -d merged.db
///
///     # Preview merge without executing (dry run)
///
///     surveilr admin merge -c "*.db" -d merged.db --dry-run
///
///     # Merge with table filtering
///
///     surveilr admin merge -c "*.db" -d merged.db -p "uniform_resource%"
#[derive(Debug, Serialize, Args, Clone)]
pub struct AdminMergeArgs {
    /// Load configuration from a saved profile
    #[arg(long)]
    pub profile: Option<String>,

    /// one or more DB name globs to match and merge
    #[arg(short, long, default_value = "*.db")]
    pub candidates: Vec<String>,

    /// one or more DB name globs to ignore if they match
    #[arg(short = 'i', long)]
    pub ignore_candidates: Vec<String>,

    /// target SQLite database with merged content
    #[arg(short='d', long, default_value = DEFAULT_MERGED_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_MERGED_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short = 'I', long)]
    pub state_db_init_sql: Vec<String>,

    /// remove the existing database first
    #[arg(short, long)]
    pub remove_existing_first: bool,

    /// preview merge without executing (shows SQL that would be executed)
    #[arg(long)]
    pub dry_run: bool,

    /// only generate SQL and emit to STDOUT (no actual merge) - deprecated: use --dry-run
    #[arg(long, hide = true)]
    pub sql_only: bool,

    /// Output format for merge operation
    #[arg(long, value_enum)]
    pub output: Option<OutputFormat>,

    /// Add `DETACH` statements to the SQL statements for the merge
    #[arg(long, default_value = "false")]
    pub detach_on_exit: bool,

    /// List of table name in SQL like pattern to match
    #[arg(short = 'p', long, default_value = "uniform_resource_%")]
    pub table_name_patterns: Vec<String>,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum AdminCommands {
    /// initialize an empty database with bootstrap.sql
    ///
    /// EXAMPLES:
    ///
    ///     # Initialize default database
    ///
    ///     surveilr admin init -d resource-surveillance.sqlite.db
    ///
    ///     # Initialize with custom database and device
    ///
    ///     surveilr admin init -d evidence.db --with-device
    ///
    ///     # Initialize with custom SQL scripts
    ///
    ///     surveilr admin init -d evidence.db -I "setup/*.sql"
    ///
    ///     # Reinitialize (remove existing first)
    ///
    ///     surveilr admin init -d evidence.db -r --with-device
    Init {
        /// Load configuration from a saved profile
        #[arg(long)]
        profile: Option<String>,

        /// target SQLite database
        #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,

        /// one or more globs to match as SQL files and batch execute them in alpha order
        #[arg(short = 'I', long)]
        state_db_init_sql: Vec<String>,

        /// remove the existing database first
        #[arg(short, long)]
        remove_existing_first: bool,

        /// add the current device in the empty database's device table
        #[arg(long)]
        with_device: bool,
    },

    /// merge multiple surveillance state databases into a single one
    Merge(AdminMergeArgs),

    /// generate CLI help markdown
    CliHelpMd,

    /// testing and diagnostic utilities
    Test(AdminTestArgs),

    /// emit credentials
    Credentials(CredentialArgs),
}

/// Credentials for several services used in surveilr
#[derive(Debug, Serialize, Args, Clone)]
pub struct CredentialArgs {
    #[command(subcommand)]
    pub command: CredentialsCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum CredentialsCommands {
    #[clap(name = "microsoft-365")]
    /// microsoft 365 credentials
    Microsoft365 {
        /// Client ID of the application from MSFT Azure App Directory
        #[arg(short = 'i', long)]
        client_id: String,
        /// Client Secret of the application from MSFT Azure App Directory
        #[arg(short = 's', long)]
        client_secret: String,
        /// Redirect URL. Base redirect URL path. It gets concatenated with the server address to form the full redirect url,
        /// when using the `auth_code` mode for token generation.
        #[arg(short = 'r', long)]
        redirect_uri: Option<String>,
        /// Emit values to stdout
        #[arg(long)]
        env: bool,
        /// Emit values to stdout with the "export" syntax right in front to enable direct sourcing
        #[arg(long)]
        export: bool,
    },
}

/// Capturable Executables (CE) assurance tools
#[derive(Debug, Serialize, Args, Clone)]
pub struct AdminTestArgs {
    #[command(subcommand)]
    pub command: AdminTestCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum AdminTestCommands {
    /// test capturable executables files
    Classifiers {
        /// Load configuration from a saved profile
        #[arg(long)]
        profile: Option<String>,

        /// target SQLite database
        #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,

        /// one or more globs to match as SQL files and batch execute them in alpha order
        #[arg(short = 'I', long)]
        state_db_init_sql: Vec<String>,

        /// only show the builtins, not from the database
        #[arg(long)]
        builtins: bool,
    },
}

/// Test and manage executable scripts that generate surveillance data
#[derive(Debug, Serialize, Args, Clone)]
pub struct CapturableExecArgs {
    #[command(subcommand)]
    pub command: CapturableExecCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum CapturableExecCommands {
    /// list potential capturable executables
    #[command(name = "list", alias = "ls")]
    List {
        /// Load configuration from a saved profile
        #[arg(long)]
        profile: Option<String>,

        /// one or more root paths to ingest
        #[arg(short, long, default_value = ".", default_missing_value = "always")]
        root_fs_path: Vec<String>,

        /// emit the results as markdown, not a simple table (deprecated: use --output markdown)
        #[arg(long)]
        markdown: bool,

        /// Output format for results (json, csv, table, markdown)
        #[arg(long, value_enum, default_value = "table")]
        output: OutputFormat,

        /// Limit the number of results returned (default: unlimited)
        #[arg(long)]
        limit: Option<usize>,
    },

    /// test capturable executables files
    Test(CapturableExecTestArgs),
}

/// Capturable Executables (CE) assurance tools
#[derive(Debug, Serialize, Args, Clone)]
pub struct CapturableExecTestArgs {
    #[command(subcommand)]
    pub command: CapturableExecTestCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum CapturableExecTestCommands {
    /// test capturable executables files
    File {
        #[arg(short, long)]
        fs_path: String,
    },

    /// Execute a task string as if it was run by `ingest tasks` and show the output
    Task {
        /// send commands in via STDIN the same as with `ingest tasks` and just emit the output
        #[arg(short, long)]
        stdin: bool,

        /// one or more commands that would work as a Deno Task line
        #[arg(short, long)]
        task: Vec<String>,

        /// use this as the current working directory (CWD)
        #[arg(long)]
        cwd: Option<String>,
    },
}

/// Ingest content from device file system and other sources
#[derive(Debug, Serialize, Args, Clone)]
pub struct IngestArgs {
    #[command(subcommand)]
    pub command: IngestCommands,
}

/// Ingest content from device file system and other sources
///
/// EXAMPLES:
///
///     # Ingest current directory
///
///     surveilr ingest files -r .
///
///     # Ingest specific paths with JSON stats
///
///     surveilr ingest files -r /data/logs -r /data/reports --stats-json
///
///     # Preview ingestion without changes (dry-run)
///
///     surveilr ingest files -r /data --dry-run --stats
///
///     # Watch directory for changes and auto-ingest
///
///     surveilr ingest files -r /data --watch
///
///     # Ingest with custom database location
///
///     surveilr ingest files -r /data -d custom.db --stats-json
#[derive(Debug, Serialize, Args, Clone)]
pub struct IngestFilesArgs {
    /// Load configuration from a saved profile
    #[arg(long)]
    pub profile: Option<String>,

    /// don't run the ingestion, just report statistics
    #[arg(long)]
    pub dry_run: bool,

    /// the behavior name in `behavior` table
    #[arg(short, long, env = "SURVEILR_INGEST_BEHAVIOR_NAME")]
    pub behavior: Option<String>,

    /// one or more root paths to ingest (use quotes for paths with spaces)
    #[arg(short, long, default_value = ".", default_missing_value = "always", num_args = 1..)]
    pub root_fs_path: Vec<String>,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// pass dynamic SQLite extensions, one or more --sqlite-dyn-extn in the CLI
    #[arg(long, env = "SURVEILR_SQLITE_DYN_EXTNS")]
    pub sqlite_dyn_extn: Vec<String>,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short = 'I', long)]
    pub state_db_init_sql: Vec<String>,

    /// include the surveil database in the ingestion candidates
    #[arg(long)]
    pub include_state_db_in_ingestion: bool,

    /// show stats as an ASCII table after completion
    #[arg(long)]
    pub stats: bool,

    /// show stats in JSON after completion (deprecated: use --output json)
    #[arg(long)]
    pub stats_json: bool,

    /// Output format for results (json, csv, table)
    #[arg(long, value_enum)]
    pub output: Option<OutputFormat>,

    /// save the options as a new behavior
    #[arg(long)]
    pub save_behavior: Option<String>,

    /// Tenant Identifier for multitenancy
    #[arg(long)]
    pub tenant_id: Option<String>,

    /// Tenant name for multitenancy
    #[arg(long)]
    pub tenant_name: Option<String>,

    /// Auto Transfrom CSV ingested from files
    #[arg(long, default_value = "false")]
    pub csv_transform_auto: bool,

    /// Enable streaming mode for large files. Content is not stored in database, only file path is kept.
    /// Files are read from disk during transformation. Useful for multi-GB CSV/JSONL files to prevent SQLITE_TOOBIG errors.
    #[arg(long, default_value = "false")]
    pub stream_large_files: bool,

    /// Enable daemon mode to watch for file changes and automatically ingest
    #[arg(long)]
    pub watch: bool,

    /// File patterns to ignore in watch mode (e.g., "*.tmp,*.log")
    #[arg(long, env = "SURVEILR_WATCH_IGNORE")]
    pub watch_ignore: Vec<String>,

    /// File patterns to include in watch mode (e.g., "*.pdf,*.docx")
    #[arg(long, env = "SURVEILR_WATCH_INCLUDE")]
    pub watch_include: Vec<String>,

    /// Debounce duration in seconds for watch mode (default: 2)
    #[arg(long, default_value = "2")]
    pub watch_debounce: u64,

    /// Maximum concurrent ingestion tasks in watch mode (default: 4)
    #[arg(long, default_value = "4")]
    pub watch_concurrency: usize,

    /// Key identifier for capex stdin configuration
    #[arg(long)]
    pub capex_stdin_key: Option<String>,

    /// SQL query to retrieve configuration for capex stdin
    #[arg(long)]
    pub capex_stdin_sql: Option<String>,

    /// Normalize Singer RECORD timestamps to prevent duplicates from time_extracted fields (default: true)
    #[arg(long, default_value_t = true, env = "SURVEILR_NORMALIZE_SINGER_TIMESTAMPS", action = clap::ArgAction::Set)]
    pub normalize_singer_timestamps: bool,

}

impl IngestFilesArgs {
    pub fn to_pretty_json(&self) -> anyhow::Result<String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| anyhow!("Failed to serialize to pretty JSON: {}", e))
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        // Validate that if capex_stdin_key is provided, capex_stdin_sql must also be provided
        if self.capex_stdin_key.is_some() && self.capex_stdin_sql.is_none() {
            anyhow::bail!("--capex-stdin-key requires --capex-stdin-sql to be specified");
        }
        if self.capex_stdin_sql.is_some() && self.capex_stdin_key.is_none() {
            anyhow::bail!("--capex-stdin-sql requires --capex-stdin-key to be specified");
        }
        Ok(())
    }
}


/// Ingest tasks from various sources
///
/// EXAMPLES:
///
///     # Ingest tasks from stdin
///
///     cat tasks.jsonl | grep -v "^#" | surveilr ingest tasks -d resource-surveillance.sqlite.db --stdin
///
///     # Ingest tasks with stats output
///
///     cat device-compute.jsonl | surveilr ingest tasks -d tasks.db --stdin --stats
///
///     # Ingest tasks with JSON stats
///
///     cat device-security.jsonl | surveilr ingest tasks -d tasks.db --stdin --stats-json
#[derive(Debug, Serialize, Args, Clone)]
pub struct IngestTasksArgs {
    /// Load configuration from a saved profile
    #[arg(long)]
    pub profile: Option<String>,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short = 'I', long)]
    pub state_db_init_sql: Vec<String>,

    /// read tasks from STDIN
    #[arg(long)]
    pub stdin: bool,

    /// show session stats after completion
    #[arg(long)]
    pub stats: bool,

    /// show session stats as JSON after completion (deprecated: use --output json)
    #[arg(long)]
    pub stats_json: bool,

    /// Output format for results (json, csv, table)
    #[arg(long, value_enum)]
    pub output: Option<OutputFormat>,
}

/// Ingest uniform resources content from multiple sources
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum IngestCommands {
    Files(IngestFilesArgs),
    Tasks(IngestTasksArgs),
    Imap(IngestImapArgs),
}

/// Notebooks maintenance utilities
///
/// EXAMPLES:
///
///     # List all notebooks
///
///     surveilr notebooks -d resource-surveillance.sqlite.db ls
///
///     # List only migratable SQL cells
///
///     surveilr notebooks -d resource-surveillance.sqlite.db ls --migratable
///
///     # Output specific notebook cells
///
///     surveilr notebooks -d resource-surveillance.sqlite.db cat -n "setup%" -c "init%"
#[derive(Debug, Serialize, Args, Clone)]
pub struct NotebooksArgs {
    /// Load configuration from a saved profile
    #[arg(long)]
    pub profile: Option<String>,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: Option<String>,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short = 'I', long)]
    state_db_init_sql: Vec<String>,

    #[command(subcommand)]
    pub command: NotebooksCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum NotebooksCommands {
    /// Notebooks' cells emit utilities
    Cat {
        /// search for these notebooks (include % for LIKE otherwise =)
        #[arg(short, long)]
        notebook: Vec<String>,

        /// search for these cells (include % for LIKE otherwise =)
        #[arg(short, long)]
        cell: Vec<String>,

        /// add separators before each cell
        #[arg(short, long)]
        seps: bool,
    },

    /// list all notebooks
    #[command(name = "list", alias = "ls")]
    List {
        /// list all SQL cells that will be handled by execute_migrations
        #[arg(short, long)]
        migratable: bool,

        /// Limit the number of results returned (default: unlimited)
        #[arg(long)]
        limit: Option<usize>,
    },
}

/// Configuration to start the SQLPage webserver
#[derive(Debug, Serialize, Args, Clone)]
pub struct WebUiArgs {
    /// Load configuration from a saved profile
    #[arg(long)]
    pub profile: Option<String>,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// Base URL for SQLPage to start from. Defaults to "/index.sql".
    #[arg(
        short = 'u',
        long,
        default_value = "/",
        default_missing_value = "always"
    )]
    pub url_base_path: String,

    /// Port to bind sqplage webserver to
    #[arg(short = 'p', long, default_value_t = 9000)]
    pub port: u16,

    /// Host to bind the server to
    #[arg(long, default_value = "localhost")]
    pub host: String,

    /// Port that any OTEL compatible service is running on.
    #[arg(short = 'o', long)]
    pub otel: Option<u16>,

    /// Metrics port. Used for scraping metrics with tools like OpenObserve or Prometheus
    #[arg(short = 'm', long)]
    pub metrics: Option<u16>,

    /// Open the SQLPage webpage in the default browser
    #[arg(long, default_value = "false")]
    pub open: bool,

    /// OIDC Issuer URL for SSO authentication
    #[arg(long, env = "SURVEILR_OIDC_ISSUER_URL")]
    pub oidc_issuer_url: Option<String>,

    /// OIDC Client ID for SSO authentication
    #[arg(long, env = "SURVEILR_OIDC_CLIENT_ID")]
    pub oidc_client_id: Option<String>,

    /// OIDC Client Secret for SSO authentication
    #[arg(long, env = "SURVEILR_OIDC_CLIENT_SECRET")]
    pub oidc_client_secret: Option<String>,

    /// Enable SQL eval endpoint at specified path (e.g. "/sql-eval.sql")
    #[arg(long)]
    pub allow_sql_eval: Option<String>,

    /// Token required for SQL eval endpoint authentication
    #[arg(long)]
    pub sql_eval_token: Option<String>,
}

/// Ask AI utilities for natural language database queries
///
/// EXAMPLES:
///
///     # Convert natural language to SQL and execute
///
///     surveilr ask-ai sql "show all devices" -d resource-surveillance.sqlite.db
///
///     # Query with JSON output
///
///     surveilr ask-ai sql "count files by type" -d evidence.db --output json
///
///     # Use custom LLM model and endpoint
///
///     surveilr ask-ai sql "list recent ingestions" -d evidence.db --llm-model gpt-4 --llm-endpoint https://api.openai.com/v1/chat/completions
#[derive(Debug, Serialize, Args, Clone)]
pub struct AskAiArgs {
    #[command(subcommand)]
    pub command: AskAiCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum AskAiCommands {
    /// Convert natural language to SQL and execute against the database
    Sql {
        /// Load configuration from a saved profile
        #[arg(long)]
        profile: Option<String>,

        /// Natural language query to convert to SQL
        query: String,

        /// target SQLite database
        #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,
        
        /// LLM API endpoint (OpenAI compatible)
        #[arg(long, env = "SURVEILR_LLM_API_ENDPOINT")]
        llm_endpoint: Option<String>,
        
        /// LLM API key
        #[arg(long, env = "SURVEILR_LLM_API_KEY")]
        llm_api_key: Option<String>,
        
        /// LLM model name
        #[arg(long, default_value = "gpt-4", env = "SURVEILR_LLM_MODEL")]
        llm_model: String,
        
        /// Output format for results
        #[arg(long, value_enum, default_value = "table")]
        output: OutputFormat,
        
        /// Show the generated SQL query before execution
        #[arg(long)]
        show_query: bool,
        
        /// Only generate SQL, don't execute
        #[arg(long)]
        sql_only: bool,
        
        /// Maximum number of rows to return
        #[arg(long, default_value = "100")]
        limit: usize,
    }
}

#[derive(Debug, Clone, ValueEnum, Serialize)]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
    Markdown,
}

/// MCP (Model Context Protocol) server utilities
///
/// EXAMPLES:
///
///     # Start MCP server for AI chat engines
///
///     surveilr mcp server -d resource-surveillance.sqlite.db
///
///     # List available MCP capabilities
///
///     surveilr mcp list -d resource-surveillance.sqlite.db
///
///     # Generate SKILL.md for AI coding assistants
///
///     surveilr mcp skill -d resource-surveillance.sqlite.db > SKILL.md
#[derive(Debug, Serialize, Args, Clone)]
pub struct McpArgs {
    #[command(subcommand)]
    pub command: McpCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum McpCommands {
    /// Start MCP server for AI chat engines to query RSSD
    Server {
        /// Load configuration from a saved profile
        #[arg(long)]
        profile: Option<String>,

        /// target SQLite database (RSSD)
        #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,
    },

    /// List available MCP capabilities
    List {
        /// Load configuration from a saved profile
        #[arg(long)]
        profile: Option<String>,

        /// target SQLite database (RSSD)
        #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,

        /// Limit the number of results returned (default: unlimited)
        #[arg(long)]
        limit: Option<usize>,
    },

    /// Generate SKILL.md format output for AI coding assistants
    Skill {
        /// Load configuration from a saved profile
        #[arg(long)]
        profile: Option<String>,

        /// target SQLite database (RSSD)
        #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, env="SURVEILR_STATEDB_FS_PATH")]
        state_db_fs_path: String,
    },
}

/// Profile management utilities for saving and reusing configurations
#[derive(Debug, Serialize, Args, Clone)]
pub struct ProfileArgs {
    #[command(subcommand)]
    pub command: ProfileCommands,
}

#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum ProfileCommands {
    /// Save current configuration as a named profile
    Save {
        /// Profile name
        name: String,

        /// Database path to save in profile
        #[arg(short='d', long)]
        state_db_fs_path: Option<String>,

        /// Root path for file operations
        #[arg(short='r', long)]
        root_fs_path: Option<String>,

        /// Suppress all output except errors
        #[arg(long)]
        quiet: bool,

        /// Output format
        #[arg(long)]
        output: Option<String>,

        /// Force overwrite if profile already exists
        #[arg(short='f', long)]
        force: bool,
    },

    /// List all saved profiles
    List,

    /// Show details of a specific profile
    Show {
        /// Profile name
        name: String,
    },

    /// Delete a saved profile
    Delete {
        /// Profile name
        name: String,
    },
}
