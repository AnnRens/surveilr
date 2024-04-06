use anyhow::Context;
use clap::Args;
use self_update::cargo_crate_version;
use serde::Serialize;

/// Update `surveilr` to latest or specific version
#[derive(Debug, Serialize, Args, Clone)]
pub struct UpgradeArgs {
    /// The version to update to. If not present, it defaults to the latest.
    #[arg(short, long)]
    pub version: Option<String>,
}

impl UpgradeArgs {
    pub async fn upgrade(&self) -> anyhow::Result<()> {
        let version = self.version.clone();

        tokio::task::spawn_blocking(move || {
            let version = match version {
                Some(ver) => ver,
                None => "".to_string(),
            };
            let status = self_update::backends::github::Update::configure()
                .repo_owner("opsfolio")
                .repo_name("releases.opsfolio.com")
                .bin_name("surveilr")
                .target_version_tag(&version)
                .current_version(cargo_crate_version!())
                .target("x86_64-unknown-linux-musl")
                .show_download_progress(true)
                .build()?
                .update()
                .with_context(|| "Failed to update surveilr")?;
            println!("Update status: `{}`!", status.version());

            Ok(())
        })
        .await?
    }
}
