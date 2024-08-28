use std::{fmt::Display, fs::File, io::Read, path::Path};

use anyhow::Context;
use reqwest::Client;
use rusqlite::{params, Transaction};
use serde_json::json;

/// This is a type of orchestration by passing scripts to `surveilr`
#[derive(Debug)]
pub struct ScriptOrchestration {
    pub scripts: Vec<Script>,
    pub save_script_content: bool,
}

#[derive(Debug)]
pub struct Script {
    pub content: String,
    pub script_type: ScriptType,
    pub url: String,
}

#[derive(Debug)]
pub enum ScriptType {
    Stdin,
    LocalFile,
    Remote,
    S3,
}

impl Display for Script {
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

impl ScriptOrchestration {
    pub async fn new(scripts: &Vec<String>, save_script_content: bool) -> anyhow::Result<Self> {
        let mut processed_scripts = Vec::new();
        for script in scripts {
            processed_scripts.push(Self::process_script(script).await?);
        }

        Ok(ScriptOrchestration {
            scripts: processed_scripts,
            save_script_content,
        })
    }

    pub fn turn_off_script_saving(&mut self) {
        self.save_script_content = false
    }

    pub fn orchestrate(
        &self,
        tx: &Transaction,
        orchestration_session_id: &str,
    ) -> anyhow::Result<()> {
        for script in &self.scripts {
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
                        orchestration_session_id,
                        &script.url,
                        None::<String>,
                        json!({"content": &script.content}).to_string()
                    ],
                    |row| row.get(0),
                )
                .with_context(|| "[orchestrate]: creating the orchestration session entry")?;

            let _: String = tx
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
                        orchestration_session_id,
                        &orchestration_session_entry_id,
                        "surveilr_orchestration_init",
                        "surveilr_orch_progress",
                        None::<String>,
                        None::<String>,
                        None::<String>
                    ],
                    |row| row.get(0),
                )
                .with_context(|| "[orchestrate]: creating the orchestration session state")?;

            let mut stmt = tx.prepare(&script.content)?;
            match stmt.execute([]) {
                Ok(_) => {
                    let _: String = tx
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
                                orchestration_session_id,
                                &orchestration_session_entry_id,
                                "surveilr_orchestration_init",
                                "surveilr_orch_completed",
                                None::<String>,
                                None::<String>,
                                None::<String>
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
                        script.url
                    );
                }
            };
        }
        Ok(())
    }

    async fn process_script(script: &str) -> anyhow::Result<Script> {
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
            Ok(Script {
                content,
                script_type: ScriptType::Remote,
                url: script.to_string(),
            })
        } else if Path::new(script).exists() {
            let mut file = File::open(script)
                .context(format!("Failed to open local script file: {}", script))?;
            let mut content = String::new();
            file.read_to_string(&mut content).context(format!(
                "Failed to read script content from local file: {}",
                script
            ))?;
            Ok(Script {
                content,
                script_type: ScriptType::LocalFile,
                url: script.to_string(),
            })
        } else if script.starts_with("s3") {
            Ok(Script {
                content: String::from(""),
                script_type: ScriptType::S3,
                url: script.to_string(),
            })
        } else {
            Ok(Script {
                content: script.to_string(),
                script_type: ScriptType::Stdin,
                url: String::from("stdin"),
            })
        }
    }
}
