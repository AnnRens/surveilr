use anyhow::{Context, Result};
use globwalk::glob;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fmt::{Debug, Display};
use std::fs::{metadata, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Serialize, Deserialize)]
pub enum ScriptType {
    LocalFile,
    Remote,
    RunnableLocal,
    RunnableRemote,
    Stdin,
    S3,
    // denotes some sql that was passed through the `--cmd` argumument. This must be run first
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
}

impl Debug for Script {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!(
            "Running a {} at {}",
            self.script_type, self.url
        ))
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
                let script = process_script(script_path).await?;
                scripts.push(script);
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
                content,
                script_type: ScriptType::Remote,
                url: script.to_string(),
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
                content,
                script_type: ScriptType::LocalFile,
                url: script.to_string(),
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
                Ok(Script {
                    content: stdout,
                    script_type: ScriptType::RunnableLocal,
                    url: script.to_string(),
                })
            }
        }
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

pub async fn process_scripts(scripts: &[String]) -> Result<Vec<Script>> {
    let mut all_scripts = Vec::new();

    for script in scripts {
        if is_glob_pattern(script) {
            let mut glob_scripts = process_glob_pattern(script).await?;
            all_scripts.append(&mut glob_scripts);
        } else {
            let single_script = process_script(script).await?;
            all_scripts.push(single_script);
        }
    }

    Ok(all_scripts)
}
