use anyhow::{anyhow, Context};
use async_imap::{
    types::{Fetch, Flag, Mailbox},
    Session,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use futures_util::TryStreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use mail_parser::{Message, MessageParser, MimeHeaders, PartType};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::{
    fmt::{Debug, Display},
    sync::Arc,
    time::Duration,
};
use tokio::net::TcpStream;
use tokio_rustls::{
    client::TlsStream,
    rustls::{ClientConfig, RootCertStore},
};
use tokio_rustls::{rustls::crypto::aws_lc_rs, TlsConnector};

use tracing::{debug, info};

use crate::{Attachment, EmailResource, Folder, ImapConfig, ImapFilter, ImapResource};
use resource::AttachmentExtraction;

#[async_trait]
trait SessionAbstraction: Debug + Send + Sync {
    async fn list_folders(
        &mut self,
        ref_name: Option<&str>,
        folder_pattern: Option<&str>,
    ) -> anyhow::Result<Vec<String>>;
    async fn select_folder(&mut self, folder_name: &str) -> anyhow::Result<Mailbox>;
    async fn fetch_messages_from_folder(&mut self, query: &str, batch_limit: u64) -> anyhow::Result<Vec<Fetch>>;
    async fn specified_folders(
        &mut self,
        ref_name: Option<&str>,
        folder_pattern: Option<&str>,
    ) -> anyhow::Result<Vec<Folder>>;
    async fn fetch_recent_messages(&mut self, batch_size: u64) -> anyhow::Result<Vec<Fetch>>;
    async fn fetch_recent_messages_with_status(&mut self, batch_size: u64, status: Option<&MailStatus>) -> anyhow::Result<Vec<Fetch>>;
}

#[derive(Debug)]
struct SessionHolder {
    session: Session<TlsStream<TcpStream>>,
}

#[async_trait]
impl SessionAbstraction for SessionHolder {
    async fn list_folders(
        &mut self,
        ref_name: Option<&str>,
        folder_pattern: Option<&str>,
    ) -> anyhow::Result<Vec<String>> {
        let mailboxes = self.session.list(ref_name, folder_pattern).await?;
        let mailboxes: Vec<_> = mailboxes.try_collect().await?;
        Ok(mailboxes.iter().map(|m| m.name().to_string()).collect())
    }

    async fn specified_folders(
        &mut self,
        ref_name: Option<&str>,
        folder_pattern: Option<&str>,
    ) -> anyhow::Result<Vec<Folder>> {
        let mailboxes = self.session.list(ref_name, folder_pattern).await?;
        let mailboxes: Vec<_> = mailboxes.try_collect().await?;
        Ok(mailboxes
            .into_iter()
            .map(|m| Folder::from(m.name().to_string()))
            .collect())
    }

    async fn select_folder(&mut self, folder_name: &str) -> anyhow::Result<Mailbox> {
        Ok(self.session.select(folder_name).await?)
    }

    // TODO: add error message on how to select the errors  
    async fn fetch_messages_from_folder(&mut self, query: &str, batch_limit: u64) -> anyhow::Result<Vec<Fetch>> {
        let sequence_numbers = self.session.search(query).await?;
        let mut seq_nums: Vec<_> = sequence_numbers.into_iter().collect();

        if seq_nums.is_empty() {
            return Ok(Vec::new());
        }

        // Sort sequence numbers and take the most recent ones (highest seq = newest messages)
        seq_nums.sort_unstable();
        let batch_limit = batch_limit as usize;
        
        let recent_seqs: Vec<String> = if seq_nums.len() > batch_limit {
            let selected_seqs: Vec<u32> = seq_nums.clone().into_iter()
                .rev()  // Reverse to get highest sequence numbers first (most recent)
                .take(batch_limit)  // Take only the batch_limit count
                .collect();
            selected_seqs.into_iter().map(|v| format!("{v}")).collect()
        } else {
            seq_nums.into_iter().map(|v| format!("{v}")).collect()
        };

        let messsages_stream = self
            .session
            .fetch(&recent_seqs.join(","), "(FLAGS BODY.PEEK[])")
            .await?;
        let messages: Vec<Fetch> = messsages_stream.try_collect().await?;
        Ok(messages)
    }
    
    async fn fetch_recent_messages(&mut self, batch_size: u64) -> anyhow::Result<Vec<Fetch>> {
        // Use sequence numbers which are guaranteed to be chronological
        // Get message count from currently selected folder instead of hardcoding INBOX
        let all_uids = self.session.search("ALL").await?;
        let total_messages = all_uids.len();
        
        if total_messages == 0 {
            return Ok(Vec::new());
        }
        
        // Calculate the range for the most recent messages using sequence numbers
        let batch_size = std::cmp::min(batch_size as usize, total_messages);
        let start_seq = if total_messages > batch_size {
            total_messages - batch_size + 1
        } else {
            1
        };
        let end_seq = total_messages;
        
        // Fetch using sequence numbers (not UIDs) - this guarantees chronological order
        let sequence_range = format!("{}:{}", start_seq, end_seq);
        let messages_stream = self
            .session
            .fetch(&sequence_range, "(FLAGS BODY.PEEK[])")
            .await?;
        Ok(messages_stream.try_collect().await?)
    }
    
    async fn fetch_recent_messages_with_status(&mut self, batch_size: u64, status: Option<&MailStatus>) -> anyhow::Result<Vec<Fetch>> {
        // Use sequence numbers which are guaranteed to be chronological
        // Get message count from currently selected folder instead of hardcoding INBOX
        let all_uids = self.session.search("ALL").await?;
        let total_messages = all_uids.len();
        
        if total_messages == 0 {
            return Ok(Vec::new());
        }
        
        // Calculate the range for the most recent messages using sequence numbers
        let batch_size = std::cmp::min(batch_size as usize, total_messages);
        let start_seq = if total_messages > batch_size {
            total_messages - batch_size + 1
        } else {
            1
        };
        let end_seq = total_messages;
        
        // Apply status filter if provided
        if let Some(status) = status {
            match status {
                MailStatus::All => {
                    // No filtering, use sequence range directly
                    let sequence_range = format!("{start_seq}:{end_seq}");
                    let messages_stream = self.session.fetch(&sequence_range, "(FLAGS BODY.PEEK[])").await?;
                    return Ok(messages_stream.try_collect().await?);
                }
                _ => {
                    // For status filtering, we need a different approach:
                    // 1. Get recent messages by sequence number first
                    // 2. Then filter by status flags from the fetched messages
                    let sequence_range = format!("{start_seq}:{end_seq}");
                    let messages_stream = self.session.fetch(&sequence_range, "(FLAGS BODY.PEEK[])").await?;
                    let all_messages: Vec<Fetch> = messages_stream.try_collect().await?;
                    
                    // Filter messages based on their flags
                    let mut filtered_messages = Vec::new();
                    for message in all_messages {
                        let flags: Vec<_> = message.flags().collect();
                        let matches_status = match status {
                            MailStatus::Read => flags.iter().any(|f| matches!(f, async_imap::types::Flag::Seen)),
                            MailStatus::Unread => !flags.iter().any(|f| matches!(f, async_imap::types::Flag::Seen)),
                            MailStatus::Starred => flags.iter().any(|f| matches!(f, async_imap::types::Flag::Flagged)),
                            MailStatus::Deleted => flags.iter().any(|f| matches!(f, async_imap::types::Flag::Deleted)),
                            MailStatus::Draft => flags.iter().any(|f| matches!(f, async_imap::types::Flag::Draft)),
                            MailStatus::All => true, // Already handled above
                        };
                        
                        if matches_status {
                            filtered_messages.push(message);
                        }
                    }
                    
                    return Ok(filtered_messages);
                }
            }
        }
        
        // No status filter, use sequence range directly
        let sequence_range = format!("{start_seq}:{end_seq}");
        let messages_stream = self.session.fetch(&sequence_range, "(FLAGS BODY.PEEK[])").await?;
        Ok(messages_stream.try_collect().await?)
    }
}


impl Default for MailStatus {
    fn default() -> Self {
        Self::Unread
    }
}

#[derive(Debug, Serialize, Clone, Deserialize)]
pub enum MailStatus {
    All,
    Unread,
    Read,
    Starred,
    Deleted,
    Draft,
}

impl MailStatus {
    fn to_flag(&self) -> String {
        let flag = match self {
            MailStatus::All => "ALL",
            MailStatus::Read => "SEEN",
            MailStatus::Starred => "FLAGGED",
            MailStatus::Unread => "UNSEEN",  // UNSEEN is the correct IMAP flag for unread messages
            MailStatus::Deleted => "DELETED",
            MailStatus::Draft => "DRAFT",
        };
        flag.to_string()
    }
}

impl From<String> for MailStatus {
    fn from(value: String) -> Self {
        match value.to_lowercase().as_str() {
            "seen" => MailStatus::Read,
            "flagged" => MailStatus::Starred,
            "recent" => MailStatus::Unread,
            "deleted" => MailStatus::Deleted,
            "draft" => MailStatus::Draft,
            _ => MailStatus::All,
        }
    }
}

impl From<Flag<'_>> for MailStatus {
    fn from(value: Flag) -> Self {
        match value {
            Flag::Answered => MailStatus::Read,
            Flag::Deleted => MailStatus::Deleted,
            Flag::Draft => MailStatus::Draft,
            Flag::Flagged => MailStatus::Starred,
            Flag::Seen => MailStatus::Read,
            Flag::Recent => MailStatus::Unread,
            _ => MailStatus::All,
        }
    }
}

