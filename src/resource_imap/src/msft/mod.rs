use anyhow::anyhow;
use async_trait::async_trait;
use graph_rs_sdk::oauth::{AccessToken, OAuth};
use indicatif::{ProgressBar, ProgressStyle};
use serde::{Deserialize, Serialize};
use std::{fmt::Display, sync::Arc};
use tokio::sync::{mpsc, Mutex};
use tracing::warn;
use resource::AttachmentExtraction;

use crate::{Folder, ImapConfig, ImapResource};

use self::emails::MsftGraphApiEmail;

mod auth_code;
mod client_credential;
mod device_code;
mod emails;

/// The method for retrieving the access token.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TokenGenerationMethod {
    /// Use the device code, that is, authenticate through another device.
    /// https://learn.microsoft.com/en-us/azure/active-directory/develop/v2-oauth2-device-code
    DeviceCode,
    /// Utilize a redirect url to get the access token
    AuthCode,
    /// Non-interactive authentication using client credentials (requires tenant_id)
    ClientCredential,
}

impl Display for TokenGenerationMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenGenerationMethod::AuthCode => f.write_str("auth code grant"),
            TokenGenerationMethod::DeviceCode => f.write_str("device code"),
            TokenGenerationMethod::ClientCredential => f.write_str("client credentials"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Microsoft365AuthServerConfig {
    /// Address to bind the server to
    pub addr: String,
    /// Base redirect url. Defaults to `/redirect`
    pub base_url: String,
    /// Port to start the server on
    pub port: u16,
}

/// Using the Graph API
#[derive(Debug, Clone)]
pub struct MicrosoftImapResource {
    /// Client ID of the application from MSFT Azure App Directory
    client_id: String,
    /// Client Secret of the application from MSFT Azure App Directory
    client_secret: String,
    /// Tenant ID (required for ClientCredential mode)
    tenant_id: Option<String>,
    /// Mailbox email address (for ClientCredential mode)
    mailbox: Option<String>,
    /// An optional redirect URL for `access_token` generation when using the AuthCode mode
    redirect_uri: Option<String>,
    /// The mode to generate an access_token. Default is 'DeviceCode'.
    mode: TokenGenerationMethod,
    /// Address to start the authentication server on. Used by the redirect_uri
    auth_server: Option<Microsoft365AuthServerConfig>,
    /// Access Token
    access_token: Option<AccessToken>,
    /// MAIL API Client
    mail_api_client: Option<MsftGraphApiEmail>,
    /// Extract Attachments
    extract_attachments: AttachmentExtraction,
    batch_size: usize,
    progress: Option<ProgressBar>,
}

impl MicrosoftImapResource {
    pub fn new(id: &str, secret: &str, mode: TokenGenerationMethod, config: &ImapConfig) -> Self {
        MicrosoftImapResource {
            client_id: id.to_string(),
            client_secret: secret.to_string(),
            tenant_id: None,
            mailbox: None,
            redirect_uri: None,
            mode,
            auth_server: None,
            access_token: None,
            mail_api_client: None,
            batch_size: config.batch_size as usize,
            extract_attachments: config.extract_attachments,
            progress: if config.progress {
                Some(ProgressBar::new_spinner())
            } else {
                None
            },
        }
    }

    pub fn redirect_uri(&mut self, uri: Option<String>) -> &mut MicrosoftImapResource {
        self.redirect_uri = uri;
        self
    }

    pub fn server(
        &mut self,
        config: Option<Microsoft365AuthServerConfig>,
    ) -> &mut MicrosoftImapResource {
        self.auth_server = config;
        self
    }

    pub fn tenant_id(&mut self, tenant_id: Option<String>) -> &mut MicrosoftImapResource {
        self.tenant_id = tenant_id;
        self
    }

    pub fn mailbox(&mut self, mailbox: Option<String>) -> &mut MicrosoftImapResource {
        self.mailbox = mailbox;
        self
    }

    fn update_progress(&mut self, message: String, style: bool) -> anyhow::Result<()> {
        if let Some(spinner) = &self.progress {
            spinner.set_message(message);
            if style {
                spinner.set_style(
                    ProgressStyle::default_spinner()
                        .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
                        .template("{spinner:.blue} {msg}")?,
                );
            }
        }
        Ok(())
    }

    fn oauth_client(&self) -> OAuth {
        let mut oauth = OAuth::new();
        oauth
            .client_id(&self.client_id)
            .add_scope("files.read")
            .add_scope("Mail.Read")
            .add_scope("User.Read")
            .add_scope("offline_access")
            .access_token_url("https://login.microsoftonline.com/common/oauth2/v2.0/token")
            .refresh_token_url("https://login.microsoftonline.com/common/oauth2/v2.0/token");

        match self.mode {
            TokenGenerationMethod::AuthCode => {
                if self.auth_server.is_some() {
                    // can safely unwrap here
                    let server_config = self.auth_server.as_ref().unwrap();
                    oauth
                        .client_secret(&self.client_secret)
                        .authorize_url(
                            "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
                        )
                        .response_type("code")
                        .redirect_uri(&format!("{}{}", server_config.addr, server_config.base_url));
                } else {
                    warn!("The authenctication mode is auth code grant, but no server config was supplied");
                }
            }
            TokenGenerationMethod::DeviceCode => {
                oauth.authorize_url(
                    "https://login.microsoftonline.com/common/oauth2/v2.0/devicecode",
                );
            }
            TokenGenerationMethod::ClientCredential => {
                // Client credentials flow doesn't use the graph_rs_sdk OAuth client
                // Token acquisition is handled directly via HTTP request
            }
        };
        oauth
    }
}

#[async_trait]
impl ImapResource for MicrosoftImapResource {
    async fn init(&mut self) -> anyhow::Result<()> {
        let access_token = match self.mode {
            TokenGenerationMethod::AuthCode => {
                if let Some(auth_server) = &self.auth_server {
                    let (tx, mut rx) = mpsc::channel::<AccessToken>(32);
                    let client = self.oauth_client();
                    let auth_server = auth_server.clone();

                    tokio::spawn(async move {
                        auth_code::init_server(client, tx, auth_server.port).await;
                    });

                    rx.recv()
                        .await
                        .ok_or_else(|| anyhow!("Failed to receive access token"))?
                } else {
                    return Err(anyhow!("Server config absent"));
                }
            }
            TokenGenerationMethod::ClientCredential => {
                // Build config for client credentials flow
                let config = Microsoft365Config {
                    client_id: self.client_id.clone(),
                    client_secret: self.client_secret.clone(),
                    tenant_id: self.tenant_id.clone(),
                    mailbox: self.mailbox.clone(),
                    redirect_uri: None,
                    mode: TokenGenerationMethod::ClientCredential,
                    auth_server: None,
                };

                client_credential::get_access_token(&config)
                    .await
                    .map_err(|err| anyhow!("Client credentials authentication failed: {err}"))?
            }
            TokenGenerationMethod::DeviceCode => {
                device_code::init(Arc::new(Mutex::new(self.oauth_client())))
                    .await
                    .map_err(|err| anyhow!("{err}"))?
            }
        };

        self.mail_api_client = Some(MsftGraphApiEmail::new(
            &access_token,
            self.extract_attachments,
            self.mailbox.clone(),
        ));
        self.access_token = Some(access_token);

        Ok(())
    }

    fn username(&mut self) -> String {
        self.client_id.to_string()
    }

    async fn folders(&mut self) -> anyhow::Result<Vec<String>> {
        let client = self
            .mail_api_client
            .as_ref()
            .expect("Msft API client should be present");
        client.folders().await
    }

    async fn specified_folders(&mut self, folder_pattern: &str) -> anyhow::Result<Vec<Folder>> {
        let client = self
            .mail_api_client
            .as_ref()
            .expect("Msft API client should be present");
        client.specified_folders(folder_pattern).await
    }

    async fn process_messages_in_folder(&mut self, folder: &mut Folder) -> anyhow::Result<()> {
        let folder_name = folder.name.replace(' ', "");
        let client = self
            .mail_api_client
            .as_ref()
            .expect("Email client should be present")
            .clone();
        let total_messages_to_fetch = self.batch_size;

        let mut all_messages = Vec::new();
        let mut total_fetched = 0;

        while total_fetched < total_messages_to_fetch {
            let remaining = total_messages_to_fetch - total_fetched;
            let next_batch_size = std::cmp::min(remaining, 1000);

            let progress_message =
                format!("Fetching {next_batch_size} messages from {folder_name}");
            self.update_progress(progress_message, false)?;

            let messages = client
                .messages(&folder_name, next_batch_size, total_fetched)
                .await?;

            if let Some(spinner) = &self.progress {
                spinner.inc(1);
            }

            if messages.is_empty() {
                break;
            }

            let messages_len = messages.len();
            all_messages.extend(messages);
            total_fetched += messages_len;

            if messages_len < next_batch_size {
                break;
            }
        }

        if let Some(spinner) = &self.progress {
            spinner.finish_with_message(format!(
                "Fetched {} from {} folder successfully",
                all_messages.len(),
                folder_name
            ));
        }

        folder.messages(all_messages);

        Ok(())
    }

    async fn process_messages_in_folder_since(&mut self, folder: &mut Folder, _since_date: &str) -> anyhow::Result<()> {
        // For Microsoft Graph API, we would need to implement date filtering
        // For now, fall back to the regular method as Microsoft Graph has different date filtering mechanisms
        warn!("Incremental ingestion for Microsoft 365 not yet implemented, performing full scan");
        self.process_messages_in_folder(folder).await
    }

    fn progress(&mut self) -> bool {
        self.progress.is_some()
    }
}

/// Credentials for Microsoft Graph API.
/// Enabling `surveilr` to get an `access_token` on behalf of the user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Microsoft365Config {
    /// Client ID of the application from MSFT Azure App Directory
    pub client_id: String,
    /// Client Secret of the application from MSFT Azure App Directory
    pub client_secret: String,
    /// Tenant ID (required for ClientCredential mode)
    pub tenant_id: Option<String>,
    /// Mailbox email address (required for ClientCredential mode with application permissions)
    pub mailbox: Option<String>,
    /// An optional redirect URL for `access_token` generation when using the AuthCode mode
    pub redirect_uri: Option<String>,
    /// The mode to generate an access_token. Default is 'DeviceCode'.
    pub mode: TokenGenerationMethod,
    /// Address to start the authentication server on. Used by the redirect_uri
    pub auth_server: Option<Microsoft365AuthServerConfig>,
}

// pub async fn retrieve_emails(
//     msft_365_config: &Microsoft365Config,
//     imap_config: &mut ImapConfig,
//     elaboration: &mut ImapElaboration,
// ) -> anyhow::Result<Vec<Folder>> {
//     emails::fetch_emails_from_graph_api(&access_token, imap_config, elaboration)
//         .await
//         .with_context(|| "[ingest_imap]: microsoft_365. Failed to fetch emails from graph api")
// }
