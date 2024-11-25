use crate::device::Device;
use serde_json::{json, Value};
use walkdir::WalkDir;
use std::env;
use std::path::PathBuf;

#[macro_use]
extern crate lazy_static;

lazy_static! {
    pub static ref DEVICE: Device = Device::new(None);
}

pub mod device;
pub mod format;
pub mod sqlite_helpers;

pub fn internal_dependencies_versions() -> (String, Value) {
    let mut result_string = String::new();
    let mut result_json = json!({});

    if let Ok(version) = env::var("SURVEILR_SQLPAGE_VERSION") {
        result_string.push_str(&format!("sqlpage: {}\n", version));
        result_json["sqlpage"] = json!(version);
    }

    if let Ok(version) = env::var("SURVEILR_UDI_PGP_VERSION") {
        result_string.push_str(&format!("udi_pgp: {}\n", version));
        result_json["udi_pgp"] = json!(version);
    }

    if let Ok(version) = env::var("SURVEILR_PGWIRE_VERSION") {
        result_string.push_str(&format!("pgwire: {}\n", version));
        result_json["pgwire"] = json!(version);
    }

    if let Ok(version) = env::var("SURVEILR_RUSQLITE_VERSION") {
        result_string.push_str(&format!("rusqlite: {}\n", version));
        result_json["rusqlite"] = json!(version);
    }

    // check latest release here: https://github.com/nalgeon/sqlean/releases/
    let sqlean_version = "0.27.1";
    result_string.push_str(&format!("sqlean: {}\n", sqlean_version));
    result_json["sqlean"] = json!(sqlean_version);

    (result_string.trim_end().to_string(), result_json)
}

// find all extensions in sqlpkg_home recursively, on mac it will end with .dylib on windows, .dll
// on linux .so
// then merge it with sqlite_dyn_extn, if the names of the file conflict, keep the one sqlite_dyn_extn and
// leave out the one from sqlpkg_home. The default for sqlpkg_home is $HOME/.sqlpkg make sure to translate
// that into an actual path
pub fn fetch_dynamic_extensions(
    sqlite_dyn_extn: Vec<String>,
    sqlpkg_home: Option<String>,
    no_sqlpkg: bool,
) -> Option<Vec<String>> {
    if no_sqlpkg {
        return None;
    }

    // get sqlpkg_home
    let home_dir = env::var("HOME").ok()?;
    let default_sqlpkg_home = PathBuf::from(home_dir).join(".sqlpkg");
    let sqlpkg_home_path = sqlpkg_home
        .map(PathBuf::from)
        .unwrap_or(default_sqlpkg_home);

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
    for entry in WalkDir::new(sqlpkg_home_path).into_iter().filter_map(|e| e.ok()) {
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
        println!("from sqlite_dyn_extn {extn:#?}");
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
