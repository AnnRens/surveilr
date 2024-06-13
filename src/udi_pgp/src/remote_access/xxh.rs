use anyhow::Context;
use std::{
    ffi::OsStr,
    io::{self, Write},
    process::{Command, Stdio},
};
use thiserror::Error;
use tracing::{error, info};

#[derive(Debug, Error)]
pub enum XxhError {
    #[error("XXH command execution failed: {0}")]
    CommandFailed(String),

    #[error("XXH shell osquery not installed")]
    ShellOsqueryNotInstalled,

    #[error(transparent)]
    Io(#[from] io::Error),

    #[error("Failed to parse execution output: {0}")]
    ResponseConversion(String),
}

#[derive(Debug)]
pub struct XxhSession {
    server: String,
    username: String,
}

impl XxhSession {
    pub async fn new(server: &str, username: &str) -> Result<Self, XxhError> {
        info!("Initializing XXH Session");
        let session = XxhSession {
            server: server.to_string(),
            username: username.to_string(),
        };

        if !session.check_shell_osquery().await {
            session.install_shell_osquery().await?;
        }

        info!("XXH Session was initialized successfully");
        Ok(session)
    }

    async fn check_shell_osquery(&self) -> bool {
        // we can use this deprecated function since it will only run on unix-ike systems
        let xxh_shell_path = dirs::home_dir()
            .map(|home| home.join(".xxh"))
            .unwrap_or_default();

        xxh_shell_path.exists()
    }

    async fn install_shell_osquery(&self) -> Result<(), XxhError> {
        let xxh_path = dirs::home_dir().map(|home| home.join("xxh")).unwrap();
        let xxh_path = xxh_path.as_os_str();

        let status = Command::new(xxh_path)
            .arg(format!("{}@{}", self.username, self.server))
            .arg("+s")
            .arg("osquery")
            .arg("--add")
            .arg("xxh-shell-osquery")
            .status()?;

        if status.success() {
            Ok(())
        } else {
            Err(XxhError::ShellOsqueryNotInstalled)
        }
    }

    pub async fn execute_command(&self, query: &str) -> Result<String, XxhError> {
        // self.install_shell_osquery().await?;

        let xxh_path = dirs::home_dir().map(|home| home.join("xxh")).unwrap();
        let xxh_path = xxh_path.as_os_str();

        // let mut cmd = Command::new(xxh_path);

        // let cmd = cmd
        //     .arg(format!("{}@{}", self.username, self.server))
        //     .arg("+s")
        //     .arg("xxh-shell-osquery")
        //     .arg(command);

        // println!("{:#?}", cmd);

        // let output = cmd.output().await?;

        // if output.status.success() {
        //     Ok(String::from_utf8_lossy(&output.stdout).to_string())
        // } else {
        //     Err(XxhError::CommandFailed(
        //         String::from_utf8_lossy(&output.stderr).to_string(),
        //     ))
        // }

        let mut command = Command::new(xxh_path);
        command
            .arg(format!("{}@{}", self.username, self.server))
            .arg("+s")
            .arg("xxh-shell-osquery");
        // .arg(query);

        println!("{:#?}", command.get_args().collect::<Vec<&OsStr>>());

        let mut child_process = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdin = child_process
            .stdin
            .as_mut()
            .context("Failed to open stdin")
            .map_err(|err| {
                error!("{}", err);
                XxhError::CommandFailed(err.to_string())
            })?;

        stdin.write_all(query.as_bytes())?;

        let output = child_process.wait_with_output()?;

        if !output.status.success() {
            let error_message = String::from_utf8_lossy(&output.stderr);
            let err = format!("Failed to exexcute query with xxh: {}", error_message);
            error!("{}", err);
            return Err(XxhError::CommandFailed(error_message.to_string()));
        }

        let output = String::from_utf8(output.stdout)
            .map_err(|err| XxhError::ResponseConversion(err.to_string()))?;
        Ok(output)
    }
}
