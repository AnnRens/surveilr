#![allow(dead_code)]
use std::{collections::HashMap, fmt::Display};

use anyhow::Context;
use common::internal_dependencies_versions;
use rusqlite::{params, OptionalExtension, Transaction};
use serde_json::Value;

use crate::ingest::shared;

use super::{
    functions::declare_functions, InsertableOrchestrableData, OrchestrationNature,
    DEIDENTIFICATION, NOTEBOOK, TRANSFORM_CSV, TRANSFORM_HTML, TRANSFORM_XML, VERIFICATION,
};

#[derive(Debug, Default)]
pub struct OrchestrationDetail {
    pub device_id: String,
    pub orchestration_nature_id: String,
    pub nature: OrchestrationNature,
    pub args: Value,
    pub version: String,
    pub session_id: String,
    pub session_entry_id: String,
    pub orchestration_session_id: String,
    // A list representing scripts that were passed for orchestration. The key is the URL of the script
    pub orchestrated_items: HashMap<String, OrchestratedItem>,
}

impl OrchestrationDetail {
    pub fn new(
        tx: &Transaction,
        nature: &OrchestrationNature,
        _state_db_fs_path: &str,
        args: Value,
    ) -> anyhow::Result<Self> {
        let (device_id, _) =
            shared::upsert_device(tx, "orchestrate").with_context(|| "insert device_id")?;
        let (mut version, _) = internal_dependencies_versions();
        version.push_str(&format!("\nsurveilr: {}", env!("CARGO_PKG_VERSION")));

        declare_functions(tx, device_id.clone(), None)?;

        let orchestration_nature_id: String = {
            let (nature_id, nature): (String, &str) = match &nature {
                OrchestrationNature::Deidentification => (nature.to_string(), DEIDENTIFICATION),
                OrchestrationNature::TransformCsv => (nature.to_string(), TRANSFORM_CSV),
                OrchestrationNature::TransformHtml => (nature.to_string(), TRANSFORM_HTML),
                OrchestrationNature::TransformXml => (nature.to_string(), TRANSFORM_XML),
                OrchestrationNature::VandV => (nature.to_string(), VERIFICATION),
                OrchestrationNature::Notebook => (nature.to_string(), NOTEBOOK),
            };

            let orchestration_nature_id = tx.query_row(
                "SELECT orchestration_nature_id FROM orchestration_nature WHERE orchestration_nature_id = ?",
                params![nature_id],
                |row| row.get(0),
            ).optional()?
            .unwrap_or_else(|| {
                tx.execute(
                    "INSERT INTO orchestration_nature (orchestration_nature_id, nature) VALUES (?, ?)",
                    params![nature_id, nature]
                ).unwrap();
                nature_id.to_string()
            });

            tx.query_row(
                "SELECT surveilr_ensure_orchestration_nature(?, ?, ?);",
                params![nature_id, nature, &orchestration_nature_id],
                |row| row.get(0),
            )
            .unwrap()
        };

        let orchestration_session_id: String = tx
            .query_row(
                "INSERT INTO orchestration_session (
                orchestration_session_id, 
                device_id, 
                orchestration_nature_id, 
                version, 
                orch_started_at, 
                elaboration, 
                args_json, 
                diagnostics_json, 
                diagnostics_md
            ) VALUES (
                ulid(), 
                ?, 
                ?, 
                ?, 
                CURRENT_TIMESTAMP, 
                ?, 
                ?, 
                ?, 
                ?
            ) RETURNING orchestration_session_id;",
                params![
                    &device_id,
                    &orchestration_nature_id,
                    &version,
                    &None::<String>,
                    &args.to_string(),
                    &None::<String>,
                    &None::<String>
                ],
                |row| row.get(0),
            )
            .with_context(|| "[orchestrate]: starting orchestration session")
            .unwrap();

        let orch = OrchestrationDetail {
            version: version.to_string(),
            device_id,
            orchestration_nature_id,
            nature: nature.clone(),
            args,
            orchestration_session_id,
            ..Default::default()
        };

        Ok(orch)
    }
}

