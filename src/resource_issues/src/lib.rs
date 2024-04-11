// pub trait IssueResourceProvider {
//     // Checks if progress is enabled
//     fn progress(&mut self) -> bool;
//     /// Initiate the provider resource, perform necessary login
//     async fn init(&mut self) -> anyhow::Result<()>;
//     /// List all available folders in the mailbox
//     async fn folders(&mut self) -> anyhow::Result<Vec<String>>;
//     /// Get all folders as described by the user, i.e. the `--f` argument
//     async fn specified_folders(&mut self, folder_pattern: &str) -> anyhow::Result<Vec<Folder>>;
//     /// Get messages in that folder
//     async fn process_messages_in_folder(&mut self, folder: &mut Folder) -> anyhow::Result<()>;
//     /// Username of the IMAP server
//     fn username(&mut self) -> String;
// }

use anyhow::Context;
use octocrab::models;

#[derive(Debug, Clone)]
pub struct IssueProviderConfig {
    pub org: String,
    pub token: Option<String>,
    pub repo: String,
}

pub async fn provide(config: &IssueProviderConfig) -> anyhow::Result<()> {
    let mut builder = octocrab::Octocrab::builder();

    if let Some(token) = &config.token {
        builder = builder.personal_token(token.clone());
    }
    let crab = builder
        .build()
        .with_context(|| "[ingest issues]: Failed to create gihub builder".to_string())?;

    let page = crab
        .issues(&config.org, &config.repo)
        .list()
        .per_page(3)
        .send()
        .await
        .with_context(|| "[ingest issues]: Issues page builder".to_string())?;

    let results = crab.all_pages::<models::issues::Issue>(page).await?;
    println!("{results:#?}");
    
    Ok(())
}
