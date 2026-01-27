use anyhow::{anyhow, Result};
use clap::Args;
use common::{fetch_dynamic_extensions, format::as_ascii_table, SurveilrInternalDeps};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf, process::Command};

const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";
const STATIC_EXTENSIONS: &str =
    include_str!("../../resource_serde/src/functions/extension_docs.json");

/// Inspect and report the current state of the current environment `surveilr` is executed in, 
/// including database views, extensions, environment variables, and capturable executable outputs in the PATH.
#[derive(Debug, Args, Clone, Serialize)]
pub struct DoctorArgs {
    /// Target SQLite database
    #[arg(short = 'd', long, default_value = DEFAULT_STATEDB_FS_PATH, env = "SURVEILR_STATEDB_FS_PATH")]
    state_db_fs_path: String,

    /// Output in JSON format
    #[arg(long)]
    json: bool,
}

#[derive(Serialize, Debug)]
struct DoctorOutput {
    versions: Versions,
    static_extensions: Vec<StaticExtension>,
    dynamic_extensions: Vec<DynamicExtension>,
    views: Vec<ViewData>,
    env_vars: Vec<EnvVar>,
    capturable_executables: Vec<CapturableExecutable>,
}

#[derive(Serialize, Debug, Deserialize)]
struct StaticExtension {
    name: String,
    url: String,
    version: String
}

#[derive(Serialize, Debug)]
struct DynamicExtension {
    name: String,
    path: String,
}

#[derive(Serialize, Debug)]
struct Versions {
    sqlpage: String,
    pgwire: String,
    rusqlite: String,
}

#[derive(Serialize, Debug)]
struct ViewData {
    view_name: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

#[derive(Serialize, Debug)]
struct EnvVar {
    name: String,
    value: String,
}

#[derive(Serialize, Debug)]
struct CapturableExecutable {
    name: String,
    output: serde_json::Value,
}


impl DoctorArgs {
    pub fn external_deps(&self) -> Result<()> {
        let deps = SurveilrInternalDeps::load();

        let versions = Versions {
            sqlpage: deps.sqlpage,
            pgwire: deps.pgwire,
            rusqlite: deps.rusqlite,
        };

        let env_vars: Vec<EnvVar> = env::vars()
            .filter(|(key, _)| key.starts_with("SURVEILR_") || key.starts_with("SQLPAGE_"))
            .map(|(key, value)| EnvVar { name: key, value })
            .collect();

        let static_extensions: Vec<StaticExtension> = serde_json::from_str(STATIC_EXTENSIONS)?;

        let dynamic_extensions: Vec<DynamicExtension> =
            fetch_dynamic_extensions(vec![], Some("default".to_string()))
                .unwrap_or_default()
                .iter()
                .map(|ext| DynamicExtension {
                    name: PathBuf::from(ext)
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string(),
                    path: ext.clone(),
                })
                .collect();

        let views = self.query_rssd_views()?;

        let capturable_executables: Vec<CapturableExecutable> = self
            .search_and_execute_executables()?
            .into_iter()
            .map(|(name, output)| CapturableExecutable { name, output })
            .collect();

        let output = DoctorOutput {
            versions,
            static_extensions,
            dynamic_extensions,
            views,
            env_vars,
            capturable_executables,
        };

        if self.json {
            println!("{}", serde_json::to_string_pretty(&output)?);
        } else {
            println!("SQLPage version: {}", output.versions.sqlpage);
            println!("Pgwire version: {}", output.versions.pgwire);
            println!("Rusqlite version: {}", output.versions.rusqlite);

            println!("Static Extensions:");
            for ext in &output.static_extensions {
                println!("- {}: {}", ext.name, ext.url);
            }

            println!("\nDynamic Extensions:");
            for ext in &output.dynamic_extensions {
                println!("- {}: {}", ext.name, ext.path);
            }

            for view in &output.views {
                println!("\nQuerying view: {}", view.view_name);
                let table = as_ascii_table(&view.columns, &view.rows);
                println!("{table}");
            }

            println!("\nEnvironment Variables:");
            for var in &output.env_vars {
                println!("{}: {}", var.name, var.value);
            }

            println!("Capturable Executables:\n");
            for executable in &output.capturable_executables {
                println!(
                    "Executable: {}\nOutput:\n{}",
                    executable.name,
                    serde_json::to_string_pretty(&executable.output)?
                );
            }
        }

        Ok(())
    }

    fn search_and_execute_executables(&self) -> Result<Vec<(String, serde_json::Value)>> {
        let mut executables_output = Vec::new();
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
                                executables_output.push((file_name.to_string(), json_output));
                            } else {
                                eprintln!("Failed to execute {file_name}");
                            }
                        }
                    }
                }
            }
        }
        Ok(executables_output)
    }

    fn query_rssd_views(&self) -> Result<Vec<ViewData>> {
        if !std::path::Path::new(&self.state_db_fs_path).exists() {
            return Ok(Vec::new());
        }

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
            let query = format!("SELECT * FROM {view}");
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
}
