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
    #[serde(rename = "SURVEILR_UDI_PGP_VERSION", default)]
    pub udi_pgp: Option<String>,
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
        result_string.push_str(&format!("udi_pgp: {}\n", version));
        result_json["udi_pgp"] = json!(version);
    }

    result_string.push_str(&format!("pgwire: {}\n", deps.pgwire));
    result_json["pgwire"] = json!(deps.pgwire);

    result_string.push_str(&format!("rusqlite: {}\n", deps.rusqlite));
    result_json["rusqlite"] = json!(deps.rusqlite);

    // check latest release here: https://github.com/nalgeon/sqlean/releases/
    let sqlean_version = "0.27.1";
    result_string.push_str(&format!("sqlean: {}\n", sqlean_version));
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
