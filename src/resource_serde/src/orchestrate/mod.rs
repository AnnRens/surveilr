use crate::persist::DbConn;
use anyhow::Context as AnyhowContext;
use orchestration_details::OrchestrationDetail;
use reqwest::Client;
use rusqlite::{functions::FunctionFlags, params, Transaction};
use serde_json::{json, Value};
use statements::{
    INS_ORCHESTRATION_SESSION_ENTRY_SQL, INS_ORCHESTRATION_SESSION_FINISH_SQL,
    INS_ORCHESTRATION_SESSION_STATE_SQL,
};
use std::{fmt::Display, fs::File, io::Read, path::Path};
use tracing::error;

mod orchestration_details;
mod statements;

#[derive(Debug)]
pub enum ScriptType {
    Stdin,
    LocalFile,
    Remote,
    S3,
}

#[derive(Debug)]
pub struct OrchestrationScript {
    pub content: String,
    pub script_type: ScriptType,
    pub url: String,
}

impl Display for OrchestrationScript {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.script_type {
            ScriptType::LocalFile => {
                f.write_fmt(format_args!("local script at path: {}", self.url))
            }
            ScriptType::Remote => f.write_fmt(format_args!("remote script at URL: {}", self.url)),
            ScriptType::Stdin => f.write_str("script piped in from stdin"),
            ScriptType::S3 => f.write_fmt(format_args!("s3 script at: {}", self.url)),
        }
    }
}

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
    pub save_script_content: bool,
}

pub fn declare_functions(
    tx: &Transaction,
    device_id: String,
    session_id: Option<String>,
) -> anyhow::Result<()> {
    tx.create_scalar_function("surveilr_device_id", 0, FunctionFlags::SQLITE_UTF8, move |ctx| {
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

async fn process_script(script: &str) -> anyhow::Result<OrchestrationScript> {
    if script.starts_with("http://") || script.starts_with("https://") {
        let response = Client::new()
            .get(script)
            .send()
            .await
            .context(format!("Failed to fetch script from URL: {}", script))?;
        let content = response.text().await.context(format!(
            "Failed to read script content from URL: {}",
            script
        ))?;
        Ok(OrchestrationScript {
            content,
            script_type: ScriptType::Remote,
            url: script.to_string(),
        })
    } else if Path::new(script).exists() {
        let mut file =
            File::open(script).context(format!("Failed to open local script file: {}", script))?;
        let mut content = String::new();
        file.read_to_string(&mut content).context(format!(
            "Failed to read script content from local file: {}",
            script
        ))?;
        Ok(OrchestrationScript {
            content,
            script_type: ScriptType::LocalFile,
            url: script.to_string(),
        })
    } else {
        Ok(OrchestrationScript {
            content: script.to_string(),
            script_type: ScriptType::Stdin,
            url: String::from("stdin"),
        })
    }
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

        declare_functions(
            &tx,
            orchestration_details.device_id.clone(),
            Some(orchestration_details.orchestration_session_id.clone()),
        )?;

        for script in &sql_scripts {
            let script = process_script(script).await?;
            let orchestration_session_entry_id: String = tx
                .query_row(
                    INS_ORCHESTRATION_SESSION_ENTRY_SQL,
                    params![
                        &orchestration_details.orchestration_session_id,
                        &script.url,
                        &None::<String>,
                        json!({"content": &script.content}).to_string()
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

            match tx.execute_batch(&script.content) {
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
                    eprintln!(
                        "Failed to execute script {} against RSSD. Error: {err}",
                        script
                    );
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
