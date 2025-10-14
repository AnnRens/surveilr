use base64::prelude::*;
use clap::{Parser, Subcommand};
use serde::Serialize;
use std::io::Read;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Parser, Clone, Serialize)]
#[command(about = "Manage osquery client configuration and connections")]
pub struct OsqueryArgs {
    #[command(subcommand)]
    pub command: OsqueryCommands,
}

#[derive(Debug, Subcommand, Clone, Serialize)]
pub enum OsqueryCommands {
    /// Setup osquery connection to surveilr server
    Setup {
        /// The surveilr osquery-ms server URL
        #[arg(short, long)]
        uri: String,

        /// Certificate file path
        #[arg(short, long)]
        cert_path: Option<String>,

        /// Enrollment secret file path  
        #[arg(short, long)]
        secret_path: Option<String>,

        /// Username for basic authentication
        #[arg(long)]
        username: Option<String>,

        /// Password for basic authentication
        #[arg(short, long)]
        password: Option<String>,
    },
    /// Check osquery daemon status
    Status,
    /// Start osquery daemon
    Start,
    /// Stop osquery daemon  
    Stop,
    /// Restart osquery daemon
    Restart,
}

impl OsqueryArgs {
    pub async fn execute(&self) -> anyhow::Result<()> {
        match &self.command {
            OsqueryCommands::Setup {
                uri,
                cert_path,
                secret_path,
                username,
                password,
            } => {
                self.setup_osquery(uri, cert_path, secret_path, username, password)
                    .await
            }
            OsqueryCommands::Status => self.status().await,
            OsqueryCommands::Start => self.start().await,
            OsqueryCommands::Stop => self.stop().await,
            OsqueryCommands::Restart => self.restart().await,
        }
    }

    async fn setup_osquery(
        &self,
        uri: &str,
        cert_path: &Option<String>,
        secret_path: &Option<String>,
        username: &Option<String>,
        password: &Option<String>,
    ) -> anyhow::Result<()> {
        println!("🔧 Setting up osquery connection to {}", uri);
        
        // Check if osquery is installed - no more UPT installation!
        self.check_osquery_installed()?;

        // Get default paths
        let default_paths = get_default_paths()?;
        let cert_path_final = cert_path
            .as_ref()
            .cloned()
            .unwrap_or_else(|| default_paths.cert_path.to_string_lossy().to_string());
        let secret_path_final = secret_path
            .as_ref()
            .cloned()
            .unwrap_or_else(|| default_paths.secret_path.to_string_lossy().to_string());

        // Download certificate
        println!("📜 Downloading certificate from {}/asset/enroll/cert-prime.pem", uri);
        download_file(
            &format!("{}/asset/enroll/cert-prime.pem", uri),
            &cert_path_final,
            username,
            password,
        ).await?;
        println!("✅ Certificate saved to: {}", cert_path_final);

        // Download enrollment secret
        println!("🔐 Downloading enrollment secret from {}/asset/enroll/secret-prime", uri);
        download_file(
            &format!("{}/asset/enroll/secret-prime", uri),
            &secret_path_final,
            username,
            password,
        ).await?;
        println!("✅ Enrollment secret saved to: {}", secret_path_final);

        // Save server configuration for daemon management
        let config_path = default_paths.base_dir.join("server_config.txt");
        std::fs::write(&config_path, uri)?;
        println!("💾 Server configuration saved");

        println!("🚀 osquery setup complete! Use 'surveilr osquery start' to start the daemon");
        
        Ok(())
    }

    fn check_osquery_installed(&self) -> anyhow::Result<()> {
        // Check osqueryi first (interactive shell)
        let osqueryi_check = Command::new("osqueryi")
            .arg("--version")
            .output();

        // Check osqueryd (daemon)
        let osqueryd_check = Command::new(get_osqueryd_binary())
            .arg("--version")
            .output();

        match (osqueryi_check, osqueryd_check) {
            (Ok(output1), Ok(output2)) if output1.status.success() && output2.status.success() => {
                let version1 = String::from_utf8_lossy(&output1.stdout);
                let version2 = String::from_utf8_lossy(&output2.stdout);
                println!("✅ osquery found:");
                println!("   osqueryi: {}", version1.trim());
                println!("   osqueryd: {}", version2.trim());
                Ok(())
            }
            _ => {
                Err(anyhow::anyhow!(
                    "❌ osquery not found. Please install osquery first:\n\n\
                     Ubuntu/Debian: sudo apt install osquery\n\
                     macOS: brew install --cask osquery\n\
                     Windows: choco install osquery\n\n\
                     Then try the setup command again."
                ))
            }
        }
    }

    async fn status(&self) -> anyhow::Result<()> {
        println!("📊 Checking osquery daemon status...");
        
        // Check if osqueryd is running using platform-specific methods
        let is_running = if cfg!(windows) {
            // Windows: Check if osqueryd.exe process is running
            let output = Command::new("tasklist")
                .args(&["/FI", "IMAGENAME eq osqueryd.exe"])
                .output()?;
            String::from_utf8_lossy(&output.stdout).contains("osqueryd.exe")
        } else {
            // Unix: Check if osqueryd process is running
            let output = Command::new("pgrep")
                .arg("osqueryd")
                .output();
            match output {
                Ok(output) => output.status.success(),
                Err(_) => false,
            }
        };

        if is_running {
            println!("✅ osquery daemon is running");
        } else {
            println!("❌ osquery daemon is not running");
        }

        Ok(())
    }

