use cargo_metadata::{MetadataCommand, CargoOpt};

fn main() {
    let metadata = MetadataCommand::new()
        .features(CargoOpt::AllFeatures)
        .exec()
        .unwrap();

    if let Some(pkg) = metadata
        .workspace_packages()
        .iter()
        .find(|p| p.name == "surveilr")
    {
        if let Some(version) = get_dependency_version(pkg, "sqlpage") {
            println!("cargo:rustc-env=SURVEILR_SQLPAGE_VERSION={}", version);
        }
    }

    if let Some(pkg) = metadata
        .workspace_packages()
        .iter()
        .find(|p| p.name == "udi_pgp")
    {
        if let Some(version) = get_dependency_version(pkg, "udi_pgp") {
            println!("cargo:rustc-env=SURVEILR_UDI_PGP_VERSION={}", version);
        }
        if let Some(version) = get_dependency_version(pkg, "pgwire") {
            println!("cargo:rustc-env=SURVEILR_PGWIRE_VERSION={}", version);
        }
        if let Some(version) = get_dependency_version(pkg, "rusqlite") {
            println!("cargo:rustc-env=SURVEILR_RUSQLITE_VERSION={}", version);
        }
    }
}

fn get_dependency_version(pkg: &cargo_metadata::Package, dep_name: &str) -> Option<String> {
    pkg.dependencies
        .iter()
        .find(|dep| dep.name == dep_name)
        .map(|dep| dep.req.to_string())
}
