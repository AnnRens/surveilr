use anyhow::{Context, Result};
use clap::Args;
use self_update::cargo_crate_version;
use serde::Serialize;
use std::env;

/// Update `surveilr` to latest or specific version
#[derive(Debug, Serialize, Args, Clone)]
pub struct UpgradeArgs {
    /// The version to update to. If not present, it defaults to the latest.
    #[arg(short, long)]
    pub version: Option<String>,
    /// Skip confirmation
    #[arg(short, long, default_value = "false")]
    pub yes: bool,
    /// An optional Github autehntication token to authenticate requests or to prevent rate limiting
    #[arg(short, long, env = "GITHUB_TOKEN")]
    pub token: Option<String>,
}

impl UpgradeArgs {
    pub async fn upgrade(&self) -> Result<()> {
        let version = self.version.clone();
        let token = self.token.clone();
        let no_confirm = self.yes;

        let target = match env::consts::OS {
            "linux" => "x86_64-unknown-linux-musl",
            "windows" => "x86_64-unknown-windows-gnu",
            "macos" => "x86_64-apple-darwin",
            other => return Err(anyhow::anyhow!("Unsupported OS: {}", other)),
        };

        tokio::task::spawn_blocking(move || {
            let mut update = self_update::backends::github::Update::configure();
            update
                .repo_owner("opsfolio")
                .repo_name("releases.opsfolio.com")
                .bin_name("surveilr")
                .current_version(cargo_crate_version!())
                .target(target)
                .no_confirm(no_confirm)
                .show_download_progress(true);

            if let Some(ref ver) = version {
                update.target_version_tag(ver);
            }

            if let Some(ref auth_token) = token {
                update.auth_token(auth_token);
            }

            let status = update.build()?.update();

            match status {
                Ok(status) => {
                    println!("Update status: `{}`!", status.version());
                    Ok(())
                }
                Err(e) => {
                    if let Some(version) = version {
                        if e.to_string().contains("NotFound") {
                            Err(anyhow::anyhow!("Version {} not found.", version))
                        } else {
                            Err(e).with_context(|| "Failed to update surveilr")
                        }
                    } else {
                        Err(e).with_context(|| "Failed to update surveilr")
                    }
                }
            }
        })
        .await?
    }
}
