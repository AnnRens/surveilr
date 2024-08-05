use crate::persist::DbConn;
use anyhow::Context as AnyhowContext;
use orchestration_details::OrchestrationDetail;
use rusqlite::{functions::FunctionFlags, params, Transaction};
use serde_json::Value;
use statements::{
    INS_ORCHESTRATION_SESSION_ENTRY_SQL, INS_ORCHESTRATION_SESSION_FINISH_SQL,
    INS_ORCHESTRATION_SESSION_STATE_SQL,
};
use std::{fmt::Display, fs::File, io::Read};
use tracing::error;

mod orchestration_details;
mod statements;

trait InsertableOrchestrableData {
    /// Insert any data into an orchestration related table and return the ID of that data.
    /// It takes in optional arguments that the query might need
    fn insert(
        &self,
        tx: &Transaction,
        args: Option<(String, String, String)>,
    ) -> anyhow::Result<String>;
}

#[derive(Debug, Default, Clone)]
pub enum OrchestrationNature {
    #[default]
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
    pub cmd_json: Value,
    dbc: DbConn,
}

pub fn declare_functions(
    tx: &Transaction,
    device_id: String,
    session_id: Option<String>,
) -> anyhow::Result<()> {
    tx.create_scalar_function("device_id", 0, FunctionFlags::SQLITE_UTF8, move |ctx| {
        assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
        Ok(device_id.to_string())
    })?;

    tx.create_scalar_function(
        "surveilr_version",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
            let version = env!("CARGO_PKG_VERSION");
            Ok(version.to_string())
        },
    )?;

    tx.create_scalar_function(
        "surveilr_orchestration_context_session_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
            Ok(session_id.clone())
        },
    )?;

    Ok(())
}

// create a ScriptType struct

impl Orchestration {
    pub fn new(
        state_db_fs_path: &str,
        nature: OrchestrationNature,
        scripts: &[String],
        cmd: &Value,
    ) -> anyhow::Result<Self> {
        let dbc = DbConn::new(state_db_fs_path, 0)?;

        Ok(Orchestration {
            sql_scripts: scripts.to_vec(),
            state_db_fs_path: state_db_fs_path.to_string(),
            nature,
            dbc,
            cmd_json: cmd.clone(),
        })
    }

    pub fn start(&mut self) -> anyhow::Result<()> {
        let state_db_fs_path = self.state_db_fs_path.clone();
        let sql_scripts = self.sql_scripts.clone();

        let tx = self.dbc.init(None)?;
        let orchestration_details =
            OrchestrationDetail::new(&tx, &self.nature, &state_db_fs_path, self.cmd_json.clone())
                .with_context(|| "[orchestrate]: failed to create orchestration details")?;

        declare_functions(
            &tx,
            orchestration_details.device_id.clone(),
            Some(orchestration_details.orchestration_session_id.clone()),
        )?;

        for script in &sql_scripts {
            let orchestration_session_entry_id: String = tx
                .query_row(
                    INS_ORCHESTRATION_SESSION_ENTRY_SQL,
                    params![
                        &orchestration_details.orchestration_session_id,
                        &script,
                        &None::<String>,
                        &None::<String>
                    ],
                    |row| row.get(0),
                )
                .with_context(|| "[orchestrate]: creating the orchestration session entry")?;

            let _: String = tx
                .query_row(
                    INS_ORCHESTRATION_SESSION_STATE_SQL,
                    params![
                        &orchestration_details.orchestration_session_id,
                        &orchestration_session_entry_id,
                        "surveilr_orchestration_init",
                        "surveilr_orch_progress",
                        &None::<String>,
                        &None::<String>,
                        &None::<String>
                    ],
                    |row| row.get(0),
                )
                .with_context(|| "[orchestrate]: creating the orchestration session state")?;

            let mut file = File::open(script).with_context(|| {
                format!(
                    "[orchestration]: failed to open script {} for execution",
                    script
                )
            })?;
            let mut sql = String::new();
            file.read_to_string(&mut sql)?;

            match tx.execute_batch(&sql) {
                Ok(_) => {
                    let _: String = tx
                        .query_row(
                            INS_ORCHESTRATION_SESSION_STATE_SQL,
                            params![
                                &orchestration_details.orchestration_session_id,
                                &orchestration_session_entry_id,
                                "surveilr_orchestration_init",
                                "surveilr_orch_completed",
                                &None::<String>,
                                &None::<String>,
                                &None::<String>
                            ],
                            |row| row.get(0),
                        )
                        .with_context(|| {
                            "[orchestrate]: finishing the orchestration session state"
                        })?;
                }
                Err(err) => {
                    eprintln!("Failed to execute script {script} against RSSD. Error: {err}");
                }
            };
        }

        match tx.execute(
            INS_ORCHESTRATION_SESSION_FINISH_SQL,
            params![orchestration_details.orchestration_session_id],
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
