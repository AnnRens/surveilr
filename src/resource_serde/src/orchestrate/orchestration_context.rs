use anyhow::Context;
use rusqlite::{Connection, Statement};

use crate::orchestrate::statements::{
    INS_ORCHESTRATION_SESSION_ENTRY_SQL, INS_ORCHESTRATION_SESSION_EXEC_SQL,
    INS_ORCHESTRATION_SESSION_ISSUE_SQL, INS_ORCHESTRATION_SESSION_SQL,
    INS_ORCHESTRATION_SESSION_STATE_SQL,
};

#[derive(Debug)]
pub struct OrchestrationContext<'a> {
    pub orchestration_nature_id: String,
    orch_session_stmt: Statement<'a>,
    orch_session_entry_stmt: Statement<'a>,
    orch_session_state_stmt: Statement<'a>,
    orch_session_exec_stmt: Statement<'a>,
    orch_session_issue_stmt: Statement<'a>,
}

impl<'a> OrchestrationContext<'a> {
    pub fn new(
        conn: &'a Connection,
        orchestration_nature_id: &str,
        db_fs_path: &str,
    ) -> anyhow::Result<OrchestrationContext<'a>> {
        let orch_session_stmt = conn
            .prepare(INS_ORCHESTRATION_SESSION_SQL)
            .with_context(|| {
                format!(
                    "[OrchestrationContext::new] unable to create `orch_session_stmt` SQL {} in {}",
                    INS_ORCHESTRATION_SESSION_SQL, db_fs_path
                )
            })?;

        let orch_session_entry_stmt = conn
            .prepare(INS_ORCHESTRATION_SESSION_ENTRY_SQL)
            .with_context(|| {
                format!(
                    "[OrchestrationContext::new] unable to create `orch_session_entry_stmt` SQL {} in {}",
                    INS_ORCHESTRATION_SESSION_ENTRY_SQL, db_fs_path
                )
            })?;

        let orch_session_state_stmt = conn
            .prepare(INS_ORCHESTRATION_SESSION_STATE_SQL)
            .with_context(|| {
                format!(
                    "[OrchestrationContext::new] unable to create `orch_session_state_stmt` SQL {} in {}",
                    INS_ORCHESTRATION_SESSION_STATE_SQL, db_fs_path
                )
            })?;

        let orch_session_exec_stmt = conn
            .prepare(INS_ORCHESTRATION_SESSION_EXEC_SQL)
            .with_context(|| {
                format!(
                    "[OrchestrationContext::new] unable to create `orch_session_exec_stmt` SQL {} in {}",
                    INS_ORCHESTRATION_SESSION_EXEC_SQL, db_fs_path
                )
            })?;

        let orch_session_issue_stmt = conn
            .prepare(INS_ORCHESTRATION_SESSION_ISSUE_SQL)
            .with_context(|| {
                format!(
                    "[OrchestrationContext::new] unable to create `orch_session_issue_stmt` SQL {} in {}",
                    INS_ORCHESTRATION_SESSION_ISSUE_SQL, db_fs_path
                )
            })?;

        Ok(OrchestrationContext {
            orchestration_nature_id: orchestration_nature_id.to_string(),
            orch_session_stmt,
            orch_session_entry_stmt,
            orch_session_state_stmt,
            orch_session_exec_stmt,
            orch_session_issue_stmt,
        })
    }
}
