use async_trait::async_trait;
use resource::{Attachment, AttachmentExtraction};
use serde::{Deserialize, Serialize};
use tracing::debug;

mod default_imap_service;
pub mod elaboration;
mod msft;

pub use default_imap_service::MailStatus;
pub use msft::{Microsoft365AuthServerConfig, Microsoft365Config, TokenGenerationMethod};

use crate::{default_imap_service::DefaultImapService, msft::MicrosoftImapResource};

#[async_trait]
pub trait ImapResource {
    // Checks if progress is enabled
    fn progress(&mut self) -> bool;
    /// Initiate the IMAP Client, perform necessary login
    async fn init(&mut self) -> anyhow::Result<()>;
    /// List all available folders in the mailbox
    async fn folders(&mut self) -> anyhow::Result<Vec<String>>;
    /// Get all folders as described by the user, i.e. the `--f` argument
    async fn specified_folders(&mut self, folder_pattern: &str) -> anyhow::Result<Vec<Folder>>;
    /// Get messages in that folder
    async fn process_messages_in_folder(&mut self, folder: &mut Folder) -> anyhow::Result<()>;
    /// Get messages in that folder newer than the specified date (incremental)
    async fn process_messages_in_folder_since(&mut self, folder: &mut Folder, since_date: &str) -> anyhow::Result<()>;
    /// Username of the IMAP server
    fn username(&mut self) -> String;
}

#[derive(Serialize, Deserialize, Debug)]
pub struct EmailResource {
    pub subject: String,
    pub from: String,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub references: Vec<String>,
    in_reply_to: Option<String>,
    pub message_id: String,
    pub to: Vec<String>,
    pub date: String,
    pub local_date: Option<String>, // Converted to local timezone
    pub text_plain: Vec<String>,
    pub text_html: Vec<String>,
    pub raw_text: String,
    pub raw_json: String,
    #[serde(skip)]
    pub attachments: Option<Vec<Attachment>>,
    pub status: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImapFilter {
    pub subject: Option<String>,
    pub to: Option<String>,
    pub cc: Option<String>,
    pub bcc: Option<String>,
    pub filter_text: Option<String>,
    pub sent_on: Option<String>,
    pub from: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ImapConfig {
    pub username: Option<String>,
    pub password: Option<String>,
    pub addr: Option<String>,
    pub port: u16,
    pub folder: String,
    pub mailboxes: Vec<String>,
    pub batch_size: u64,
    pub extract_attachments: AttachmentExtraction,
    pub microsoft365: Option<Microsoft365Config>,
    pub progress: bool,
    pub status: Option<MailStatus>,
    pub filters: Option<ImapFilter>,
    pub local_timezone: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Folder {
    pub name: String,
    pub metadata: serde_json::Value,
    pub messages: Vec<EmailResource>,
}

impl From<String> for Folder {
    fn from(value: String) -> Self {
        Folder {
            name: value,
            metadata: serde_json::Value::Null,
            messages: vec![],
        }
    }
}

impl Folder {
    pub fn metadata(&mut self, value: serde_json::Value) {
        self.metadata = value
    }

    pub fn messages(&mut self, msgs: Vec<EmailResource>) {
        self.messages = msgs
    }
}

pub async fn imap(config: &ImapConfig) -> anyhow::Result<Box<dyn ImapResource>> {
    debug!("{config:#?}");

    Ok(match &config.microsoft365 {
        Some(microsoft) => {
            let mut msft_resource = MicrosoftImapResource::new(
                &microsoft.client_id,
                &microsoft.client_secret,
                microsoft.mode.clone(),
                config,
            );
            msft_resource.server(microsoft.auth_server.clone());
            msft_resource.redirect_uri(microsoft.redirect_uri.clone());
            msft_resource.tenant_id(microsoft.tenant_id.clone());
            msft_resource.mailbox(microsoft.mailbox.clone());

            Box::new(msft_resource)
        }
        None => Box::new(DefaultImapService::new(config.clone())),
    })
}
