use clap::Args;
use execution::ExecutionEngine;
use serde::Serialize;

mod execution;
mod script;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

pub use execution::SurveilrExecution;

/// Execute `sqlite3` and `duckdb` commands directly with unopinionated and very lightweight logging. This command is the generalized version of `orchestrate`.
#[derive(Debug, Args, Clone, Serialize)]
pub struct ShellArgs {
    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// Perform all SQL executions with this shell. Defaults to `rusqlite`(which is also sqlite3).
    #[arg(long, default_value_t = ExecutionEngine::Rusqlite)]
    pub engine: ExecutionEngine,

    /// SQL scripts to execute (file paths or URLs)
    #[arg(required = true)]
    pub scripts: Vec<String>,
}