impl Display for MailStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MailStatus::All => f.write_str("ALL"),
            MailStatus::Read => f.write_str("READ"),
            MailStatus::Starred => f.write_str("STARRED"),
            MailStatus::Unread => f.write_str("UNREAD"),
            MailStatus::Deleted => f.write_str("DELETED"),
            MailStatus::Draft => f.write_str("DRAFT"),
        }
    }
}

/// This is the default IMAP service that utilizes the `rust-imap` library
#[derive(Debug)]
pub struct DefaultImapService {
    username: String,
    password: String,
    addr: String,
    port: u16,
    batch_size: u64,
    extract_attachments: AttachmentExtraction,
    session: Option<Box<dyn SessionAbstraction>>,
    // session: Option<Session<TlsStream<TcpStream>>>,
    progress: Option<ProgressBar>,
    status: Option<MailStatus>,
    filter: Option<ImapFilter>,
    local_timezone: Option<String>,
}

impl DefaultImapService {
    pub fn new(value: ImapConfig) -> Self {
        DefaultImapService {
            username: value.username.expect("Expected username"),
            password: value.password.expect("Expected Password"),
            addr: value.addr.expect("Failed to get address"),
            port: value.port,
            batch_size: value.batch_size,
            extract_attachments: value.extract_attachments,
            session: None,
            status: value.status,
            filter: value.filters,
            local_timezone: value.local_timezone,
            progress: if value.progress {
                Some(ProgressBar::new_spinner())
            } else {
                None
            },
        }
    }

