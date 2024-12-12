use anyhow::{anyhow, Result};
use clap::Args;
use common::{fetch_dynamic_extensions, format::as_ascii_table};
use rusqlite::Connection;
use serde::Serialize;
use std::{env, fs, path::PathBuf, process::Command};

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";
#[derive(Debug, Args, Clone, Serialize)]
pub struct DoctorArgs {
    /// target SQLite database
    #[arg(short = 'd', long, default_value = DEFAULT_STATEDB_FS_PATH, env = "SURVEILR_STATEDB_FS_PATH")]
    state_db_fs_path: String,

    /// Output in JSON format
    #[arg(long)]
    json: bool,
}

#[derive(Serialize, Debug)]
struct DoctorOutput {
    versions: Versions,
    extensions: Vec<String>,
    views: Vec<ViewData>,
}

#[derive(Serialize, Debug)]
struct Versions {
    deno: String,
    rustc: String,
    sqlite3: String,
}

#[derive(Serialize, Debug)]
struct ViewData {
    view_name: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl DoctorArgs {
    pub fn external_deps(&self) -> Result<()> {
        let deno_version =
            Self::get_version("deno", "--version").unwrap_or_else(|_| "Not installed".to_string());
        let rustc_version =
            Self::get_version("rustc", "--version").unwrap_or_else(|_| "Not installed".to_string());
        let sqlite_version = Self::get_version("sqlite3", "--version")
            .unwrap_or_else(|_| "Not installed".to_string());

        let versions = Versions {
            deno: deno_version,
            rustc: rustc_version,
            sqlite3: sqlite_version,
        };

        let extensions: Vec<String> = fetch_dynamic_extensions(vec![], Some("default".to_string()))
            .unwrap_or_default()
            .iter()
            .map(|ext| {
                PathBuf::from(ext)
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string()
            })
            .collect();

        let views = self.query_rssd_views()?;

        let output = DoctorOutput {
            versions,
            extensions,
            views,
        };

        if self.json {
            println!("{}", serde_json::to_string_pretty(&output)?);
        } else {
            println!("Deno version: {}", output.versions.deno);
            println!("Rust version: {}", output.versions.rustc);
            println!("SQLite3 version: {}", output.versions.sqlite3);
            println!("Extensions Enabled:\n");
            for ext in &output.extensions {
                println!("{}\n", ext);
            }
            for view in &output.views {
                println!("Querying view: {}", view.view_name);
                let table = as_ascii_table(&view.columns, &view.rows);
                println!("{}", table);
            }
        }

        Ok(())
    }

    fn query_rssd_views(&self) -> Result<Vec<ViewData>> {
        let conn = Connection::open(&self.state_db_fs_path)
            .map_err(|e| anyhow!("Failed to open RSSD database: {}", e))?;
        let mut stmt = conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='view' AND name LIKE 'surveilr_doctor_%'",
        )?;
        let view_names: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .filter_map(Result::ok)
            .collect();

        let mut views = Vec::new();

        for view in view_names {
            let query = format!("SELECT * FROM {}", view);
            let mut view_stmt = conn.prepare(&query)?;

            let columns: Vec<String> = view_stmt
                .column_names()
                .iter()
                .map(|&s| s.to_string())
                .collect();

            let mut rows = view_stmt.query([])?;
            let mut table_rows = Vec::new();
            while let Some(row) = rows.next()? {
                let row_values: Vec<String> = (0..columns.len())
                    .map(|i| {
                        row.get::<usize, String>(i)
                            .unwrap_or_else(|_| "NULL".to_string())
                    })
                    .collect();
                table_rows.push(row_values);
            }

            views.push(ViewData {
                view_name: view.clone(),
                columns,
                rows: table_rows,
            });
        }

        Ok(views)
    }

    fn get_version(command: &str, arg: &str) -> Result<String> {
        let output = Command::new(command).arg(arg).output();

        match output {
            Ok(output) if output.status.success() => {
                let version = String::from_utf8(output.stdout)
                    .map_err(|e| anyhow!("Failed to parse {} output: {}", command, e))?
                    .lines()
                    .next()
                    .ok_or_else(|| anyhow!("No output from {} command", command))?
                    .to_string();
                Ok(version)
            }
            Ok(_) => Err(anyhow!("{} is not installed or failed to execute", command)),
            Err(e) => Err(anyhow!("Failed to execute {}: {}", command, e)),
        }
    }
}
