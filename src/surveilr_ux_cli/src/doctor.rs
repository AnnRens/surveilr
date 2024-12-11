use anyhow::{anyhow, Result};
use clap::Args;
use common::{fetch_dynamic_extensions, format::as_ascii_table};
use rusqlite::Connection;
use serde::Serialize;
use std::{env, fs, path::PathBuf, process::Command};

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";
/// Print out the versions of external dependencies that `surveilr` uses on the current host.
#[derive(Debug, Args, Clone, Serialize)]
pub struct DoctorArgs {
    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    state_db_fs_path: String,
}

impl DoctorArgs {
    pub fn external_deps(&self) -> Result<()> {
        let deno_version =
            Self::get_version("deno", "--version").unwrap_or_else(|_| "Not installed".to_string());
        let rustc_version =
            Self::get_version("rustc", "--version").unwrap_or_else(|_| "Not installed".to_string());
        let sqlite_version = Self::get_version("sqlite3", "--version")?;

        println!("Deno version: {}", deno_version);
        println!("Rust version: {}", rustc_version);
        println!("SQLite3 version: {}", sqlite_version);
        println!("Extensions Enabled:\n");

        if let Some(extensions) = fetch_dynamic_extensions(vec![], Some("default".to_string())) {
            for ext in extensions {
                let path = PathBuf::from(&ext);
                let name = path.file_name().unwrap().to_str().unwrap();
                println!("{name}\n");
            }
        };

        self.search_and_execute_executables()?;
        self.query_rssd_views()?;

        Ok(())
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

    fn search_and_execute_executables(&self) -> Result<()> {
        let path_env =
            env::var("PATH").map_err(|_| anyhow!("PATH environment variable not found"))?;
        for dir in env::split_paths(&path_env) {
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if let Some(file_name) = path.file_name().and_then(|f| f.to_str()) {
                        if file_name.starts_with("surveilr-doctor") {
                            let output = Command::new(&path).output()?;
                            if output.status.success() {
                                let json_output: serde_json::Value =
                                    serde_json::from_slice(&output.stdout).map_err(|e| {
                                        anyhow!("Failed to parse JSON output: {}", e)
                                    })?;
                                println!(
                                    "External Executable Output: {:?}\n",
                                    serde_json::to_string_pretty(&json_output)?
                                );
                            } else {
                                eprintln!("Failed to execute {}", file_name);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn query_rssd_views(&self) -> Result<()> {
        let conn = Connection::open(&self.state_db_fs_path)
            .map_err(|e| anyhow!("Failed to open RSSD database: {}", e))?;
        let mut stmt = conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='view' AND name LIKE 'surveilr_doctor_%'",
        )?;
        let view_names: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .filter_map(Result::ok)
            .collect();
    
        for view in view_names {
            println!("Querying view: {}", view);
            let query = format!("SELECT * FROM {}", view);
            let mut view_stmt = conn.prepare(&query)?;
    
            let column_names: Vec<String> = view_stmt.column_names().iter().map(|&s| s.to_string()).collect();
    
            let mut rows = view_stmt.query([])?;
            let mut table_rows = Vec::new();
    
            while let Some(row) = rows.next()? {
                let row_values: Vec<String> = (0..column_names.len())
                    .map(|i| row.get::<usize, String>(i).unwrap_or_else(|_| "NULL".to_string()))
                    .collect();
                table_rows.push(row_values);
            }
    
            let table = as_ascii_table(column_names, table_rows);
            println!("{}", table);
        }
    
        Ok(())
    }
}
