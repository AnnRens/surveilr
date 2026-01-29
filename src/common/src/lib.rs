use crate::device::Device;
use serde::Deserialize;
use serde_json::{json, Value};
use std::env;
use std::path::PathBuf;
use walkdir::WalkDir;

#[macro_use]
extern crate lazy_static;

lazy_static! {
    pub static ref DEVICE: Device = Device::new(None);
}

pub mod device;
pub mod format;
pub mod sqlite_helpers;

const SURVEILR_INTERNAL_DEPENDENCIES_VERSIONS: &str =
    include_str!("surveilr_internal_dependencies_versions.json");

#[derive(Deserialize, Debug)]
pub struct SurveilrInternalDeps {
    #[serde(rename = "SURVEILR_PGWIRE_VERSION")]
    pub pgwire: String,
    #[serde(rename = "SURVEILR_SQLPAGE_VERSION")]
    pub sqlpage: String,
    #[serde(rename = "SURVEILR_RUSQLITE_VERSION")]
    pub rusqlite: String,
    #[serde(rename = "SURVEILR_SQLITE_VERSION", default)]
    pub sqlite: Option<String>,
    #[serde(rename = "SURVEILR_DUCKDB_VERSION")]
    pub duckdb: String,
    #[serde(rename = "SURVEILR_UDI_PGP_VERSION", default)]
    pub udi_pgp: Option<String>,
    #[serde(rename = "SURVEILR_RUSTLS_VERSION")]
    pub rustls: String,
    #[serde(rename = "SURVEILR_REQWEST_VERSION")]
    pub reqwest: String,
    #[serde(rename = "SURVEILR_SERDE_VERSION")]
    pub serde: String,
    #[serde(rename = "SURVEILR_TOKIO_VERSION")]
    pub tokio: String,
    #[serde(rename = "SURVEILR_CLAP_VERSION")]
    pub clap: String,
    #[serde(rename = "SURVEILR_ANYHOW_VERSION")]
    pub anyhow: String,
    #[serde(rename = "SURVEILR_TRACING_VERSION")]
    pub tracing: String,
    #[serde(rename = "SURVEILR_REGEX_VERSION")]
    pub regex: String,
    #[serde(rename = "SURVEILR_UUID_VERSION")]
    pub uuid: String,
    #[serde(rename = "SURVEILR_CHRONO_VERSION")]
    pub chrono: String,
    #[serde(rename = "SURVEILR_WALKDIR_VERSION")]
    pub walkdir: String,
    #[serde(rename = "SURVEILR_OPENIDCONNECT_VERSION", default)]
    pub openidconnect: Option<String>,
    #[serde(rename = "SURVEILR_ACTIX_WEB_VERSION", default)]
    pub actix_web: Option<String>,
    #[serde(rename = "SURVEILR_SQLPARSER_VERSION", default)]
    pub sqlparser: Option<String>,
}

