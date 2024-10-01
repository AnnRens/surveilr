use std::fmt::Display;

use clap::{Args, ValueEnum};
use execution::ExecutionEngineType;
use serde::{Deserialize, Serialize};

mod execution;
mod execution_statements;
mod script;
// mod engines;

pub mod orchestration;
pub mod transformers;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

pub use execution::SurveilrExecution;
pub use execution_statements::*;

pub const TRANSFORM_CSV: &str = "Transform CSV";
pub const TRANSFORM_HTML: &str = "Transform HTML";
pub const TRANSFORM_XML: &str = "Transform XML";
pub const DEIDENTIFICATION: &str = "De-identification";
pub const VERIFICATION: &str = "Verification and Validation";
pub const NOTEBOOK: &str = "Notebook";

#[derive(Debug, Clone, Copy, ValueEnum, Default, Serialize, Deserialize)]
pub enum OutputFormat {
    #[default]
    Json,
    Line,
    Table,
}

impl Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            OutputFormat::Json => f.write_str("json"),
            OutputFormat::Line => f.write_str("line"),
            OutputFormat::Table => f.write_str("table"),
        }
    }
}

/// Execute `sqlite3` and `duckdb` commands directly with unopinionated and very lightweight logging. This command is the generalized version of `orchestrate`.
#[derive(Debug, Args, Clone, Serialize)]
pub struct ShellArgs {
    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// Perform all SQL executions with this shell. Defaults to `rusqlite`(which is also sqlite3).
    #[arg(long, default_value_t = ExecutionEngineType::Rusqlite)]
    pub engine: ExecutionEngineType,

    /// SQL scripts to execute (file paths or URLs)
    #[arg(required = false)]
    pub scripts: Vec<String>,

    /// run "COMMAND" before reading stdin
    #[arg(long)]
    pub cmd: Option<String>,

    /// skip logging. shell executions are logged in `orchestration_*`` related tables
    #[arg(long, default_value = "false")]
    pub no_observability: bool,

    /// Return the output of the last SQL statement in JSON
    #[arg(long, default_value_t = OutputFormat::Json)]
    pub output: OutputFormat,

    /// Import environment variables to place into the `session_state_ephemeral` table.
    /// Pass `.*` to import all env variables or any regular expression to determine which env vars are imported.
    #[arg(long)]
    pub import_env: Option<String>,

    /// A Special argument to override the name of `session_state_ephemeral`.
    #[arg(long, default_value = "session_state_ephemeral")]
    session_state_table_name: String,

    /// Emit error messages to STDERR
    #[arg(long, default_value = "false")]
    pub silent: bool,

    /// Emit the orchestration session ID to STDOUT
    #[arg(long, default_value = "false")]
    pub emit_session_id: bool,
}
