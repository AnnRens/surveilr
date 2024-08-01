use crate::{ingest::shared, persist::DbConn};
use anyhow::Context as AnyhowContext;
use rusqlite::params;
use serde_json::json;
use statements::{
    INS_ORCHESTRATION_SESSION_ENTRY_SQL, INS_ORCHESTRATION_SESSION_EXEC_SQL,
    INS_ORCHESTRATION_SESSION_FINISH_SQL, INS_ORCHESTRATION_SESSION_SQL,
    INS_ORCHESTRATION_SESSION_STATE_SQL,
};
use std::{fmt::Display, fs::File, io::Read};
use tracing::error;

mod statements;

#[derive(Debug)]
pub enum OrchestrationNature {
    VandV,
    Deidentification,
    Transformation,
}

impl Display for OrchestrationNature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrchestrationNature::Deidentification => f.write_str("deidentification"),
            OrchestrationNature::Transformation => f.write_str("transformation"),
            OrchestrationNature::VandV => f.write_str("V&V"),
        }
    }
}

#[derive(Debug)]
pub struct Orchestration {
    pub sql_scripts: Vec<String>,
    pub nature: OrchestrationNature,
    pub state_db_fs_path: String,
    pub cmd_json: String,
    dbc: DbConn,
    orchestration_nature_id: String,
}

impl Orchestration {
    pub fn new(
        state_db_fs_path: &str,
        nature: OrchestrationNature,
        scripts: &[String],
        cmd: &str,
    ) -> anyhow::Result<Self> {
        let dbc = DbConn::new(state_db_fs_path, 0)?;

        Ok(Orchestration {
            sql_scripts: scripts.to_vec(),
            state_db_fs_path: state_db_fs_path.to_string(),
            nature,
            dbc,
            orchestration_nature_id: String::from(""),
            cmd_json: cmd.to_string(),
        })
    }

    // Initiates the session
    // `end` commits the transaction, fills in the session time, and required details
    pub fn start(&mut self) -> anyhow::Result<()> {
        let state_db_fs_path = self.state_db_fs_path.clone();
        let sql_scripts = self.sql_scripts.clone();

        let tx = self.dbc.init(None)?;

        let (device_id, _) =
            shared::upsert_device(&tx, "orchestrate").with_context(|| "insert device_id")?;

        let orchestration_nature_id: String = tx
            .query_row(
                &format!(
                    "SELECT orchestration_nature_id FROM orchestration_nature WHERE orchestration_nature_id = '{}'",
                    self.nature
                ),
                [],
                |row| row.get(0),
            )
            .with_context(|| {
                format!(
                    "[orchestrate]: fetching orchestration_nature_id for {} in {}",
                    self.nature, state_db_fs_path
                )
            })?;

        let orchestration_session_id: String = tx
            .query_row(
                INS_ORCHESTRATION_SESSION_SQL,
                params![
                    &device_id,
                    &orchestration_nature_id,
                    env!("CARGO_PKG_VERSION"),
                    &None::<String>,
                    &self.cmd_json,
                    &None::<String>,
                    &None::<String>
                ],
                |row| row.get(0),
            )
            .with_context(|| "[orchestrate]: starting orchestration session")?;

        for script in &sql_scripts {
            let orchestration_session_entry_id: String = tx
                .query_row(
                    INS_ORCHESTRATION_SESSION_ENTRY_SQL,
                    params![
                        &orchestration_session_id,
                        &script,
                        &None::<String>,
                        &None::<String>
                    ],
                    |row| row.get(0),
                )
                .with_context(|| "[orchestrate]: creating the orchestration session entry")?;

            let mut file = File::open(script).with_context(|| {
                format!(
                    "[orchestration]: failed to open script {} for execution",
                    script
                )
            })?;
            let mut sql = String::new();
            file.read_to_string(&mut sql)?;

            tx.execute_batch(&sql).with_context(|| {
                format!(
                    "Failed to execute contents of script: {} against RSSD: {}",
                    script, state_db_fs_path
                )
            })?;

            let _orchestration_session_state_id: String = tx
                .query_row(
                    INS_ORCHESTRATION_SESSION_STATE_SQL,
                    params![
                        &orchestration_session_id,
                        &orchestration_session_entry_id,
                        String::from(""), // TODO
                        String::from(""), // TODO
                        &None::<String>,
                        &None::<String>,
                        &None::<String>
                    ],
                    |row| row.get(0),
                )
                .with_context(|| "[orchestrate]: creating the orchestration session state")?;

            let _orchestration_session_exec_id: String = tx
                .query_row(
                    INS_ORCHESTRATION_SESSION_EXEC_SQL,
                    params![
                        String::from(""), // TODO like shell, sql use an enum
                        &orchestration_session_id,
                        &orchestration_session_entry_id,
                        &None::<String>,
                        &None::<String>,  // TODO, decide on the kind of namespace
                        String::from(""), // TODO generate random id
                        1,                // TODO: 0 for success
                        String::from("failure"), // todo: use an enum for success and failure
                        &script,
                        String::from(""),
                        String::from(""),
                        json!({"nature": "sql"}).to_string(),
                        &None::<String>,
                        &None::<String>
                    ],
                    |row| row.get(0),
                )
                .with_context(|| "[orchestrate]: creating the orchestration session execution")?;
        }

        match tx.execute(
            INS_ORCHESTRATION_SESSION_FINISH_SQL,
            params![orchestration_session_id],
        ) {
            Ok(_) => {}
            Err(err) => {
                error!(
                    "[orchestrate] unable to execute SQL {} in {}: {}",
                    INS_ORCHESTRATION_SESSION_FINISH_SQL, self.state_db_fs_path, err
                )
            }
        }

        tx.commit()?;
        Ok(())
    }
}
