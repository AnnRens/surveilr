use anyhow::anyhow;
use rusqlite::{Connection, OpenFlags};

use crate::persist::select_notebooks_and_cells;

use super::{Orchestration, OrchestrationNature};

#[derive(Debug)]
pub struct NotebookOrchestration {
    pub state_db_fs_path: String,
    pub nature: OrchestrationNature,
    pub notebooks: Vec<String>,
    pub cells: Vec<String>,
}

impl NotebookOrchestration {
    pub fn new(state_db_fs_path: &str, notebooks: &[String], cells: &[String]) -> Self {
        NotebookOrchestration {
            state_db_fs_path: state_db_fs_path.to_string(),
            nature: OrchestrationNature::Notebook,
            notebooks: notebooks.to_vec(),
            cells: cells.to_vec(),
        }
    }

    pub async fn orchestrate(&self, cmd: &serde_json::Value) -> anyhow::Result<()> {
        let mut sql_scripts = Vec::new();

        {
            let conn = Connection::open_with_flags(
                &self.state_db_fs_path,
                OpenFlags::SQLITE_OPEN_READ_WRITE,
            )
            .map_err(|e| anyhow!("{e}"))?;

            match select_notebooks_and_cells(&conn, &self.notebooks, &self.cells) {
                Ok(matched) => {
                    for row in matched {
                        let (_notebook, _kernel, _cell, code) = row;
                        // println!("{code}");
                        sql_scripts.push(code);
                    }
                }
                Err(err) => eprintln!("Notebooks cells command error: {}", err),
            };
        }

        let mut orchestration = Orchestration::new(
            &self.state_db_fs_path,
            self.nature.clone(),
            &sql_scripts,
            cmd,
        )?;

        orchestration.start().await?;
        Ok(())
    }
}
