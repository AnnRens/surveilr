use cargo_metadata::{CargoOpt, MetadataCommand};
use std::fs::File;
use std::io::Write;
use std::collections::HashMap;

fn main() {
    let metadata = MetadataCommand::new()
        .features(CargoOpt::AllFeatures)
        .exec()
        .unwrap();

    let mut versions = HashMap::new();

    if let Some(pkg) = metadata
        .workspace_packages()
        .iter()
        .find(|p| p.name == "surveilr")
    {
        if let Some(version) = get_dependency_version(pkg, "sqlpage") {
            versions.insert("SURVEILR_SQLPAGE_VERSION", version);
        }
    }

    if let Some(pkg) = metadata
        .workspace_packages()
        .iter()
        .find(|p| p.name == "udi_pgp")
    {
        if let Some(version) = get_dependency_version(pkg, "udi_pgp") {
            versions.insert("SURVEILR_UDI_PGP_VERSION", version);
        }
        if let Some(version) = get_dependency_version(pkg, "pgwire") {
            versions.insert("SURVEILR_PGWIRE_VERSION", version);
        }
        if let Some(version) = get_dependency_version(pkg, "rusqlite") {
            versions.insert("SURVEILR_RUSQLITE_VERSION", version);
        }
    }

    let json_path = "../common/src/surveilr_internal_dependencies_versions.json";
    let mut file = File::create(json_path).expect("Failed to create versions.json");
    let json_content = serde_json::to_string_pretty(&versions).expect("Failed to serialize JSON");
    file.write_all(json_content.as_bytes())
        .expect("Failed to write to versions.json");

    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=build.rs");
}

fn get_dependency_version(pkg: &cargo_metadata::Package, dep_name: &str) -> Option<String> {
    pkg.dependencies
        .iter()
        .find(|dep| dep.name == dep_name)
        .map(|dep| dep.req.to_string())
}
