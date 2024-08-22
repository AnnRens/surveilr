use anyhow::{Context, Result};
use rusqlite::{params, Connection, Transaction};

use super::{
    orchestration_details::OrchestrationDetail, script_orchestration::ScriptOrchestration,
    OrchestrationNature,
};
use crate::persist::{select_notebooks_and_cells, DbConn};

#[derive(Debug)]
pub struct NotebookOrchestration {
    pub state_db_fs_path: String,
    pub nature: OrchestrationNature,
    pub notebooks: Vec<String>,
    pub cells: Vec<String>,
    pub args: Vec<String>,
}

impl NotebookOrchestration {
    pub fn new(
        state_db_fs_path: &str,
        notebooks: &[String],
        cells: &[String],
        args: &[String],
    ) -> Self {
        NotebookOrchestration {
            state_db_fs_path: state_db_fs_path.to_string(),
            nature: OrchestrationNature::Notebook,
            notebooks: notebooks.to_vec(),
            cells: cells.to_vec(),
            args: args.to_vec(),
        }
    }

    pub async fn orchestrate(&self, cmd: &serde_json::Value) -> Result<()> {
        let mut dbc = DbConn::new(&self.state_db_fs_path, 0)?;

        let sql_scripts = self.fetch_sql_scripts(&dbc.conn)?;

        let tx = dbc.init(None).context("Failed to start a transaction")?;

        let orchestration_details =
            OrchestrationDetail::new(&tx, &self.nature, &self.state_db_fs_path, cmd.clone())
                .context("[orchestrate]: failed to create orchestration details")?;

        self.create_temp_table(&tx)?;

        self.insert_args_into_temp_table(&tx, &orchestration_details.session_id)?;

        let orchestration_scripts = ScriptOrchestration::new(&sql_scripts, true).await?;
        orchestration_scripts.orchestrate(&tx, &orchestration_details.orchestration_session_id)?;

        self.finish_orchestration(&tx, &orchestration_details.orchestration_session_id)?;

        tx.commit().context("Failed to commit the transaction")?;

        Ok(())
    }

    fn fetch_sql_scripts(&self, conn: &Connection) -> Result<Vec<String>> {
        let matched = select_notebooks_and_cells(conn, &self.notebooks, &self.cells)
            .context("Failed to select notebooks and cells")?;

        let sql_scripts: Vec<String> = matched
            .into_iter()
            .map(|row| {
                let (_notebook, _kernel, _cell, code) = row;
                code
            })
            .collect();

        Ok(sql_scripts)
    }

    fn create_temp_table(&self, tx: &Transaction) -> Result<()> {
        tx.execute(
            "CREATE TEMPORARY TABLE surveilr_orchestration_session_arg (
                session_id TEXT NOT NULL,
                key TEXT NOT NULL,
                value TEXT NOT NULL
            )",
            [],
        )
        .context("Failed to create temp table")?;
        Ok(())
    }

    fn insert_args_into_temp_table(&self, tx: &Transaction, session_id: &str) -> Result<()> {
        for arg in &self.args {
            let parts: Vec<&str> = arg.splitn(2, '=').collect();
            if parts.len() == 2 {
                let key = parts[0];
                let value = parts[1];
                tx.execute(
                    "INSERT INTO surveilr_orchestration_session_arg (session_id, key, value) VALUES (?1, ?2, ?3)",
                    params![session_id, key, value],
                ).context("Failed to insert args into temp table")?;
            } else {
                eprintln!("Invalid argument format: {}", arg);
            }
        }
        Ok(())
    }

    fn finish_orchestration(&self, tx: &Transaction, session_id: &str) -> Result<()> {
        match tx.execute(
            "UPDATE orchestration_session
             SET 
                 orch_finished_at = CURRENT_TIMESTAMP,
                 elaboration = COALESCE(?, elaboration)
             WHERE orchestration_session_id = ?;",
            params![None::<String>, session_id],
        ) {
            Ok(_) => {}
            Err(err) => {
                eprintln!(
                    "[orchestrate] unable to execute SQL in {}: {}",
                    self.state_db_fs_path, err
                );
            }
        };
        Ok(())
    }
}
