use anyhow::{Context, Result};
use globwalk::glob;
use reqwest::Client;
use rusqlite::{params, Transaction};
use serde::{Deserialize, Serialize};
use std::fmt::{Debug, Display};
use std::fs::{canonicalize, metadata, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;

use super::execution_statements::ExecutionStatements;

#[derive(Debug, Serialize, Deserialize)]
pub enum ScriptType {
    LocalFile,
    Remote,
    RunnableLocal,
    RunnableRemote,
    Stdin,
    S3,
    Cmd,
}

impl Display for ScriptType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            ScriptType::LocalFile => f.write_str("local script"),
            ScriptType::Remote => f.write_str("remote script"),
            ScriptType::RunnableLocal => f.write_str("local executable script"),
            ScriptType::RunnableRemote => f.write_str("remote executable script"),
            ScriptType::S3 => f.write_str("s3 script"),
            ScriptType::Stdin => f.write_str("stdin script"),
            ScriptType::Cmd => f.write_str("--cmd argument sql"),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Script {
    pub content: String,
    pub script_type: ScriptType,
    pub url: String,
    pub error: Option<String>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub status_code: i32,
}

#[derive(Serialize, Deserialize)]
pub struct ExecutableScriptError {
    pub nature: String,
    pub command: String,
    #[serde(rename = "sql-supplier-spawn-result")]
    pub result: ExecutableScriptResult,
}

#[derive(Serialize, Deserialize)]
pub struct ExecutableScriptResult {
    pub code: i32,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
}

impl Debug for Script {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "Running a {} at {}, Error: {:?}, Status Code: {}",
            self.script_type, self.url, self.error, self.status_code
        ))
    }
}

impl Script {
    pub fn log_error(
        &self,
        tx: &Transaction,
        orchestration_session_id: &str,
        orchestration_session_entry_id: &str,
    ) -> anyhow::Result<ExecutableScriptError> {
        let url = match &self.script_type {
            ScriptType::LocalFile | ScriptType::RunnableLocal => {
                let full_path = canonicalize(&self.url)?;
                full_path.to_str().unwrap().to_string()
            }
            _ => self.url.to_string(),
        };

        let script_error = ExecutableScriptError {
            nature: self.script_type.to_string(),
            command: url,
            result: ExecutableScriptResult {
                code: self.status_code,
                stderr: self.stderr.clone(),
                stdout: self.stdout.clone(),
            },
        };

        let stmts = ExecutionStatements::new();
        let _ = stmts
            .execute_orchestration_session_exec_sql(
                tx,
                params![
                    self.script_type.to_string(),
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
                    self.stdout,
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

fn is_glob_pattern(script: &str) -> bool {
    script.contains('*')
}

async fn process_glob_pattern(pattern: &str) -> Result<Vec<Script>> {
    let mut scripts = vec![];

    for entry in glob(pattern)? {
        match entry {
            Ok(path) => {
                let script_path = path.into_path();
                let script_path = script_path.to_str().unwrap();
                match process_script(script_path).await {
                    Ok(script) => scripts.push(script),
                    Err(e) => scripts.push(Script {
                        content: String::new(),
                        script_type: ScriptType::LocalFile,
                        url: script_path.to_string(),
                        error: Some(format!("Error processing glob entry: {}", e)),
                        stdout: None,
                        stderr: None,
                        status_code: 1,
                    }),
                }
            }
            Err(e) => eprintln!("Error processing glob entry: {}", e),
        }
    }

    scripts.sort_by_key(|script| script.url.chars().filter(|&c| c == '/').count());

    Ok(scripts)
}

async fn process_script(script: &str) -> Result<Script> {
    if is_glob_pattern(script) {
        return Err(anyhow::anyhow!(
            "Glob pattern cannot be processed directly here"
        ));
    }

    if script.starts_with("http://") || script.starts_with("https://") {
        if script.ends_with(".sql") {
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
                content: content.clone(),
                script_type: ScriptType::Remote,
                url: script.to_string(),
                error: None,
                stdout: Some(content.clone()),
                stderr: None,
                status_code: 0,
            })
        } else {
            Err(anyhow::anyhow!(
                "Remote files with non-SQL extensions cannot be executed for safety reasons"
            ))
        }
    } else if Path::new(script).exists() {
        if script.ends_with(".sql") {
            let mut file = File::open(script)
                .context(format!("Failed to open local script file: {}", script))?;
            let mut content = String::new();
            file.read_to_string(&mut content).context(format!(
                "Failed to read script content from local file: {}",
                script
            ))?;
            Ok(Script {
                content: content.clone(),
                script_type: ScriptType::LocalFile,
                url: script.to_string(),
                error: None,
                stdout: Some(content.clone()),
                stderr: None,
                status_code: 0,
            })
        } else {
            let metadata = metadata(script).context(format!(
                "Failed to retrieve metadata for local script file: {}",
                script
            ))?;
            if metadata.permissions().readonly() {
                Err(anyhow::anyhow!(
                    "The file {} is not executable. Cannot run.",
                    script
                ))
            } else {
                let output = Command::new(script)
                    .output()
                    .context(format!("Failed to execute local script: {}", script))?;

                let stdout = String::from_utf8(output.stdout)
                    .context("Failed to convert stdout to a valid UTF-8 string")?;
                let stderr = String::from_utf8(output.stderr)
                    .context("Failed to convert stderr to a valid UTF-8 string")?;

                Ok(Script {
                    content: stdout.clone(),
                    script_type: ScriptType::RunnableLocal,
                    url: script.to_string(),
                    error: if output.status.success() {
                        None
                    } else {
                        Some(stderr.clone())
                    },
                    stdout: Some(stdout),
                    stderr: Some(stderr),
                    status_code: output.status.code().unwrap_or(1),
                })
            }
        }
    } else if script.starts_with("s3") {
        Ok(Script {
            content: String::from(""),
            script_type: ScriptType::S3,
            url: script.to_string(),
            error: None,
            stdout: None,
            stderr: None,
            status_code: 0,
        })
    } else {
        Ok(Script {
            content: script.to_string(),
            script_type: ScriptType::Stdin,
            url: String::from("stdin"),
            error: None,
            stdout: Some(script.to_string()),
            stderr: None,
            status_code: 0,
        })
    }
}

pub async fn process_scripts(scripts: &[String]) -> Result<Vec<Script>> {
    let mut all_scripts = Vec::new();

    for script in scripts {
        if is_glob_pattern(script) {
            match process_glob_pattern(script).await {
                Ok(mut glob_scripts) => all_scripts.append(&mut glob_scripts),
                Err(e) => all_scripts.push(Script {
                    content: String::new(),
                    script_type: ScriptType::LocalFile,
                    url: script.to_string(),
                    error: Some(format!("Error processing glob pattern: {}", e)),
                    stdout: None,
                    stderr: None,
                    status_code: 1,
                }),
            }
        } else {
            match process_script(script).await {
                Ok(single_script) => all_scripts.push(single_script),
                Err(e) => all_scripts.push(Script {
                    content: String::new(),
                    script_type: ScriptType::Stdin,
                    url: script.to_string(),
                    error: Some(format!("Error processing script: {}", e)),
                    stdout: None,
                    stderr: None,
                    status_code: 1,
                }),
            }
        }
    }

    Ok(all_scripts)
}