impl InsertableOrchestrableData for OrchestrationDetail {
    fn insert(
        &self,
        tx: &Transaction,
        _args: Option<(String, String, String)>,
    ) -> anyhow::Result<String> {
        for (source, data) in &self.orchestrated_items {
            data.insert(
                tx,
                Some((
                    self.orchestration_session_id.clone(),
                    source.to_string(),
                    String::from(""),
                )),
            )?;
        }
        Ok(String::from(""))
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

        let orchestration_session_entry_id: String = tx
            .query_row(
                "INSERT INTO orchestration_session_entry (
                        orchestration_session_entry_id, 
                        session_id, 
                        ingest_src, 
                        ingest_table_name, 
                        elaboration
                    ) VALUES (
                        ulid(), 
                        ?, 
                        ?, 
                        ?, 
                        ?
                    ) RETURNING orchestration_session_entry_id;",
                params![
                    &orchestration_session_id,
                    &source,
                    &None::<String>,
                    &None::<String>
                ],
                |row| row.get(0),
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
    pub transition_result: Option<Value>,
    pub transition_reason: Option<String>,
    pub transitioned_at: Option<String>,
    pub elaboration: Option<Value>,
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
        let orchestration_session_state_id: String = tx
            .query_row(
                "INSERT INTO orchestration_session_state (
                                orchestration_session_state_id, 
                                session_id, 
                                session_entry_id, 
                                from_state, 
                                to_state, 
                                transition_result, 
                                transition_reason, 
                                transitioned_at, 
                                elaboration
                            ) VALUES (
                                ulid(), 
                                ?, 
                                ?, 
                                ?, 
                                ?, 
                                ?, 
                                ?, 
                                CURRENT_TIMESTAMP, 
                                ?
                            ) RETURNING orchestration_session_state_id;",
                params![
                    &orchestration_session_id,
                    &orchestration_session_entry_id,
                    &self.from_state,
                    &self.to_state,
                    transition_result,
                    &self.transition_reason,
                    self.elaboration.clone().map(|e| e.to_string())
                ],
                |row| row.get(0),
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
    pub elaboration: Option<Value>,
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

        let id: String = tx
            .query_row(
                "INSERT INTO orchestration_session_exec (
                        orchestration_session_exec_id, 
                        exec_nature, 
                        session_id, 
                        session_entry_id, 
                        parent_exec_id, 
                        namespace, 
                        exec_identity, 
                        exec_code, 
                        exec_status,
                        input_text, 
                        exec_error_text, 
                        output_text, 
                        output_nature, 
                        narrative_md, 
                        elaboration
                    ) VALUES (
                        ulid(), 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?, 
                        ?,
                        ?
                    ) RETURNING orchestration_session_exec_id;",
                params![
                    &self.exec_nature.to_string(),
                    &orchestration_session_id,
                    &orchestration_session_entry_id,
                    &None::<String>,
                    &self.namespace,
                    &self.exec_identity,
                    &self.exec_code,
                    &self.exec_status,
                    &self.input_text,
                    &self.exec_error_text,
                    &self.output_text,
                    &self.output_nature,
                    &None::<String>,
                    self.elaboration.clone().map(|e| e.to_string())
                ],
                |row| row.get(0),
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

        let id: String = tx
            .query_row(
                "INSERT INTO orchestration_session_issue (
                    orchestration_session_issue_id, 
                    session_id, 
                    session_entry_id, 
                    issue_type, 
                    issue_message, 
                    issue_row, 
                    issue_column, 
                    invalid_value, 
                    remediation, 
                    elaboration
                ) VALUES (
                    ulid(), 
                    ?, 
                    ?, 
                    ?, 
                    ?, 
                    ?, 
                    ?, 
                    ?, 
                    ?, 
                    ?
                ) RETURNING orchestration_session_issue_id;",
                params![
                    &orchestration_session_id,
                    &orchestration_session_entry_id,
                    &self.issue_type,
                    &self.issue_message,
                    &self.issue_row,
                    &self.issue_column,
                    &self.invalid_value,
                    &self.remediation,
                    &None::<String>
                ],
                |row| row.get(0),
            )
            .with_context(|| "[orchestrate]: creating the orchestration session issue")?;

        Ok(id)
    }
}