impl SurveilrInternalDeps {
    pub fn load() -> Self {
        serde_json::from_str(SURVEILR_INTERNAL_DEPENDENCIES_VERSIONS)
            .expect("Failed to parse surveilr_internal_dependencies_versions.json")
    }
}
pub fn internal_dependencies_versions() -> (String, Value) {
    let deps = SurveilrInternalDeps::load();
    let mut result_string = String::new();
    let mut result_json = json!({});

    result_string.push_str(&format!("sqlpage: {}\n", deps.sqlpage));
    result_json["sqlpage"] = json!(deps.sqlpage);

    if let Some(version) = deps.udi_pgp {
        result_string.push_str(&format!("udi_pgp: {version}\n"));
        result_json["udi_pgp"] = json!(version);
    }

    result_string.push_str(&format!("pgwire: {}\n", deps.pgwire));
    result_json["pgwire"] = json!(deps.pgwire);

    result_string.push_str(&format!("rusqlite: {}\n", deps.rusqlite));
    result_json["rusqlite"] = json!(deps.rusqlite);

    if let Some(version) = deps.sqlite {
        result_string.push_str(&format!("sqlite: {version}\n"));
        result_json["sqlite"] = json!(version);
    }

    result_string.push_str(&format!("duckdb: {}\n", deps.duckdb));
    result_json["duckdb"] = json!(deps.duckdb);

    result_string.push_str(&format!("rustls: {}\n", deps.rustls));
    result_json["rustls"] = json!(deps.rustls);

    result_string.push_str(&format!("reqwest: {}\n", deps.reqwest));
    result_json["reqwest"] = json!(deps.reqwest);

    result_string.push_str(&format!("serde: {}\n", deps.serde));
    result_json["serde"] = json!(deps.serde);

    result_string.push_str(&format!("tokio: {}\n", deps.tokio));
    result_json["tokio"] = json!(deps.tokio);

    result_string.push_str(&format!("clap: {}\n", deps.clap));
    result_json["clap"] = json!(deps.clap);

    result_string.push_str(&format!("anyhow: {}\n", deps.anyhow));
    result_json["anyhow"] = json!(deps.anyhow);

    result_string.push_str(&format!("tracing: {}\n", deps.tracing));
    result_json["tracing"] = json!(deps.tracing);

    result_string.push_str(&format!("regex: {}\n", deps.regex));
    result_json["regex"] = json!(deps.regex);

    result_string.push_str(&format!("uuid: {}\n", deps.uuid));
    result_json["uuid"] = json!(deps.uuid);

    result_string.push_str(&format!("chrono: {}\n", deps.chrono));
    result_json["chrono"] = json!(deps.chrono);

    result_string.push_str(&format!("walkdir: {}\n", deps.walkdir));
    result_json["walkdir"] = json!(deps.walkdir);

    if let Some(version) = &deps.openidconnect {
        result_string.push_str(&format!("openidconnect: {version}\n"));
        result_json["openidconnect"] = json!(version);
    }

    if let Some(version) = &deps.actix_web {
        result_string.push_str(&format!("actix_web: {version}\n"));
        result_json["actix_web"] = json!(version);
    }

    if let Some(version) = &deps.sqlparser {
        result_string.push_str(&format!("sqlparser: {version}\n"));
        result_json["sqlparser"] = json!(version);
    }

    // check latest release here: https://github.com/nalgeon/sqlean/releases/
    let sqlean_version = "0.27.1";
    result_string.push_str(&format!("sqlean: {sqlean_version}\n"));
    result_json["sqlean"] = json!(sqlean_version);

    (result_string.trim_end().to_string(), result_json)
}

pub fn fetch_dynamic_extensions(
    sqlite_dyn_extn: Vec<String>,
    sqlpkg_home: Option<String>,
) -> Option<Vec<String>> {
    // get sqlpkg_home
    let sqlpkg_home_path = match sqlpkg_home.as_deref() {
        None => {
            return Some(sqlite_dyn_extn);
        }
        Some("default") => {
            let home_dir = env::var("HOME").ok()?;
            PathBuf::from(home_dir).join(".sqlpkg")
        }
        Some(custom_path) => PathBuf::from(custom_path),
    };

    if !sqlpkg_home_path.exists() {
        eprintln!("sqlpkg_home directory does not exist: {sqlpkg_home_path:#?}");
        return Some(sqlite_dyn_extn);
    }

    let dynamic_lib_extension = match std::env::consts::OS {
        "macos" => "dylib",
        "windows" => "dll",
        "linux" => "so",
        _ => return Some(sqlite_dyn_extn),
    };

    let mut sqlpkg_extensions = Vec::new();
    for entry in WalkDir::new(sqlpkg_home_path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file()
            && path.extension().and_then(|ext| ext.to_str()) == Some(dynamic_lib_extension)
        {
            if let Some(path_str) = path.to_str() {
                sqlpkg_extensions.push(path_str.to_string());
            }
        }
    }

    // prefer sqlite_dyn_extn over sqlpkg_extensions
    let mut seen = std::collections::HashSet::new();
    let mut merged_extensions = Vec::new();

    for extn in sqlite_dyn_extn {
        if seen.insert(extn.clone()) {
            merged_extensions.push(extn);
        }
    }

    for extn in sqlpkg_extensions {
        if seen.insert(extn.clone()) {
            merged_extensions.push(extn);
        }
    }

    Some(merged_extensions)
}
