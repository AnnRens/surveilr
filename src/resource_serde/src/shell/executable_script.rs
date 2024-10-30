use anyhow::Context;
use rusqlite::{params, Transaction};

use crate::script::{ExecutableScriptError, ExecutableScriptResult, Script};

use super::ExecutionStatements;

impl Script {
    pub fn log_error(
        &self,
        tx: &Transaction,
        orchestration_session_id: &str,
        orchestration_session_entry_id: &str,
        issue: Option<ExecutableScriptError>,
    ) -> anyhow::Result<ExecutableScriptError> {
        let script_error = match issue {
            Some(issue) => issue,
            None => ExecutableScriptError {
                nature: self.source.to_string(),
                command: self.url.to_string(),
                session_id: orchestration_session_id.to_string(),
                shebang: self.extract_shebang(),
                result: ExecutableScriptResult {
                    code: self.status_code,
                    stderr: self.stderr.clone(),
                    stdout: self.stdout.clone(),
                },
            },
        };

        let stmts = ExecutionStatements::new();
        let _ = stmts
            .execute_orchestration_session_exec_sql(
                tx,
                params![
                    self.source.to_string(),
                    orchestration_session_id,
                    orchestration_session_entry_id,
                    &None::<String>,
                    &None::<String>,
                    &None::<String>,
                    &self.status_code,
                    if self.status_code == 0 {
                        "success"
                    } else {
                        "failure"
                    },
                    self.raw,
                    self.error,
                    self.stderr,
                    &None::<String>,
                    &None::<String>,
                    serde_json::to_string_pretty(&script_error)?
                ],
            )
            .context("[shell]: adding entry to orchestration_exec")?;
        Ok(script_error)
    }
}
