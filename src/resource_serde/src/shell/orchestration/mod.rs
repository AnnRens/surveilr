use std::fmt::Display;

use anyhow::Context;
use rusqlite::{params, Transaction};
use serde::{Deserialize, Serialize};

use super::execution_statements::ExecutionStatements;

pub mod orchestration_args;
pub mod session_report;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub enum OrchestrationNature {
    #[default]
    VandV,
    Deidentification,
    TransformCsv,
    TransformHtml,
    TransformXml,
    TransformMarkdown,
    TransformSinger,
    Notebook,
}

impl Display for OrchestrationNature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrchestrationNature::Deidentification => f.write_str("deidentification"),
            OrchestrationNature::TransformCsv => f.write_str("surveilr-transform-csv"),
            OrchestrationNature::TransformHtml => f.write_str("surveilr-transform-html"),
            OrchestrationNature::TransformXml => f.write_str("surveilr-transform-xml"),
            OrchestrationNature::TransformMarkdown => f.write_str("surveilr-transform-markdown"),
            OrchestrationNature::TransformSinger => f.write_str("surveilr-transform-singer"),
            OrchestrationNature::VandV => f.write_str("V&V"),
            OrchestrationNature::Notebook => f.write_str("notebook"),
        }
    }
}

#[derive(Debug, Default, Deserialize, Serialize, Clone)]
pub struct NotebookOrchestration {
    pub notebooks: Vec<String>,
    pub cells: Vec<String>,
    pub args: Vec<String>,
}

#[derive(Debug, Default, Deserialize, Serialize, Clone)]
pub struct Orchestration {
    pub nature: OrchestrationNature,
    pub notebook: Option<NotebookOrchestration>,
}

pub trait InsertableOrchestrableData {
    /// Insert any data into an orchestration related table and return the ID of that data.
    /// It takes in optional arguments that the query might need
    fn insert(
        &self,
        tx: &Transaction,
        args: Option<(String, String, String)>,
    ) -> anyhow::Result<String>;
}

impl NotebookOrchestration {
    pub fn new(notebooks: &[String], cells: &[String], args: &[String]) -> Self {
        NotebookOrchestration {
            notebooks: notebooks.to_vec(),
            cells: cells.to_vec(),
            args: args.to_vec(),
        }
    }

    pub fn create_temp_table(&self, tx: &Transaction) -> anyhow::Result<()> {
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

    pub fn insert_args_into_temp_table(
        &self,
        tx: &Transaction,
        session_id: &str,
    ) -> anyhow::Result<()> {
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
                eprintln!("Invalid argument format: {arg}");
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct OrchestratedItem {
    pub state: SessionState,
    pub exec: SessionExecution,
    pub session_issue: SessionIssue,
}

impl InsertableOrchestrableData for OrchestratedItem {
    fn insert(
        &self,
        tx: &Transaction,
        args: Option<(String, String, String)>,
    ) -> anyhow::Result<String> {
        let (orchestration_session_id, source, _) =
            args.expect("orchestration_session_id must be passed to process an orchestrated item");

        let stmts = ExecutionStatements::new();
        let orchestration_session_entry_id = stmts
            .execute_orchestration_session_entry_sql(
                tx,
                params![
                    &orchestration_session_id,
                    &source,
                    &None::<String>,
                    &None::<String>
                ],
            )
            .with_context(|| "[orchestrate]: creating the orchestration session entry")?;

        let _ = self.state.insert(
            tx,
            Some((
                orchestration_session_id.clone(),
                orchestration_session_entry_id.clone(),
                String::from(""),
            )),
        )?;

        let _ = self.exec.insert(
            tx,
            Some((
                orchestration_session_id.clone(),
                orchestration_session_entry_id.clone(),
                String::from(""),
            )),
        )?;

        let _ = self.session_issue.insert(
            tx,
            Some((
                orchestration_session_id.clone(),
                orchestration_session_entry_id.clone(),
                String::from(""),
            )),
        )?;

        Ok(orchestration_session_entry_id)
    }
}

#[derive(Debug)]
pub struct SessionState {
    pub from_state: String,
    pub to_state: String,
    pub transition_result: Option<serde_json::Value>,
    pub transition_reason: Option<String>,
    pub transitioned_at: Option<String>,
    pub elaboration: Option<serde_json::Value>,
}

impl InsertableOrchestrableData for SessionState {
    fn insert(
        &self,
        tx: &Transaction,
        args: Option<(String, String, String)>,
    ) -> anyhow::Result<String> {
        let (orchestration_session_id, orchestration_session_entry_id, _) = args.expect(
            "orchestration_session_id must be passed to insert into orchestration_session_state",
        );

        let transition_result = &self.transition_result.clone().map(|v| v.to_string());
        let stmts = ExecutionStatements::new();

        let orchestration_session_state_id = stmts
            .execute_orchestration_session_state_sql(
                tx,
                params![
                    &orchestration_session_id,
                    &orchestration_session_entry_id,
                    &self.from_state,
                    &self.to_state,
                    transition_result,
                    &self.transition_reason,
                    self.elaboration.clone().map(|e| e.to_string())
                ],
            )
            .with_context(|| "[orchestrate]: creating the orchestration session state")?;

        Ok(orchestration_session_state_id)
    }
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            from_state: String::from("INITIAL"),
            to_state: Default::default(),
            transition_reason: Default::default(),
            transitioned_at: Default::default(),
            transition_result: Default::default(),
            elaboration: None,
        }
    }
}

#[derive(Debug, Default)]
pub enum ExecutionNature {
    // Shell,
    #[default]
    Sql,
    Transformation,
}

impl Display for ExecutionNature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionNature::Sql => f.write_str("SQL"),
            ExecutionNature::Transformation => f.write_str("Transformation"),
        }
    }
}

