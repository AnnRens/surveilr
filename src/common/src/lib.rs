use crate::device::Device;
use cargo_metadata::{CargoOpt, MetadataCommand};
use serde_json::{json, Value};
use std::collections::HashMap;

#[macro_use]
extern crate lazy_static;

lazy_static! {
    pub static ref DEVICE: Device = Device::new(None);
}

pub mod device;
pub mod format;
pub mod sqlite_helpers;

pub fn internal_dependencies_versions() -> (String, Value) {
    let metadata = MetadataCommand::new()
        .features(CargoOpt::AllFeatures)
        .exec()
        .unwrap();

    let mut dependencies_versions = HashMap::new();

    if let Some(pkg) = metadata
        .workspace_packages()
        .iter()
        .find(|p| p.name == "surveilr")
    {
        dependencies_versions.insert("sqlpage", get_dependency_version(pkg, "sqlpage"));
    }

    if let Some(pkg) = metadata
        .workspace_packages()
        .iter()
        .find(|p| p.name == "udi_pgp")
    {
        dependencies_versions.insert("udi_pgp", Some(pkg.version.to_string()));
        dependencies_versions.insert("pgwire", get_dependency_version(pkg, "pgwire"));
        dependencies_versions.insert("rusqlite", get_dependency_version(pkg, "rusqlite"));
    }

    let mut result_string = String::new();
    let mut result_json = json!({});

    for (dep_name, version) in &dependencies_versions {
        if let Some(version) = version {
            result_string.push_str(&format!("{}: {}\n", dep_name, version));
            result_json[dep_name] = json!(version);
        }
    }

    (result_string.trim_end().to_string(), result_json)
}

fn get_dependency_version(pkg: &cargo_metadata::Package, dep_name: &str) -> Option<String> {
    pkg.dependencies
        .iter()
        .find(|dep| dep.name == dep_name)
        .map(|dep| dep.req.to_string())
}