    fn session_mut(&mut self) -> &mut Box<dyn SessionAbstraction> {
        self.session.as_mut().expect("Session is not initialized")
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

    fn parse_addresses(addr: Option<&mail_parser::Address>) -> Vec<String> {
        match addr {
            None => vec![],
            Some(addrs) => addrs
                .clone()
                .into_list()
                .iter()
                .map(|a| {
                    a.address()
                        .as_ref()
                        .map_or("".to_string(), ToString::to_string)
                })
                .collect(),
        }
    }

    fn extract_attachments_recursive(message: &Message, attachments: &mut Vec<Attachment>) {
        for attachment in message.attachments() {
            if !attachment.is_message() {
                let name = attachment
                    .attachment_name()
                    .unwrap_or("Untitled")
                    .to_string();
                let file_type = attachment
                    .content_type()
                    .map(|ct| ct.c_type.to_string())
                    .unwrap_or_else(|| ".txt".to_string());
                // println!("{file_type}");
                let content = attachment.contents();
                attachments.push(Attachment {
                    content: Some(content.to_vec()),
                    name: Some(name),
                    uri: "".to_string(),
                    nature: Some(file_type),
                    size: Some(content.len()),
                    checksum: {
                        let mut hasher = Sha1::new();
                        hasher.update(content);
                        Some(format!("{:x}", hasher.finalize()))
                    },
                });
            } else if let Some(inner_message) = attachment.message() {
                Self::extract_attachments_recursive(inner_message, attachments);
            }
        }
    }

    fn extract_attachments(message: &Message) -> Vec<Attachment> {
        let mut attachments = Vec::new();
        Self::extract_attachments_recursive(message, &mut attachments);
        attachments
    }

    /// Convert email date to local timezone if specified
    fn convert_to_local_timezone(original_date: &str, target_timezone: Option<&str>) -> Option<String> {
        if let Some(tz_str) = target_timezone {
            // Parse the original RFC822 date
            if let Ok(dt) = DateTime::parse_from_rfc2822(original_date) {
                // Parse target timezone
                if let Ok(target_tz) = tz_str.parse::<Tz>() {
                    // Convert to target timezone
                    let local_dt = dt.with_timezone(&target_tz);
                    return Some(local_dt.to_rfc2822());
                }
            }
            // Fallback: try RFC3339 format
            if let Ok(dt) = DateTime::parse_from_rfc3339(original_date) {
                if let Ok(target_tz) = tz_str.parse::<Tz>() {
                    let local_dt = dt.with_timezone(&target_tz);
                    return Some(local_dt.to_rfc2822());
                }
            }
        }
        None
    }

    fn convert_to_email_resource(
        message: &Fetch,
        extract_attachments: AttachmentExtraction,
        local_timezone: Option<&str>,
    ) -> anyhow::Result<EmailResource> {
        let flags = message.flags().collect::<Vec<_>>();

        let body = message
            .body()
            .ok_or_else(|| anyhow!("Message did not have a body"))?;

        let message = MessageParser::default()
            .parse(body)
            .ok_or_else(|| anyhow!("Failed to parse email message"))?;

        // println!("attachment=={}", message.attachment_count());

        let email_date = message.date().map(|d| {
            // Preserve the original timezone and format to avoid timezone conversion issues
            d.to_rfc822()
        }).unwrap_or_else(|| {
            // Fallback to current UTC time in RFC822 format if no date is found
            Utc::now().to_rfc2822()
        });

        // Convert to local timezone if specified
        let local_date = Self::convert_to_local_timezone(&email_date, local_timezone);
        
        let email_subject = message.subject().unwrap_or_default().to_string();

        let email = EmailResource {
            subject: email_subject,
            from: message
                .from()
                .map(|addresses| {
                    addresses
                        .first()
                        .unwrap()
                        .address
                        .clone()
                        .unwrap_or_default()
                })
                .unwrap_or_default()
                .to_string(),
            cc: Self::parse_addresses(message.cc()),
            bcc: Self::parse_addresses(message.bcc()),
            references: vec![],
            in_reply_to: None,
            message_id: message.message_id().unwrap_or_default().to_string(),
            to: Self::parse_addresses(message.to()),
            date: email_date,
            local_date,
            text_plain: {
                message
                    .text_bodies()
                    .map(|s| match &s.body {
                        PartType::Text(txt) => txt.to_string(),
                        _ => "".to_string(),
                    })
                    .collect()
            },
            text_html: {
                message
                    .html_bodies()
                    .map(|s| match &s.body {
                        PartType::Html(html) => html.to_string(),
                        _ => "".to_string(),
                    })
                    .collect()
            },
            raw_text: String::from_utf8_lossy(message.raw_message()).into_owned(),
            raw_json: serde_json::to_string(&message)?,
            status: {
                let mut statuses: Vec<String> = flags
                    .into_iter()
                    .map(|f| MailStatus::from(f).to_string())
                    .collect();
                
                // If no flags (empty), this is an UNSEEN message  
                if statuses.is_empty() {
                    statuses.push("UNREAD".to_string());
                }
                
                statuses
            },
            attachments: match extract_attachments {
                AttachmentExtraction::Skip => None,
                AttachmentExtraction::AttachmentTable | AttachmentExtraction::UniformResource => {
                    Some(Self::extract_attachments(&message))
                }
            },
        };

        Ok(email)
    }

    fn imap_search_query(&self, sequence_set: &str) -> String {
        let mut query = sequence_set.to_string();

        if let Some(status) = &self.status {
            let status_flag = status.to_flag();
            if query.is_empty() {
                query = status_flag;
            } else {
                query.push_str(&format!(" {}", status_flag));
            }
        }

        if let Some(filter) = &self.filter {
            let quote = '"';

            if let Some(subject) = &filter.subject {
                query.push_str(&format!(" SUBJECT {quote}{subject}{quote}"));
            }

            if let Some(cc) = &filter.cc {
                query.push_str(&format!(" CC {quote}{cc}{quote}"));
            }

            if let Some(bcc) = &filter.bcc {
                query.push_str(&format!(" BCC {quote}{bcc}{quote}"));
            }

            if let Some(to) = &filter.to {
                query.push_str(&format!(" TO {quote}{to}{quote}"));
            }

            if let Some(from) = &filter.from {
                query.push_str(&format!(" FROM {quote}{from}{quote}"));
            }

            if let Some(text) = &filter.filter_text {
                query.push_str(&format!(" TEXT {quote}{text}{quote}"));
            }

            if let Some(on) = &filter.sent_on {
                query.push_str(&format!(" SENTON {on}"));
            }
        };

        debug!("IMAP search query: {query}");
        query
    }
}

#[async_trait]
impl ImapResource for DefaultImapService {
    async fn init(&mut self) -> anyhow::Result<()> {
        let provider = aws_lc_rs::default_provider();
        provider
            .install_default()
            .map_err(|err| anyhow!("{err:#?}"))?;

        let mut root_store = RootCertStore::empty();
        root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

        let client_config = ClientConfig::builder()
            .with_root_certificates(root_store)
            .with_no_client_auth();
        let config_ref = Arc::new(client_config);
        let server_name = self.addr.clone().try_into()
            .with_context(|| {
                format!(
                    "Invalid server address '{}'. Please provide a valid hostname or IP address",
                    self.addr
                )
            })?;

        let conn = TlsConnector::from(config_ref.clone());
        
        // Attempt TCP connection with timeout and better error handling
        let stream = tokio::time::timeout(
            Duration::from_secs(30),
            TcpStream::connect(format!("{}:{}", self.addr, self.port))
        )
            .await
            .map_err(|_| {
                anyhow!(
                    "Connection timeout: Failed to connect to IMAP server '{}:{}' within 30 seconds. Please check:\n\
                     - Server address is correct (e.g., 'imap.gmail.com')\n\
                     - Internet connection is available\n\
                     - Server is not blocked by firewall\n\
                     - Port {} is correct for your email provider",
                    self.addr, self.port, self.port
                )
            })?
            .with_context(|| {
                format!(
                    "Failed to connect to IMAP server '{}:{}'. Please check:\n\
                     - Server address is correct (e.g., 'imap.gmail.com')\n\
                     - Internet connection is available\n\
                     - Server is not blocked by firewall\n\
                     - Port {} is correct for your email provider",
                    self.addr, self.port, self.port
                )
            })?;
        
        // Attempt TLS handshake with timeout and better error handling
        let tls = tokio::time::timeout(
            Duration::from_secs(30),
            conn.connect(server_name, stream)
        )
            .await
            .map_err(|_| {
                anyhow!(
                    "TLS handshake timeout: Failed to establish secure connection to '{}:{}' within 30 seconds",
                    self.addr, self.port
                )
            })?
            .with_context(|| {
                format!(
                    "Failed to establish secure connection to '{}:{}'. This could indicate:\n\
                     - Invalid server certificate\n\
                     - Server does not support TLS/SSL\n\
                     - Network connectivity issues",
                    self.addr, self.port
                )
            })?;

        let client = async_imap::Client::new(tls);

        // Attempt IMAP login with better error handling
        let session = client
            .login(&self.username, &self.password)
            .await
            .map_err(|e| {
                anyhow!(
                    "IMAP authentication failed for user '{}' on '{}:{}'. Please verify:\n\
                     - Username is correct\n\
                     - Password/app password is correct\n\
                     - Account has IMAP access enabled\n\
                     - Two-factor authentication is properly configured\n\
                     Details: {}",
                    self.username, self.addr, self.port, e.0
                )
            })?;

        self.session = Some(Box::new(SessionHolder { session }));

        Ok(())
    }

