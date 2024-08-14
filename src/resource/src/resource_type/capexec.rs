use is_executable::IsExecutable;

use crate::{
    DenoTaskShellExecutive, EncounterableResource, EncounterableResourceClass,
    EncounterableResourceFlags, ShellExecutive, ShellStdIn,
};

pub enum CapturableExecutable {
    UriShellExecutive(Box<dyn ShellExecutive>, String, String, bool),
    RequestedButNotExecutable(String),
}

impl CapturableExecutable {
    pub fn from_encountered_content(
        er: &EncounterableResource,
        erc: &EncounterableResourceClass,
    ) -> CapturableExecutable {
        match er {
            EncounterableResource::WalkDir(de) => {
                CapturableExecutable::from_executable_file_path(de.path(), erc)
            }
            EncounterableResource::SmartIgnore(de) => {
                CapturableExecutable::from_executable_file_path(de.path(), erc)
            }
            EncounterableResource::Vfs(path) => {
                CapturableExecutable::from_executable_file_uri(path.as_str(), erc)
            }
            EncounterableResource::DenoTaskShellLine(line, identity, nature) => {
                CapturableExecutable::UriShellExecutive(
                    Box::new(DenoTaskShellExecutive::new(
                        line.clone(),
                        identity.to_owned(),
                    )),
                    line.clone(),
                    nature.to_string(),
                    erc.flags
                        .contains(EncounterableResourceFlags::CAPTURABLE_SQL),
                )
            }
        }
    }

    // check if URI is executable based only on the filename pattern
    pub fn from_executable_file_uri(
        uri: &str,
        erc: &EncounterableResourceClass,
    ) -> CapturableExecutable {
        let executable_file_uri = uri.to_string();
        CapturableExecutable::UriShellExecutive(
            Box::new(executable_file_uri.clone()), // String has the `ShellExecutive` trait
            executable_file_uri,
            erc.nature.clone().unwrap_or("?nature".to_string()),
            erc.flags
                .contains(EncounterableResourceFlags::CAPTURABLE_SQL),
        )
    }

    // check if URI is executable based the filename pattern first, then physical FS validation of execute permission
    pub fn from_executable_file_path(
        path: &std::path::Path,
        erc: &EncounterableResourceClass,
    ) -> CapturableExecutable {
        if path.is_executable() {
            CapturableExecutable::from_executable_file_uri(path.to_str().unwrap(), erc)
        } else {
            CapturableExecutable::RequestedButNotExecutable(path.to_string_lossy().to_string())
        }
    }

    pub fn uri(&self) -> &str {
        match self {
            CapturableExecutable::UriShellExecutive(_, uri, _, _)
            | CapturableExecutable::RequestedButNotExecutable(uri) => uri.as_str(),
        }
    }

    pub fn executed_result_as_text(
        &self,
        std_in: ShellStdIn,
    ) -> anyhow::Result<(String, String, bool), serde_json::Value> {
        match self {
            CapturableExecutable::UriShellExecutive(
                executive,
                interpretable_code,
                nature,
                is_batched_sql,
            ) => match executive.execute(std_in) {
                Ok(shell_result) => {
                    if shell_result.success() {
                        Ok((shell_result.stdout, nature.clone(), *is_batched_sql))
                    } else {
                        Err(serde_json::json!({
                            "src": self.uri(),
                            "interpretable-code": interpretable_code,
                            "issue": "[CapturableExecutable::TextFromExecutableUri.executed_text] invalid exit status",
                            "remediation": "ensure that executable is called with proper arguments and input formats",
                            "nature": nature,
                            "exit-status": format!("{:?}", shell_result.status),
                            "stdout": shell_result.stdout,
                            "stderr": shell_result.stderr
                        }))
                    }
                }
                Err(err) => Err(serde_json::json!({
                    "src": self.uri(),
                    "interpretable-code": interpretable_code,
                    "issue": "[CapturableExecutable::TextFromExecutableUri.executed_text] execution error",
                    "rust-err": format!("{:?}", err),
                    "nature": nature,
                })),
            },
            CapturableExecutable::RequestedButNotExecutable(src) => Err(serde_json::json!({
                "src": src,
                "issue": "[CapturableExecutable::RequestedButNotExecutable.executed_sql] executable permissions not set",
                "remediation": "make sure that script has executable permissions set",
            })),
        }
    }

