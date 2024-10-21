use rusqlite::{params, Connection};
use serde::Deserialize;
use serde_json::{json, Value};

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

        let summary: OrchestrationSummary = conn.query_row(
            "SELECT orchestration_session_id, device_name, orchestration_nature, start_time, end_time, duration_minutes, orchestration_arguments, diagnostics, additional_details 
            FROM orchestration_summary WHERE orchestration_session_id = ?1;",
            params![self.session_id],
            |row| Ok(OrchestrationSummary {
                orchestration_session_id: row.get(0)?,
                device_name: row.get(1)?,
                orchestration_nature: row.get(2)?,
                start_time: row.get(3)?,
                end_time: row.get(4).ok(),
                duration_minutes: row.get(5)?,
                orchestration_arguments: row.get(6).ok(),
                diagnostics: row.get(7).ok(),
                additional_details: row.get(8).ok(),
            }),
        )?;

        let mut diagnostics = json!({
            "orchestration_session_id": summary.orchestration_session_id,
            "device_name": summary.device_name,
            "orchestration_nature": summary.orchestration_nature,
            "start_time": summary.start_time,
            "end_time": summary.end_time,
            "duration_minutes": summary.duration_minutes,
            "orchestration_arguments": summary.orchestration_arguments,
            "diagnostics": summary.diagnostics,
            "additional_details": summary.additional_details,
        });

        let mut detailed_log = String::new();
        detailed_log.push_str(&format!(
            "Orchestration Session ID: {}\nDevice: {}\nNature of Orchestration: {}\nSession Start: {}\n",
            summary.orchestration_session_id, summary.device_name, summary.orchestration_nature, summary.start_time
        ));

        if let Some(end_time) = &summary.end_time {
            detailed_log.push_str(&format!(
                "Session End: {}\nDuration: {:.2} minutes\n",
                end_time, summary.duration_minutes
            ));
        } else {
            detailed_log.push_str("Session is still ongoing.\n");
        }

        if let Some(arguments) = &summary.orchestration_arguments {
            detailed_log.push_str(&format!("Orchestration Arguments: {}\n", arguments));
        }

        if let Some(diagnostics) = &summary.diagnostics {
            detailed_log.push_str(&format!("Diagnostics: {}\n", diagnostics));
        }

        if let Some(details) = &summary.additional_details {
            detailed_log.push_str(&format!("Additional Details: {}\n", details));
        }

        let mut stmt = conn.prepare(
            "SELECT issue_type, issue_message, error_state, next_state, transition_time, remediation 
            FROM orchestration_errors WHERE orchestration_session_id = ?1;",
        )?;
        let error_rows = stmt.query_map(params![self.session_id], |row| {
            Ok(OrchestrationError {
                issue_type: row.get(0)?,
                issue_message: row.get(1)?,
                error_state: row.get(2)?,
                next_state: row.get(3)?,
                transition_time: row.get(4)?,
                remediation: row.get(5).ok(),
            })
        })?;

        let mut error_details = String::new();
        for error in error_rows {
            let err = error?;
            error_details.push_str(&format!(
                "\nError Type: {}\nError Message: {}\nError State: {}\nNext State: {}\nOccurred at: {}\n",
                err.issue_type, err.issue_message, err.error_state, err.next_state, err.transition_time
            ));

            if let Some(remediation) = err.remediation {
                error_details.push_str(&format!("Suggested Remediation: {}\n", remediation));
            }
        }
        if !error_details.is_empty() {
            detailed_log.push_str("\nErrors Detected During Orchestration:\n");
            detailed_log.push_str(&error_details);
        }

        let mut stmt = conn.prepare(
            "SELECT exec_nature, namespace, command, status_description, error_message, start_state, end_state, transition_time 
            FROM orchestration_execution_log WHERE orchestration_session_id = ?1 ORDER BY transition_time;",
        )?;
        let exec_log_rows = stmt.query_map(params![self.session_id], |row| {
            Ok(ExecutionLog {
                exec_nature: row.get(0)?,
                namespace: row.get(1)?,
                command: row.get(2)?,
                status_description: row.get(3)?,
                error_message: row.get(4).ok(),
                start_state: row.get(5)?,
                end_state: row.get(6)?,
                transition_time: row.get(7)?,
            })
        })?;

        let mut execution_logs: Vec<Value> = Vec::new();
        detailed_log.push_str("\nExecution Log Details:\n");
        for log in exec_log_rows {
            let log = log?;

            execution_logs.push(json!({
                "exec_nature": log.exec_nature,
                "namespace": log.namespace,
                "command": log.command,
                "status_description": log.status_description,
                "error_message": log.error_message,
                "start_state": log.start_state,
                "end_state": log.end_state,
                "transition_time": log.transition_time,
            }));

            detailed_log.push_str(&format!(
                "\nNature: {}\nNamespace: {}\nCommand: {}\nStatus: {}\nFrom State: {}\nTo State: {}\nTransition Time: {}\n",
                log.exec_nature, log.namespace.unwrap_or_else(|| "N/A".to_string()), log.command, log.status_description,
                log.start_state.unwrap_or_else(|| "N/A".to_string()), log.end_state.unwrap_or_else(|| "N/A".to_string()), log.transition_time.unwrap_or_else(|| "N/A".to_string())
            ));

            if let Some(error) = log.error_message {
                detailed_log.push_str(&format!("Error Message: {}\n", error));
            }
        }
        diagnostics["execution_logs"] = json!(execution_logs);

        let mut stmt = conn.prepare(
            "SELECT execution_result, script_duration_minutes, error_message, script_details 
            FROM orchestration_script_summary WHERE orchestration_session_id = ?1;",
        )?;
        let script_summary_rows = stmt.query_map(params![self.session_id], |row| {
            Ok(ScriptSummary {
                execution_result: row.get(0)?,
                script_duration_minutes: row.get(1)?,
                error_message: row.get(2).ok(),
                script_details: row.get(3).ok(),
            })
        })?;

        let mut script_summaries: Vec<Value> = Vec::new();
        detailed_log.push_str("\nScript Summary Details:\n");
        for summary in script_summary_rows {
            let summary = summary?;

            script_summaries.push(json!({
                "execution_result": summary.execution_result,
                "script_duration_minutes": summary.script_duration_minutes,
                "error_message": summary.error_message,
                "script_details": summary.script_details,
            }));

            detailed_log.push_str(&format!(
                "\nResult: {}\nDuration: {:.2} minutes\n",
                summary.execution_result, summary.script_duration_minutes
            ));

            if let Some(error) = summary.error_message {
                detailed_log.push_str(&format!("Error Message: {}\n", error));
            }

            if let Some(details) = summary.script_details {
                detailed_log.push_str(&format!("Script Details: {}\n", details));
            }
        }
        diagnostics["script_summaries"] = json!(script_summaries);

        let diagnostics_json_str = serde_json::to_string_pretty(&diagnostics)?;
        conn.execute(
            "UPDATE orchestration_session SET diagnostics_json = ?1 WHERE orchestration_session_id = ?2;",
            params![diagnostics_json_str, self.session_id],
        )?;
        conn.execute(
            "UPDATE orchestration_session SET diagnostics_md = ?1 WHERE orchestration_session_id = ?2;",
            params![&detailed_log, self.session_id],
        )?;

        // add detailed_log to diagnostics_md
        println!("{}", detailed_log);

        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct OrchestrationSummary {
    orchestration_session_id: String,
    device_name: String,
    orchestration_nature: String,
    start_time: String,
    end_time: Option<String>,
    duration_minutes: f64,
    orchestration_arguments: Option<String>,
    diagnostics: Option<String>,
    additional_details: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ExecutionLog {
    exec_nature: String,
    namespace: Option<String>,
    command: String,
    status_description: String,
    error_message: Option<String>,
    start_state: Option<String>,
    end_state: Option<String>,
    transition_time: Option<String>,
}

/// Represents a summary of a script executed during an orchestration session.
#[derive(Debug, Deserialize)]
struct ScriptSummary {
    pub execution_result: String,
    pub script_duration_minutes: f64,
    pub error_message: Option<String>,
    pub script_details: Option<String>,
}

/// Represents an error that occurred during an orchestration session.
#[derive(Debug, Deserialize)]
struct OrchestrationError {
    pub issue_type: String,
    pub issue_message: String,
    pub error_state: String,
    pub next_state: String,
    pub transition_time: String,
    pub remediation: Option<String>,
}
