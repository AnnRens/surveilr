use clap::{Args, Subcommand, ValueEnum};
use resource::AttachmentExtraction;
use resource_imap::{ImapConfig, ImapFilter, Microsoft365AuthServerConfig, Microsoft365Config};
use serde::Serialize;
const DEFAULT_STATEDB_FS_PATH: &str = "resource-surveillance.sqlite.db";

#[derive(Debug, Serialize, Clone, ValueEnum, Default)]
pub enum Microsoft365AuthMethod {
    AuthCode,
    #[default]
    DeviceCode,
    ClientCredential,
}

#[derive(Debug, Serialize, Args, Clone)]
pub struct Microsoft365ServiceArgs {
    /// Client ID of the application from MSFT Azure App Directory
    #[arg(short = 'i', long, env = "MICROSOFT_365_CLIENT_ID")]
    pub client_id: String,
    /// Client Secret of the application from MSFT Azure App Directory
    #[arg(short = 's', long, env = "MICROSOFT_365_CLIENT_SECRET")]
    pub client_secret: String,
    /// Tenant ID (required for ClientCredential mode)
    #[arg(short = 't', long, env = "MICROSOFT_365_TENANT_ID")]
    pub tenant_id: Option<String>,
    /// Mailbox email address to access (required for ClientCredential mode with application permissions)
    #[arg(long, env = "MICROSOFT_365_MAILBOX")]
    pub mailbox: Option<String>,
    /// The mode to generate an access_token. Default is 'DeviceCode'.
    #[arg(short = 'm', long)]
    pub mode: Microsoft365AuthMethod,
    /// Address to start the authentication server on, when using the `auth_code` mode for token generation.
    #[arg(
        short = 'a',
        long,
        default_value = "http://127.0.0.1:8000",
        env = "MICROSOFT_365_CLIENT_REDIRECT_URI"
    )]
    pub addr: Option<String>,
    /// Redirect URL. Base redirect URL path. It gets concatenated with the server address to form the full redirect url,
    /// when using the `auth_code` mode for token generation.
    #[arg(short = 'r', long, default_value = "/redirect")]
    pub redirect_uri: Option<String>,
    /// Port to bind the server to
    #[arg(short = 'p', long, default_value = "8000")]
    pub port: u16,
}

/// Email services that require oauth or a more complicated workflow
#[derive(Debug, Serialize, Subcommand, Clone)]
pub enum ServiceCommands {
    /// Microsoft 365 Credentials
    #[clap(name = "microsoft-365")]
    Microsoft365(Microsoft365ServiceArgs),
}

#[derive(Debug, Serialize, Clone, ValueEnum, Default)]
pub enum ImapMessageStatus {
    All,
    Unread,
    #[default]
    Read,
    Starred,
    Deleted,
    Draft,
}

#[derive(Debug, Serialize, Clone, ValueEnum, Default)]
pub enum ExtractAttachment {
    #[default]
    /// Pass "no" or omit to skip extracting attachments.
    No,
    /// Pass "yes" to extract to put into `ur_ingest_session_attachment table` only.
    Yes,
    /// Pass "uniform-resource" to put into both `ur_ingest_session_attachment`` table and `uniform_resource`` table
    UniformResource,
}

/// Ingest content from email boxes
/// When multiple filters (to, cc, bcc, subject, sent_on and status flags) are specified,
/// the result is the intersection of all the messages that match those filters. Or, in other words, only messages that match all the filters.
#[derive(Debug, Serialize, Args, Clone)]
pub struct IngestImapArgs {
    /// Load configuration from a saved profile
    #[arg(long)]
    pub profile: Option<String>,

    /// target SQLite database
    #[arg(short='d', long, default_value = DEFAULT_STATEDB_FS_PATH, default_missing_value = "always", env="SURVEILR_STATEDB_FS_PATH")]
    pub state_db_fs_path: String,

    /// one or more globs to match as SQL files and batch execute them in alpha order
    #[arg(short = 'I', long)]
    pub state_db_init_sql: Vec<String>,

    /// email address
    #[arg(short, long)]
    pub username: Option<String>,

    /// password to the email. mainly an app password.
    /// See the documentation on how to create an app password
    #[arg(short, long)]
    pub password: Option<String>,

    /// IMAP server address. e.g imap.gmail.com or outlook.office365.com
    #[arg(short = 'a', long)]
    pub server_addr: Option<String>,

    /// IMAP server port.
    #[arg(long, default_value = "993")]
    pub port: u16,

    /// Folder name to read from. Common names like "Inbox" are auto-normalized to "INBOX".
    /// Use "*" for all folders. Examples: "INBOX", "Inbox", "[Gmail]/Important", "Sample". 
    /// List available folders first if unsure.
    #[arg(short, long, default_value = "*")]
    pub folder: String,

    /// Status of the messages to be ingested.
    #[arg(short, long)]
    pub status: Option<ImapMessageStatus>,

    /// Maximum number of messages to be ingested.
    #[arg(short, long, default_value = "1000")]
    pub batch_size: u64,