#[derive(Debug)]
pub struct SessionExecution {
    pub namespace: String,
    pub exec_nature: ExecutionNature,
    pub exec_identity: String,
    pub exec_code: u64,
    pub exec_status: String,
    pub input_text: Option<String>,
    pub exec_error_text: Option<String>,
    pub output_text: Option<String>,
    pub output_nature: Option<String>,
    pub elaboration: Option<serde_json::Value>,
}

impl Default for SessionExecution {
    fn default() -> Self {
        Self {
            namespace: String::from("surveilr executed orchestration"),
            exec_nature: Default::default(),
            exec_identity: String::from("surveilr-exec-random"),
            exec_code: 1,
            exec_status: String::from("FAILURE"),
            input_text: Default::default(),
            exec_error_text: Default::default(),
            output_text: Default::default(),
            output_nature: Default::default(),
            elaboration: None,
        }
    }
}

impl InsertableOrchestrableData for SessionExecution {
    fn insert(
        &self,
        tx: &Transaction,
        args: Option<(String, String, String)>,
    ) -> anyhow::Result<String> {
        let (orchestration_session_id, orchestration_session_entry_id, _) = args.expect(
            "orchestration_session_id must be passed to insert into orchestration_session_execution",
        );
        let stmts = ExecutionStatements::new();
        let id = stmts
            .execute_orchestration_session_exec_sql(
                tx,
                params![
                    &self.exec_nature.to_string(),
                    &orchestration_session_id,
                    &orchestration_session_entry_id,
                    &None::<String>,
                    &self.namespace,
                    &self.exec_identity,
                    &(self.exec_code as i64),
                    &self.exec_status,
                    &self.input_text,
                    &self.exec_error_text,
                    &self.output_text,
                    &self.output_nature,
                    &None::<String>,
                    self.elaboration.clone().map(|e| e.to_string())
                ],
            )
            .with_context(|| "[orchestrate]: creating the orchestration session execution")?;

        Ok(id)
    }
}

#[derive(Debug, Default)]
pub struct SessionIssue {
    pub issue_type: String,
    pub issue_message: String,
    pub issue_row: Option<u64>,
    pub issue_column: Option<String>,
    pub invalid_value: Option<String>,
    pub remediation: Option<String>,
}

impl InsertableOrchestrableData for SessionIssue {
    fn insert(
        &self,
        tx: &Transaction,
        args: Option<(String, String, String)>,
    ) -> anyhow::Result<String> {
        let (orchestration_session_id, orchestration_session_entry_id, _) = args.expect(
            "orchestration_session_id must be passed to insert into orchestration_session_issue",
        );

        let stmts = ExecutionStatements::new();

        let id = stmts
            .execute_orchestration_session_issue_sql(
                tx,
                params![
                    &orchestration_session_id,
                    &orchestration_session_entry_id,
                    &self.issue_type,
                    &self.issue_message,
                    &self.issue_row.map(|v| v as i64),
                    &self.issue_column,
                    &self.invalid_value,
                    &self.remediation,
                    &None::<String>
                ],
            )
            .with_context(|| "[orchestrate]: creating the orchestration session issue")?;

        Ok(id)
    }
}
