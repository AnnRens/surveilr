use rusqlite::{params, Connection};
use serde_json::Value;

#[derive(Debug)]
pub struct SurveilrExecutionDiagnostic {
    pub session_id: String,
    pub state_db_fs_path: String,
}

impl SurveilrExecutionDiagnostic {
    pub fn new(state_db_fs_path: &str, id: Option<String>) -> anyhow::Result<Self> {
        let session_id = match id {
            Some(id) => id,
            None => {
                let conn = Connection::open(state_db_fs_path)?;
                conn.query_row(
                    "SELECT orchestration_session_id FROM orchestration_session ORDER BY orch_started_at DESC LIMIT 1;",
                    params![],
                    |row| row.get(0),
                )?
            }
        };

        Ok(SurveilrExecutionDiagnostic {
            session_id,
            state_db_fs_path: state_db_fs_path.to_string(),
        })
    }

    pub fn diagnose(&self) -> anyhow::Result<()> {
        let conn = Connection::open(&self.state_db_fs_path)?;
        
        let summary: Value = conn.query_row(
            "SELECT json_object(
                'orchestration_session_id', orchestration_session_id,
                'device_name', device_name,
                'orchestration_nature', orchestration_nature,
                'start_time', start_time,
                'end_time', end_time,
                'duration_minutes', duration_minutes,
                'orchestration_arguments', orchestration_arguments,
                'diagnostics', diagnostics,
                'additional_details', additional_details
            ) FROM orchestration_summary WHERE orchestration_session_id = ?1;",
            params![self.session_id],
            |row| row.get(0),
        )?;
        println!("Orchestration Summary:\n{}", serde_json::to_string_pretty(&summary)?);

        let mut stmt = conn.prepare(
            "SELECT json_object(
                'issue_type', issue_type,
                'issue_message', issue_message,
                'script_url', script_url,
                'error_state', error_state,
                'next_state', next_state,
                'transition_time', transition_time,
                'remediation', remediation
            ) FROM orchestration_errors WHERE orchestration_session_id = ?1;",
        )?;
        let error_rows = stmt.query_map(params![self.session_id], |row| row.get::<_, Value>(0))?;
        println!("Orchestration Errors:");
        for error in error_rows {
            println!("{}", serde_json::to_string_pretty(&error?)?);
        }

        let mut stmt = conn.prepare(
            "SELECT json_object(
                'exec_nature', exec_nature,
                'namespace', namespace,
                'command', command,
                'status_description', status_description,
                'error_message', error_message,
                'start_state', start_state,
                'end_state', end_state,
                'transition_time', transition_time
            ) FROM orchestration_execution_log WHERE orchestration_session_id = ?1;",
        )?;
        let exec_log_rows = stmt.query_map(params![self.session_id], |row| row.get::<_, Value>(0))?;
        println!("Execution Log:");
        for log in exec_log_rows {
            println!("{}", serde_json::to_string_pretty(&log?)?);
        }

        let mut stmt = conn.prepare(
            "SELECT json_object(
                'script_url', script_url,
                'execution_result', execution_result,
                'script_duration_minutes', script_duration_minutes,
                'error_message', error_message,
                'script_details', script_details
            ) FROM orchestration_script_summary WHERE orchestration_session_id = ?1;",
        )?;
        let script_summary_rows = stmt.query_map(params![self.session_id], |row| row.get::<_, Value>(0))?;
        println!("Script Summary:");
        for summary in script_summary_rows {
            println!("{}", serde_json::to_string_pretty(&summary?)?);
        }

        Ok(())
    }
}
