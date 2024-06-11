use std::io;
use thiserror::Error;
use tokio::process::Command;
use tracing::info;

#[derive(Debug, Error)]
pub enum XxhError {
    #[error("XXH command execution failed: {0}")]
    CommandFailed(String),

    #[error("XXH shell osquery not installed")]
    ShellOsqueryNotInstalled,

    #[error(transparent)]
    Io(#[from] io::Error),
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

        println!("==========={xxh_path:#?}");

        let status = Command::new(xxh_path)
            .arg(format!("{}@{}", self.username, self.server))
            .arg("+s")
            .arg("osquery")
            .arg("--add")
            .arg("xxh-shell-osquery")
            .status()
            .await?;

        if status.success() {
            Ok(())
        } else {
            Err(XxhError::ShellOsqueryNotInstalled)
        }
    }

    pub async fn execute_command(&self, command: &str) -> Result<String, XxhError> {
        self.install_shell_osquery().await?;

        let xxh_path = dirs::home_dir().map(|home| home.join("xxh")).unwrap();
        let xxh_path = xxh_path.as_os_str();

        println!("==========={xxh_path:#?}");
        let output = Command::new(xxh_path)
            .arg(format!("{}@{}", self.username, self.server))
            .arg("+s")
            .arg("osquery")
            .arg(command)
            .output()
            .await?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(XxhError::CommandFailed(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ))
        }
    }
}
