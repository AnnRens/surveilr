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
pub enum ScriptSupplierSource {
    StaticLocalFsFile,
    StaticRemoteUrl,
    StaticStdin,
    StaticCmd,
    SpawnableLocal,
    SpawnableRemoteUrl,
    StaticRecursiveSql,
    SpawnableRecursiveSql,
    RecursiveSqlResult
}

impl Display for ScriptSupplierSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            ScriptSupplierSource::StaticLocalFsFile => f.write_str("static local file"),
            ScriptSupplierSource::StaticRemoteUrl => f.write_str("static remote url"),
            ScriptSupplierSource::SpawnableLocal => f.write_str("spawnable local script"),
            ScriptSupplierSource::SpawnableRemoteUrl => f.write_str("spawnable remote url"),
            ScriptSupplierSource::StaticStdin => f.write_str("static stdin script"),
            ScriptSupplierSource::StaticCmd => f.write_str("--cmd argument sql"),
            ScriptSupplierSource::StaticRecursiveSql => f.write_str("recursive static SQL"),
            ScriptSupplierSource::SpawnableRecursiveSql => f.write_str("recursive spawnable SQL"),
            ScriptSupplierSource::RecursiveSqlResult => f.write_str("recursive SQL result"),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Script {
    pub content: String,
    pub source: ScriptSupplierSource,
    pub url: String,
    pub error: Option<String>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
    pub status_code: i32,
    pub raw: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ExecutableScriptError {
    pub nature: String,
    pub command: String,
    #[serde(rename = "sql-supplier-spawn-result")]
    pub result: ExecutableScriptResult,
    pub session_id: String,
    pub shebang: Option<String>,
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
            self.source, self.url, self.error, self.status_code
        ))
    }
}

impl Script {
    pub fn extract_shebang(&self) -> Option<String> {
        match &self.raw {
            Some(raw) => {
                if let Some(first_line) = raw.lines().next() {
                    if first_line.starts_with("#!") {
                        Some(first_line.to_string())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            None => None,
        }
    }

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

    pub fn is_recursive(&self) -> bool {
        matches!(
            self.source,
            ScriptSupplierSource::SpawnableRecursiveSql | ScriptSupplierSource::StaticRecursiveSql
        )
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
                let full_path = canonicalize(script_path)?;
                let url = full_path.to_str().unwrap().to_string();

                match process_script(script_path).await {
                    Ok(script) => scripts.push(script),
                    Err(e) => scripts.push(Script {
                        content: String::new(),
                        source: ScriptSupplierSource::StaticLocalFsFile,
                        url,
                        error: Some(format!("Error processing glob entry: {}", e)),
                        stdout: None,
                        stderr: None,
                        status_code: 1,
                        raw: None,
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
                source: ScriptSupplierSource::StaticRemoteUrl,
                url: script.to_string(),
                error: None,
                stdout: Some(content.clone()),
                stderr: None,
                status_code: 0,
                raw: None,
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
                source: ScriptSupplierSource::StaticLocalFsFile,
                url: {
                    let full_path = canonicalize(script)?;
                    full_path.to_str().unwrap().to_string()
                },
                error: None,
                stdout: Some(content.clone()),
                stderr: None,
                status_code: 0,
                raw: None,
            })
        } else if script.ends_with(".sqlr") {
            let mut file = File::open(script)
                .context(format!("Failed to open local script file: {}", script))?;
            let mut content = String::new();
            file.read_to_string(&mut content).context(format!(
                "Failed to read script content from local file: {}",
                script
            ))?;
            Ok(Script {
                content: content.clone(),
                source: ScriptSupplierSource::StaticRecursiveSql,
                url: {
                    let full_path = canonicalize(script)?;
                    full_path.to_str().unwrap().to_string()
                },
                error: None,
                stdout: Some(content.clone()),
                stderr: None,
                status_code: 0,
                raw: None,
            })
        } else {
            let mut file = File::open(script)
                .context(format!("Failed to open local script file: {}", script))?;
            let mut raw_content = String::new();
            file.read_to_string(&mut raw_content).context(format!(
                "Failed to read script content from local file: {}",
                script
            ))?;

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
                    source: if script.contains(".sqlr.") {
                        ScriptSupplierSource::SpawnableRecursiveSql
                    } else {
                        ScriptSupplierSource::SpawnableLocal
                    },
                    url: {
                        let full_path = canonicalize(script)?;
                        full_path.to_str().unwrap().to_string()
                    },
                    error: if output.status.success() {
                        None
                    } else {
                        Some(stderr.clone())
                    },
                    stdout: Some(stdout),
                    stderr: Some(stderr),
                    status_code: {
                        let code = output.status.code();
                        code.unwrap_or(1)
                    },
                    raw: Some(raw_content),
                })
            }
        }
    } else {
        Ok(Script {
            content: script.to_string(),
            source: ScriptSupplierSource::StaticStdin,
            url: String::from("stdin"),
            error: None,
            stdout: Some(script.to_string()),
            stderr: None,
            status_code: 0,
            raw: None,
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
                    source: ScriptSupplierSource::StaticLocalFsFile,
                    url: {
                        let full_path = canonicalize(script)?;
                        full_path.to_str().unwrap().to_string()
                    },
                    error: Some(format!("Error processing glob pattern: {}", e)),
                    stdout: None,
                    stderr: None,
                    status_code: 1,
                    raw: None,
                }),
            }
        } else {
            match process_script(script).await {
                Ok(single_script) => all_scripts.push(single_script),
                Err(e) => all_scripts.push(Script {
                    content: String::new(),
                    source: ScriptSupplierSource::StaticStdin,
                    url: script.to_string(),
                    error: Some(format!("Error processing script: {}", e)),
                    stdout: None,
                    stderr: None,
                    status_code: 1,
                    raw: None,
                }),
            }
        }
    }

    Ok(all_scripts)
}