    fn progress(&mut self) -> bool {
        self.progress.is_some()
    }

    fn username(&mut self) -> String {
        self.username.to_string()
    }

    async fn folders(&mut self) -> anyhow::Result<Vec<String>> {
        let sess = self.session_mut();
        sess.list_folders(None, Some("*")).await
    }

    async fn specified_folders(
        &mut self,
        folder_pattern: &str,
    ) -> anyhow::Result<Vec<crate::Folder>> {
        // Handle wildcard patterns using LIST command
        if folder_pattern == "*" || folder_pattern.contains('%') || folder_pattern.contains('*') {
            let sess = self.session_mut();
            return sess.specified_folders(None, Some(folder_pattern)).await;
        }
        
        // For exact folder names, validate existence first then create folder directly
        let available_folders = self.folders().await?;
        if !available_folders.contains(&folder_pattern.to_string()) {
            return Ok(vec![]); // Return empty if folder doesn't exist - validation will catch this
        }
        
        // Create folder object directly for exact folder name
        Ok(vec![crate::Folder::from(folder_pattern.to_string())])
    }

    async fn process_messages_in_folder(
        &mut self,
        folder: &mut crate::Folder,
    ) -> anyhow::Result<()> {
        let extract_attachments = self.extract_attachments;

        self.update_progress(
            format!("Downloading messages from folder: {}", folder.name),
            true,
        )?;

        let mailbox = {
            let sess = self.session_mut();
            sess.select_folder(&folder.name)
                .await
                .with_context(|| format!("Failed to select {} folder", folder.name))?
        };
        let folder_metadata = serde_json::to_value(mailbox.to_string())?;
        folder.metadata(folder_metadata);

        let messages_total = mailbox.exists;

        debug!("Number of messages in folder: {messages_total}");
        if messages_total == 0 {
            eprintln!("No messages in {} folder", folder.name);
            return Ok(());
        }

        let batch_size = self.batch_size;
        let status = self.status.clone();
        let mut emails = Vec::new();
        
        // Check if any filters are specified
        let has_content_filters = if let Some(filter) = &self.filter {
            filter.subject.is_some() || filter.to.is_some() || filter.cc.is_some() || 
            filter.bcc.is_some() || filter.filter_text.is_some() || filter.from.is_some() || 
            filter.sent_on.is_some()
        } else {
            false
        };
        
        // Check if we have a status filter that requires search
        let has_status_filter = match &status {
            Some(MailStatus::All) | None => false,
            Some(_) => true,  // Any other status requires search
        };
        
        if has_content_filters || has_status_filter {
            // Use search-based approach when filters are specified
            self.update_progress(
                format!("Searching for filtered messages in folder: {}", folder.name),
                true,
            )?;
            
            // Use empty base for status-only filters to trigger recent date filtering
            let base_query = if has_content_filters { "ALL" } else { "" };
            let search_query = self.imap_search_query(base_query);
            debug!("Using IMAP search with query: {}", search_query);
            
            let sess = self.session_mut();
            let fetched_messages = sess.fetch_messages_from_folder(&search_query, batch_size).await?;
            
            for message in fetched_messages.iter() {
                match Self::convert_to_email_resource(message, extract_attachments, self.local_timezone.as_deref()) {
                    Ok(email) => {
                        emails.push(email);
                    }
                    Err(err) => {
                        eprintln!("Warning: Failed to parse email message: {err}. Skipping message and continuing...");
                        continue;
                    }
                }
            }
        } else {
            // Use optimized sequence-based approach when no filters are specified
            self.update_progress(
                format!("Fetching {} most recent messages from {}", batch_size, folder.name),
                true,
            )?;
            
            let sess = self.session_mut();
            let fetched_messages = sess.fetch_recent_messages_with_status(batch_size, status.as_ref()).await?;
            
            for message in fetched_messages.iter() {
                match Self::convert_to_email_resource(message, extract_attachments, self.local_timezone.as_deref()) {
                    Ok(email) => {
                        emails.push(email);
                    }
                    Err(err) => {
                        eprintln!("Warning: Failed to parse email message: {err}. Skipping message and continuing...");
                        continue;
                    }
                }
            }
        }

        if self.progress() {
            let spinner = &self.progress.as_ref().unwrap();
            spinner.finish_with_message(format!(
                "Fetched {} from {} folder successfully",
                emails.len(),
                folder.name
            ));
        }
        folder.messages(emails);

        Ok(())
    }

