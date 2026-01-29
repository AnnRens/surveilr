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
    udi_pgp: Option<String>,
    pgwire: String,
    rusqlite: String,
    sqlite: Option<String>,
    duckdb: String,
    rustls: String,
    reqwest: String,
    serde: String,
    tokio: String,
    clap: String,
    anyhow: String,
    tracing: String,
    regex: String,
    uuid: String,
    chrono: String,
    walkdir: String,
    openidconnect: Option<String>,
    actix_web: Option<String>,
    sqlparser: Option<String>,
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
            udi_pgp: deps.udi_pgp,
            pgwire: deps.pgwire,
            rusqlite: deps.rusqlite,
            sqlite: deps.sqlite,
            duckdb: deps.duckdb,
            rustls: deps.rustls,
            reqwest: deps.reqwest,
            serde: deps.serde,
            tokio: deps.tokio,
            clap: deps.clap,
            anyhow: deps.anyhow,
            tracing: deps.tracing,
            regex: deps.regex,
            uuid: deps.uuid,
            chrono: deps.chrono,
            walkdir: deps.walkdir,
            openidconnect: deps.openidconnect,
            actix_web: deps.actix_web,
            sqlparser: deps.sqlparser,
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
            println!("Dependency Versions:");
            println!("  SQLPage: {}", output.versions.sqlpage);
            if let Some(ref version) = output.versions.udi_pgp {
                println!("  UDI PGP: {}", version);
            }
            println!("  Pgwire: {}", output.versions.pgwire);
            println!("  Rusqlite: {}", output.versions.rusqlite);
            if let Some(ref version) = output.versions.sqlite {
                println!("  SQLite: {}", version);
            }
            println!("  DuckDB: {}", output.versions.duckdb);
            println!("  Rustls: {}", output.versions.rustls);
            println!("  Reqwest: {}", output.versions.reqwest);
            println!("  Serde: {}", output.versions.serde);
            println!("  Tokio: {}", output.versions.tokio);
            println!("  Clap: {}", output.versions.clap);
            println!("  Anyhow: {}", output.versions.anyhow);
            println!("  Tracing: {}", output.versions.tracing);
            println!("  Regex: {}", output.versions.regex);
            println!("  UUID: {}", output.versions.uuid);
            println!("  Chrono: {}", output.versions.chrono);
            println!("  Walkdir: {}", output.versions.walkdir);
            if let Some(ref version) = output.versions.openidconnect {
                println!("  OpenID Connect: {}", version);
            }
            if let Some(ref version) = output.versions.actix_web {
                println!("  Actix Web: {}", version);
            }
            if let Some(ref version) = output.versions.sqlparser {
                println!("  SQL Parser: {}", version);
            }

            println!("\nStatic Extensions:");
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