    /// Extract Attachments.
    #[arg(short, long)]
    pub extract_attachments: Option<ExtractAttachment>,

    /// Display progress animation for emails downloading and processing
    #[arg(long, default_value = "false")]
    pub progress: bool,

    /// List available folders and exit (does not ingest emails)
    #[arg(long, default_value = "false")]
    pub list_folders: bool,

    /// Filter messages that contain the specified string in the SUBJECT field.
    #[arg(long)]
    pub subject: Option<String>,

    /// Filter messages that contain the specified string in the CC field.
    #[arg(long)]
    pub cc: Option<String>,

    /// Filter messages that contain the specified string in the BCC field.
    #[arg(long)]
    pub bcc: Option<String>,

    /// Messages that contain the specified string in the header or body of the message.
    #[arg(long)]
    pub filter_text: Option<String>,

    /// Filter messages that contain the specified string in the FROM field.
    #[arg(long)]
    pub from: Option<String>,

    /// Filter messages that contain the specified string in the TO field.
    #[arg(long)]
    pub to: Option<String>,

    /// Messages whose [RFC-2822] Date: header (disregarding time and timezone) is within the specified date.
    /// Note: the format must be like: 1-Feb-1994. Check this RFC (https://datatracker.ietf.org/doc/html/rfc2822) for more details.
    #[arg(long)]
    pub sent_on: Option<String>,

    /// Enable daemon mode to periodically poll for new emails
    #[arg(long)]
    pub watch: bool,

    /// Polling interval in cron format (e.g., "0 */5 * * * * *" for every 5 minutes)
    #[arg(long, default_value = "0 */5 * * * * *")]
    pub watch_interval: String,

    /// Convert email timestamps to local timezone (e.g., "Asia/Kolkata", "America/New_York", "UTC")
    #[arg(long)]
    pub local_timezone: Option<String>,

    /// Command line configuration for services that need extra authenctication to access emails.
    #[command(subcommand)]
    pub command: Option<ServiceCommands>,
}

impl From<IngestImapArgs> for ImapConfig {
    fn from(value: IngestImapArgs) -> Self {
        ImapConfig {
            username: value.username,
            password: value.password,
            addr: value.server_addr,
            port: value.port,
            folder: value.folder,
            mailboxes: vec![],
            batch_size: value.batch_size,
            extract_attachments: {
                if let Some(method) = value.extract_attachments {
                    match method {
                        ExtractAttachment::No => AttachmentExtraction::Skip,
                        ExtractAttachment::Yes => AttachmentExtraction::AttachmentTable,
                        ExtractAttachment::UniformResource => AttachmentExtraction::UniformResource,
                    }
                } else {
                    AttachmentExtraction::Skip
                }
            },
            progress: value.progress,
            status: {
                value.status.map(|status| match status {
                    ImapMessageStatus::All => resource_imap::MailStatus::All,
                    ImapMessageStatus::Read => resource_imap::MailStatus::Read,
                    ImapMessageStatus::Unread => resource_imap::MailStatus::Unread,
                    ImapMessageStatus::Starred => resource_imap::MailStatus::Starred,
                    ImapMessageStatus::Deleted => resource_imap::MailStatus::Deleted,
                    ImapMessageStatus::Draft => resource_imap::MailStatus::Draft,
                })
            },
            filters: {
                let filter = ImapFilter {
                    subject: value.subject,
                    to: value.to,
                    cc: value.cc,
                    bcc: value.bcc,
                    filter_text: value.filter_text,
                    sent_on: value.sent_on,
                    from: value.from,
                };
                Some(filter)
            },
            microsoft365: {
                if let Some(service_cmds) = value.command {
                    match service_cmds {
                        ServiceCommands::Microsoft365(config) => {
                            let (server, redirect_uri) = match (config.addr, config.redirect_uri) {
                                (Some(a), Some(r)) => {
                                    let full_redirect_url = format!("{a}{r}");
                                    let server_config = Microsoft365AuthServerConfig {
                                        addr: a,
                                        base_url: r,
                                        port: config.port,
                                    };
                                    (Some(server_config), Some(full_redirect_url))
                                }
                                _ => (None, None),
                            };

                            let msft_config = Microsoft365Config {
                                client_id: config.client_id,
                                client_secret: config.client_secret,
                                tenant_id: config.tenant_id,
                                mailbox: config.mailbox,
                                redirect_uri,
                                mode: {
                                    match config.mode {
                                        Microsoft365AuthMethod::AuthCode => {
                                            resource_imap::TokenGenerationMethod::AuthCode
                                        }
                                        Microsoft365AuthMethod::DeviceCode => {
                                            resource_imap::TokenGenerationMethod::DeviceCode
                                        }
                                        Microsoft365AuthMethod::ClientCredential => {
                                            resource_imap::TokenGenerationMethod::ClientCredential
                                        }
                                    }
                                },
                                auth_server: server,
                            };
                            Some(msft_config)
                        }
                    }
                } else {
                    None
                }
            },
            local_timezone: value.local_timezone,
        }
    }
}