    async fn start(&self) -> anyhow::Result<()> {
        println!("🚀 Starting osquery daemon...");
        
        self.check_osquery_installed()?;

        // Get configuration paths
        let default_paths = get_default_paths()?;
        
        // Check if setup has been run
        let config_path = default_paths.base_dir.join("server_config.txt");
        if !config_path.exists() {
            return Err(anyhow::anyhow!(
                "❌ osquery not configured. Run 'surveilr osquery setup --uri <server-url>' first"
            ));
        }

        // Read server URI
        let server_uri = std::fs::read_to_string(&config_path)?;
        let server_uri = server_uri.trim();

        // Build osqueryd arguments (ported from surveilrctl)
        let domain = server_uri.replace("https://", "").replace("http://", "");
        let cert_path = default_paths.cert_path.to_string_lossy().to_string();
        let secret_path = default_paths.secret_path.to_string_lossy().to_string();

        // Create owned strings for the arguments
        let tls_hostname = format!("--tls_hostname={}", domain);
        let tls_server_certs = format!("--tls_server_certs={}", cert_path);
        let config_tls_endpoint = format!("--config_tls_endpoint={}/config", server_uri);
        let logger_tls_endpoint = format!("--logger_tls_endpoint={}/logger", server_uri);
        let enroll_tls_endpoint = format!("--enroll_tls_endpoint={}/enroll", server_uri);
        let distributed_read_endpoint = format!("--distributed_tls_read_endpoint={}/distributed_read", server_uri);
        let distributed_write_endpoint = format!("--distributed_tls_write_endpoint={}/distributed_write", server_uri);
        let carver_start_endpoint = format!("--carver_start_endpoint={}/carve_init", server_uri);
        let carver_continue_endpoint = format!("--carver_continue_endpoint={}/carve_block", server_uri);
        let enroll_secret_path = format!("--enroll_secret_path={}", secret_path);

        let osquery_args = vec![
            "--verbose",
            "--ephemeral",
            "--disable_database",
            &tls_hostname,
            &tls_server_certs,
            "--config_plugin=tls",
            &config_tls_endpoint,
            "--config_refresh=60",
            &logger_tls_endpoint,
            "--logger_plugin=tls",
            &enroll_tls_endpoint,
            "--disable_distributed=true",
            &distributed_read_endpoint,
            &distributed_write_endpoint,
            "--disable_carver=false",
            "--carver_compression=true",
            "--carver_block_size=2000000",
            &carver_start_endpoint,
            &carver_continue_endpoint,
            "--carver_disable_function=false",
            &enroll_secret_path,
        ];

        // Start osquery daemon
        println!("🔗 Connecting to surveilr server: {}", server_uri);
        println!("📋 Starting osqueryd with configuration...");
        
        let status = Command::new(get_osqueryd_binary())
            .args(&osquery_args)
            .spawn()?;

        println!("✅ osquery daemon started with PID: {}", status.id());
        println!("💡 Use 'surveilr osquery status' to check daemon status");

        Ok(())
    }

    async fn stop(&self) -> anyhow::Result<()> {
        println!("⏹️  Stopping osquery daemon...");
        
        if cfg!(windows) {
            // Windows: Kill osqueryd.exe process
            let output = Command::new("taskkill")
                .args(&["/F", "/IM", "osqueryd.exe"])
                .output()?;
            
            if output.status.success() {
                println!("✅ osquery daemon stopped");
            } else {
                println!("ℹ️  osquery daemon was not running");
            }
        } else {
            // Unix: Kill osqueryd process
            let output = Command::new("pkill")
                .arg("osqueryd")
                .output()?;
            
            if output.status.success() {
                println!("✅ osquery daemon stopped");
            } else {
                println!("ℹ️  osquery daemon was not running");
            }
        }

        Ok(())
    }

    async fn restart(&self) -> anyhow::Result<()> {
        println!("🔄 Restarting osquery daemon...");
        self.stop().await?;
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        self.start().await?;
        Ok(())
    }
}

// Helper structures and functions (ported from surveilrctl, no UPT!)

struct DefaultPaths {
    base_dir: PathBuf,
    cert_path: PathBuf,
    secret_path: PathBuf,
}

fn get_default_paths() -> anyhow::Result<DefaultPaths> {
    let home_dir = match std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        Ok(path) => PathBuf::from(path),
        Err(_) => return Err(anyhow::anyhow!("Could not determine user home directory")),
    };

    let base_dir = home_dir.join(".surveilr").join("osquery");

    Ok(DefaultPaths {
        base_dir: base_dir.clone(),
        cert_path: base_dir.join("cert-prime.pem"),
        secret_path: base_dir.join("enroll-secret.txt"),
    })
}

fn get_osqueryd_binary() -> &'static str {
    if cfg!(windows) {
        "osqueryd.exe"
    } else {
        "osqueryd"
    }
}

async fn download_file(
    url: &str,
    file_path: &str,
    username: &Option<String>,
    password: &Option<String>,
) -> anyhow::Result<()> {
    let path = PathBuf::from(file_path);

    // Create directory if needed
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }

    // Download content using ureq (no more reqwest dependency)
    let mut request = ureq::get(url);
    
    if let (Some(username), Some(password)) = (username, password) {
        let auth = format!("{}:{}", username, password);
        let encoded = BASE64_STANDARD.encode(auth.as_bytes());
        request = request.set("Authorization", &format!("Basic {}", encoded));
    }
    
    let response = request.call()?;
    
    if response.status() != 200 {
        return Err(anyhow::anyhow!(
            "Failed to download from {}: HTTP status {}",
            url,
            response.status()
        ));
    }
    
    let mut bytes = Vec::new();
    response.into_reader().read_to_end(&mut bytes)?;
    std::fs::write(&path, &bytes)?;

    Ok(())
}