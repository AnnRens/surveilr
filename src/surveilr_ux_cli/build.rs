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

    // Add more dependencies from workspace
    for dep_name in &[
        "rustls", "reqwest", "serde", "tokio", "clap", "anyhow",
        "tracing", "regex", "uuid", "chrono", "walkdir", "duckdb"
    ] {
        if let Some(version) = get_workspace_dependency_version(&metadata, dep_name) {
            let key = format!("SURVEILR_{}_VERSION", dep_name.to_uppercase());
            versions.insert(key.leak(), version);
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

fn get_workspace_dependency_version(metadata: &cargo_metadata::Metadata, dep_name: &str) -> Option<String> {
    metadata.workspace_default_members
        .iter()
        .filter_map(|id| metadata.packages.iter().find(|pkg| &pkg.id == id))
        .find_map(|pkg| get_dependency_version(pkg, dep_name))
        .or_else(|| {
            // Also check workspace dependencies
            metadata.workspace_packages()
                .iter()
                .find_map(|pkg| get_dependency_version(pkg, dep_name))
        })
}
