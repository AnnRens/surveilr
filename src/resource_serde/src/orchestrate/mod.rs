use std::fmt::Display;

use crate::persist::DbConn;
use anyhow::Context as AnyhowContext;
use orchestration_details::OrchestrationDetail;
use rusqlite::{params, Transaction};
use script_orchestration::ScriptOrchestration;
use serde_json::Value;

mod functions;
mod notebook;
mod orchestration_details;
mod script_orchestration;
mod session_report;
mod statements;
pub mod transformers;

pub use notebook::NotebookOrchestration;
pub use session_report::SessionReport;

pub const TRANSFORM_CSV: &str = "Transform CSV";
pub const TRANSFORM_HTML: &str = "Transform HTML";
pub const TRANSFORM_XML: &str = "Transform XML";
pub const DEIDENTIFICATION: &str = "De-identification";
pub const VERIFICATION: &str = "Verification and Validation";
pub const NOTEBOOK: &str = "Notebook";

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
    TransformCsv,
    TransformHtml,
    TransformXml,
    Notebook,
}

impl Display for OrchestrationNature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrchestrationNature::Deidentification => f.write_str("deidentification"),
            OrchestrationNature::TransformCsv => f.write_str("surveilr-transform-csv"),
            OrchestrationNature::TransformHtml => f.write_str("surveilr-transform-html"),
            OrchestrationNature::TransformXml => f.write_str("surveilr-transform-xml"),
            OrchestrationNature::VandV => f.write_str("V&V"),
            OrchestrationNature::Notebook => f.write_str("notebook"),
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
    pub save_script_content: bool,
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
            save_script_content: true,
        })
    }

    pub fn turn_off_script_saving(&mut self) {
        self.save_script_content = false
    }

    pub async fn start(&mut self) -> anyhow::Result<()> {
        let state_db_fs_path = self.state_db_fs_path.clone();
        let sql_scripts = self.sql_scripts.clone();

        let tx = self.dbc.init(None)?;
        let orchestration_details =
            OrchestrationDetail::new(&tx, &self.nature, &state_db_fs_path, self.cmd_json.clone())
                .with_context(|| "[orchestrate]: failed to create orchestration details")?;

        let orchestration_scripts =
            ScriptOrchestration::new(&sql_scripts, self.save_script_content).await?;
        orchestration_scripts.orchestrate(&tx, &orchestration_details.orchestration_session_id)?;

        match tx.execute(
            "UPDATE orchestration_session
             SET 
                 orch_finished_at = CURRENT_TIMESTAMP,
                 elaboration = COALESCE(?, elaboration)
             WHERE orchestration_session_id = ?;",
            params![
                None::<String>,
                &orchestration_details.orchestration_session_id 
            ],
        ) {
            Ok(_) => {}
            Err(err) => {
                eprintln!(
                    "[orchestrate] unable to execute SQL in {}: {}",
                    self.state_db_fs_path, err
                );
            }
        }
        

        tx.commit()?;
        Ok(())
    }
}
