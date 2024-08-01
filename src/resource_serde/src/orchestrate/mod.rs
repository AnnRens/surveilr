use crate::persist::DbConn;
use anyhow::Context as AnyhowContext;
use orchestration_details::{OrchestratedItem, OrchestrationDetail};
use rusqlite::{params, Transaction};
use serde_json::{json, Value};
use statements::INS_ORCHESTRATION_SESSION_FINISH_SQL;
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
        let mut orchestration_details =
            OrchestrationDetail::new(&tx, &self.nature, &state_db_fs_path, self.cmd_json.clone())
                .with_context(|| "[orchestrate]: failed to create orchestration details")?;

        for script in &sql_scripts {
            let mut orchestrated_item = OrchestratedItem::default();

            let mut file = File::open(script).with_context(|| {
                format!(
                    "[orchestration]: failed to open script {} for execution",
                    script
                )
            })?;
            let mut sql = String::new();
            file.read_to_string(&mut sql)?;

            match tx.execute_batch(&sql)
            // .with_context(|| {
            //     format!(
            //         "Failed to execute contents of script: {} against RSSD: {}",
            //         script, state_db_fs_path
            //     )
            // })
             {
                Ok(_) => {
                    orchestrated_item.state.transition_result = Some(
                        json!({ "result": "success", "description": "NULL", "error": "NULL" }),
                    );
                    orchestrated_item.exec.exec_status = String::from("SUCCESS");
                    orchestrated_item.exec.exec_code = 0;
                    orchestrated_item.exec.output_text = Some(format!(
                        "Executed {} successfully against RSSD: {}",
                        script, state_db_fs_path
                    ));
                }
                Err(err) => {
                    orchestrated_item.state.transition_result = Some(
                        json!({ "result": "failure", "description": "NULL", "error": err.to_string() }),
                    );
                    orchestrated_item.exec.output_text = Some(format!(
                        "Failed to execute {} against RSSD: {}. Error: {}",
                        script, state_db_fs_path, err
                    ));
                    orchestrated_item.session_issue.issue_type =
                        String::from("Orchestration Execution Error");
                    orchestrated_item.session_issue.issue_message = err.to_string();
                }
            };

            orchestration_details.orchestrated_items.insert(script.to_string(), orchestrated_item);
        }

        // TODO: make the insertion per script instead of accumulating because of memory
        orchestration_details
            .insert(&tx, None)
            .with_context(|| "[orchestrate]: inserting orchestrated data")?;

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
