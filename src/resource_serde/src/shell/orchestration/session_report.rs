use anyhow::anyhow;
use common::format::as_ascii_table;
use rusqlite::{Connection, ToSql};

use super::OrchestrationNature;

#[derive(Debug)]
pub struct SessionReport {
    pub state_db_fs_path: String,
    pub nature: Option<OrchestrationNature>,
}

#[derive(Debug)]
pub struct OrchestrationSessionReport {
    orchestration_session_id: String,
    orchestration_nature_id: String,
    orch_started_at: String,
    orch_finished_at: Option<String>,
    version: String,
}

impl OrchestrationSessionReport {
    fn as_row(&self) -> Vec<String> {
        vec![
            self.orchestration_session_id.clone(),
            self.orchestration_nature_id.clone(),
            self.orch_started_at.clone(),
            self.orch_finished_at
                .clone()
                .unwrap_or_else(|| "NULL".to_string()),
            self.version.clone(),
        ]
    }
}

impl SessionReport {
    pub fn new(state_db_fs_path: &str, nature: Option<OrchestrationNature>) -> Self {
        SessionReport {
            state_db_fs_path: state_db_fs_path.to_string(),
            nature,
        }
    }

    pub fn fetch_orchestration_sessions(&self) -> anyhow::Result<Vec<OrchestrationSessionReport>> {
        let conn = Connection::open(&self.state_db_fs_path)?;

        let base_query = "SELECT
                orchestration_session_id,
                orchestration_nature_id,
                orch_started_at,
                orch_finished_at,
                version
            FROM
                orchestration_session";

        let query = if self.nature.is_some() {
            format!("{base_query} WHERE orchestration_nature_id = ? ORDER BY orch_started_at DESC")
        } else {
            format!("{base_query} ORDER BY orch_started_at DESC")
        };

        let mut stmt = conn.prepare(&query)?;

        let params = match &self.nature {
            Some(n) => vec![n.to_string()],
            None => vec![],
        };
        let params: Vec<&dyn ToSql> = params.iter().map(|s| s as &dyn ToSql).collect();

        let sessions = stmt
            .query_map(&params[..], |row| {
                Ok(OrchestrationSessionReport {
                    orchestration_session_id: row.get(0)?,
                    orchestration_nature_id: row.get(1)?,
                    orch_started_at: row.get(2)?,
                    orch_finished_at: row.get(3)?,
                    version: row.get(4)?,
                })
            })?
            .map(|result| result.map_err(|e| anyhow!(e)))
            .collect::<anyhow::Result<Vec<_>>>()?;

        Ok(sessions)
    }

    pub fn display_orchestration_sessions(&self, sessions: Vec<OrchestrationSessionReport>) {
        let headers = vec![
            "Session ID",
            "Nature ID",
            "Started At",
            "Finished At",
            "Version",
        ];

        let rows = sessions.iter().map(|session| session.as_row());

        let table = as_ascii_table(headers, rows);
        println!("{table}");
    }
}