    async fn process_messages_in_folder_since(
        &mut self,
        folder: &mut crate::Folder,
        since_date: &str,
    ) -> anyhow::Result<()> {
        let extract_attachments = self.extract_attachments;

        self.update_progress(
            format!("Searching for new messages in folder: {} since {}", folder.name, since_date),
            true,
        )?;

        let mailbox = {
            let sess = self.session_mut();
            sess.select_folder(&folder.name)
                .await
                .with_context(|| format!("Failed to select {} folder", folder.name))?
        };
        let folder_metadata = serde_json::to_value(mailbox.to_string())?;
        folder.metadata(folder_metadata);

        let messages_total = mailbox.exists;

        debug!("Number of messages in folder: {messages_total}");
        if messages_total == 0 {
            info!("No messages in {} folder", folder.name);
            return Ok(());
        }

        // Build IMAP search query for messages since the given date
        let mut search_query = format!("SINCE {}", since_date);
        
        // Apply additional filters if specified
        if let Some(status) = &self.status {
            search_query.push_str(&format!(" {}", status.to_flag()));
        }

        if let Some(filter) = &self.filter {
            let quote = '"';

            if let Some(subject) = &filter.subject {
                search_query.push_str(&format!(" SUBJECT {quote}{subject}{quote}"));
            }

            if let Some(cc) = &filter.cc {
                search_query.push_str(&format!(" CC {quote}{cc}{quote}"));
            }

            if let Some(bcc) = &filter.bcc {
                search_query.push_str(&format!(" BCC {quote}{bcc}{quote}"));
            }

            if let Some(to) = &filter.to {
                search_query.push_str(&format!(" TO {quote}{to}{quote}"));
            }

            if let Some(from) = &filter.from {
                search_query.push_str(&format!(" FROM {quote}{from}{quote}"));
            }

            if let Some(text) = &filter.filter_text {
                search_query.push_str(&format!(" TEXT {quote}{text}{quote}"));
            }

            if let Some(on) = &filter.sent_on {
                search_query.push_str(&format!(" SENTON {on}"));
            }
        };

        debug!("Incremental IMAP search query: {}", search_query);

        let mut emails = Vec::new();
        {
            let batch_size = self.batch_size;
            let sess = self.session_mut();
            let fetched_messages = sess.fetch_messages_from_folder(&search_query, batch_size).await?;
            
            info!("Processing {} new messages from {} folder", fetched_messages.len(), folder.name);
            
            for message in fetched_messages.iter() {
                match Self::convert_to_email_resource(message, extract_attachments, self.local_timezone.as_deref()) {
                    Ok(email) => {
                        emails.push(email);
                    }
                    Err(err) => {
                        eprintln!("Warning: Failed to parse email message: {err}. Skipping message and continuing...");
                        continue;
                    }
                }
            }
        }

        if self.progress() {
            let spinner = &self.progress.as_ref().unwrap();
            spinner.finish_with_message(format!(
                "Processed {} new messages from {} folder successfully",
                emails.len(),
                folder.name
            ));
        }
        folder.messages(emails);

        Ok(())
    }
}
