use std::path::PathBuf;

use clap::Args;
use serde::{Deserialize, Serialize};

use crate::deidentify::Deidentifier;

use super::DEFAULT_STATEDB_FS_PATH;

/// PII and PHI Deidentification StrategSerialize
#[derive(Debug, Serialize, Args, Clone, Deserialize)]
pub struct DeidentifyArgs {
    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    state_db_fs_path: String,

    /// Path to SQL Script to deidentify data
    #[arg(short = 's', long)]
    sql: String,
}

impl DeidentifyArgs {
    pub fn deidentify(&self) -> anyhow::Result<()> {
        let deidentifier = Deidentifier {
            db: PathBuf::from(&self.state_db_fs_path),
            sql: PathBuf::from(&self.sql),
        };
        deidentifier.deidentify()?;

        Ok(())
    }
}
