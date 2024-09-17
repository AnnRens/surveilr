use clap::{Args, ValueEnum};
use serde::Serialize;

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

#[derive(Debug, Clone, Copy, ValueEnum, Default, Serialize)]
pub enum ExecutionEngine {
    #[default]
    Rusqlite,
    Duckdb,
    Rhai,
}

/// Execute `sqlite3` and `duckdb` commands directly with unopinionated and very lightweight logging. This command is the generalized version of `orchestrate`.
#[derive(Debug, Args, Clone, Serialize)]
pub struct ShellArgs {
    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// Perform all SQL executions with this shell. Defaults to `rusqlite`(which is also sqlite3).
    #[arg(long)]
    pub engine: ExecutionEngine
}
