use std::{fs::File, io::Read};

use anyhow::Context;

use crate::persist::DbConn;

#[derive(Debug)]
pub struct Orchestration {
    pub sql_scripts: Vec<String>,
    pub nature: String,
    pub state_db_fs_path: String,
}

impl Orchestration {
    pub fn start(&self) -> anyhow::Result<()> {
        let mut dbc = DbConn::new(&self.state_db_fs_path, 0)?;
        let tx = dbc.init(None)?;

        for script in &self.sql_scripts {
            let mut file = File::open(script).with_context(|| {
                format!(
                    "[orchestration]: failed to open script {} for execution",
                    script
                )
            })?;
            let mut sql = String::new();
            file.read_to_string(&mut sql)?;

            tx.execute_batch(&sql).with_context(|| format!("Failed to execute contents of script: {} against RSSD: {}", script, self.state_db_fs_path))?;
        }

        tx.commit()?;

        Ok(())
    }
}