    pub fn executed_result_as_json(
        &self,
        std_in: ShellStdIn,
    ) -> anyhow::Result<(serde_json::Value, String, bool), serde_json::Value> {
        match self {
            CapturableExecutable::UriShellExecutive(
                executive,
                interpretable_code,
                nature,
                is_batched_sql,
            ) => match executive.execute(std_in) {
                Ok(shell_result) => {
                    if shell_result.success() {
                        let captured_text = shell_result.stdout;
                        let value: serde_json::Result<serde_json::Value> =
                            serde_json::from_str(&captured_text);
                        match value {
                            Ok(value) => Ok((value, nature.clone(), *is_batched_sql)),
                            Err(_) => Err(serde_json::json!({
                                "src": self.uri(),
                                "interpretable-code": interpretable_code,
                                "issue": "[CapturableExecutable::TextFromExecutableUri.executed_result_as_json] unable to deserialize JSON",
                                "remediation": "ensure that executable is emitting JSON (e.g. `--json`)",
                                "nature": nature,
                                "is-batched-sql": is_batched_sql,
                                "stdout": captured_text,
                                "exit-status": format!("{:?}", shell_result.status),
                                "stderr": shell_result.stderr
                            })),
                        }
                    } else {
                        Err(serde_json::json!({
                            "src": self.uri(),
                            "interpretable-code": interpretable_code,
                            "issue": "[CapturableExecutable::TextFromExecutableUri.executed_result_as_json] invalid exit status",
                            "remediation": "ensure that executable is called with proper arguments and input formats",
                            "nature": nature,
                            "is-batched-sql": is_batched_sql,
                            "exit-status": format!("{:?}", shell_result.status),
                            "stderr": shell_result.stderr
                        }))
                    }
                }
                Err(err) => Err(serde_json::json!({
                    "src": self.uri(),
                    "issue": "[CapturableExecutable::TextFromExecutableUri.executed_result_as_json] execution error",
                    "rust-err": format!("{:?}", err),
                    "nature": nature,
                    "is-batched-sql": is_batched_sql,
                })),
            },
            CapturableExecutable::RequestedButNotExecutable(src) => Err(serde_json::json!({
                "src": src,
                "issue": "[CapturableExecutable::RequestedButNotExecutable.executed_result_as_json] executable permissions not set",
                "remediation": "make sure that script has executable permissions set",
            })),
        }
    }

    pub fn executed_result_as_sql(
        &self,
        std_in: ShellStdIn,
    ) -> anyhow::Result<(String, String), serde_json::Value> {
        match self {
            CapturableExecutable::UriShellExecutive(
                executive,
                interpretable_code,
                nature,
                is_batched_sql,
            ) => {
                if *is_batched_sql {
                    match executive.execute(std_in) {
                        Ok(shell_result) => {
                            if shell_result.status.success() {
                                Ok((shell_result.stdout, nature.clone()))
                            } else {
                                Err(serde_json::json!({
                                    "src": self.uri(),
                                    "interpretable-code": interpretable_code,
                                    "issue": "[CapturableExecutable::TextFromExecutableUri.executed_result_as_sql] invalid exit status",
                                    "remediation": "ensure that executable is called with proper arguments and input formats",
                                    "nature": nature,
                                    "exit-status": format!("{:?}", shell_result.status),
                                    "stdout": shell_result.stdout,
                                    "stderr": shell_result.stderr
                                }))
                            }
                        }
                        Err(err) => Err(serde_json::json!({
                            "src": self.uri(),
                            "interpretable-code": interpretable_code,
                            "issue": "[CapturableExecutable::TextFromExecutableUri.executed_result_as_sql] execution error",
                            "rust-err": format!("{:?}", err),
                            "nature": nature,
                        })),
                    }
                } else {
                    Err(serde_json::json!({
                        "src": self.uri(),
                        "interpretable-code": interpretable_code,
                        "issue": "[CapturableExecutable::TextFromExecutableUri.executed_result_as_sql] is not classified as batch SQL",
                        "nature": nature,
                    }))
                }
            }
            CapturableExecutable::RequestedButNotExecutable(src) => Err(serde_json::json!({
                "src": src,
                "issue": "[CapturableExecutable::RequestedButNotExecutable.executed_result_as_sql] executable permissions not set",
                "remediation": "make sure that script has executable permissions set",
            })),
        }
    }
}
