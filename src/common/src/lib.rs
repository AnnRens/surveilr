use crate::device::Device;
use serde_json::{json, Value};

#[macro_use]
extern crate lazy_static;

lazy_static! {
    pub static ref DEVICE: Device = Device::new(None);
}

pub mod device;
pub mod format;
pub mod sqlite_helpers;

use std::env;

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
