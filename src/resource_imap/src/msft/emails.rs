use crate::{EmailResource, Folder};
use anyhow::Context;
use graph_rs_sdk::{oauth::AccessToken, Graph, ODataQuery};
use resource::{Attachment, AttachmentExtraction};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MailFolder {
    id: String,
    display_name: String,
    parent_folder_id: String,
    child_folder_count: usize,
    unread_item_count: usize,
    total_item_count: usize,
    size_in_bytes: usize,
    is_hidden: bool,
}

#[derive(Serialize, Deserialize, Debug)]
struct MessageList {
    value: Vec<Message>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Message {
    id: String,
    created_date_time: String,
    last_modified_date_time: String,
    subject: String,
    body_preview: String,
    sender: Sender,
    has_attachments: bool,
    internet_message_id: String,
    from: Sender,
    to_recipients: Vec<Sender>,
    cc_recipients: Vec<Sender>,
    bcc_recipients: Vec<Sender>,
    body: Body,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Sender {
    email_address: EmailAddress,
}

#[derive(Serialize, Deserialize, Debug)]
struct EmailAddress {
    name: String,
    address: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Body {
    content_type: String,
    content: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct AttachmentList {
    value: Vec<MsftAttachment>,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct MsftAttachment {
    last_modified_date_time: String,
    name: String,
    content_type: String,
    size: usize,
    content_id: String,
    content_bytes: String,
    id: String,
}

#[derive(Debug, Deserialize)]
struct MailFoldersResponse {
    #[serde(rename = "value")]
    mail_folders: Vec<MailFolder>,
}

impl TryFrom<Message> for EmailResource {
    type Error = anyhow::Error;

    fn try_from(message: Message) -> Result<Self, Self::Error> {
        let (text_plain, text_html) = if message.body.content_type.to_lowercase() == "html" {
            (Vec::new(), vec![message.body.content.clone()])
        } else {
            (vec![message.body.content.clone()], Vec::new())
        };

        let email = EmailResource {
            raw_json: serde_json::to_string_pretty(&message)?,
            subject: message.subject,
            from: message.from.email_address.address,
            cc: message
                .cc_recipients
                .into_iter()
                .map(|r| r.email_address.name)
                .collect(),
            bcc: message
                .bcc_recipients
                .into_iter()
                .map(|r| r.email_address.name)
                .collect(),
            to: message
                .to_recipients
                .into_iter()
                .map(|r| r.email_address.name)
                .collect(),
            text_plain,
            text_html,
            raw_text: message.body.content,
            message_id: message.id,
            date: message.created_date_time,
            references: Vec::new(),
            in_reply_to: None,
            local_date: None,
            attachments: None,
            status: Vec::new(),
        };

        Ok(email)
    }
}

#[derive(Debug, Clone)]
pub struct MsftGraphApiEmail {
    graph_client: Graph,
    extract_attachments: AttachmentExtraction,
    /// Mailbox email address (for application permissions)
    mailbox: Option<String>,
}

impl MsftGraphApiEmail {
    pub fn new(token: &AccessToken, extract_attachments: AttachmentExtraction, mailbox: Option<String>) -> Self {
        MsftGraphApiEmail {
            graph_client: Graph::new(token.bearer_token()),
            extract_attachments,
            mailbox,
        }
    }

    async fn list_folders(&self) -> anyhow::Result<Vec<MailFolder>> {
        let res = if let Some(mailbox) = &self.mailbox {
            // Use /users/{mailbox} for application permissions
            self.graph_client
                .user(mailbox)
                .mail_folders()
                .list_mail_folders()
                .send()
                .await
                .with_context(|| {
                    format!("[ingest_imap]: microsoft_365. Failed to send request to fetch mail folders for mailbox {}", mailbox)
                })?
        } else {
            // Use /me for delegated permissions
            self.graph_client
                .me()
                .mail_folders()
                .list_mail_folders()
                .send()
                .await
                .with_context(|| {
                    "[ingest_imap]: microsoft_365. Failed to send request to fetch mail folders"
                })?
        };

        let folders: MailFoldersResponse = res
            .json()
            .await
            .with_context(|| "[ingest_imap]: microsoft_365. Deserializing mail folders failed")?;
        Ok(folders.mail_folders)
    }

    pub async fn folders(&self) -> anyhow::Result<Vec<String>> {
        let folders = self.list_folders().await?;
        Ok(folders
            .into_iter()
            .map(|f| f.display_name.to_string())
            .collect())
    }

    pub async fn specified_folders(&self, pattern: &str) -> anyhow::Result<Vec<Folder>> {
        let folders = self.list_folders().await?;
        let folders = folders
            .into_iter()
            // deleted items has a totally different schema
            .filter_map(|m| {
                if m.total_item_count > 0
                    && m.display_name != "Deleted Items"
                    && (pattern == "*"
                        || m.display_name
                            .to_lowercase()
                            .contains(&pattern.to_lowercase()))
                {
                    let mut folder = Folder::from(m.display_name.to_string());
                    folder.metadata(serde_json::to_value(&m).unwrap());
                    Some(folder)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        Ok(folders)
    }

    pub async fn message_attachments(&self, message_id: &str) -> anyhow::Result<Vec<Attachment>> {
        // Get list of attachments
        let res = if let Some(mailbox) = &self.mailbox {
            // Use /users/{mailbox} for application permissions
            self.graph_client
                .user(mailbox)
                .message(message_id)
                .attachments()
                .list_attachments()
                .send()
                .await
                .with_context(|| {
                    format!(
                        "[ingest_imap]: microsoft_365. Failed to get attachments for message {message_id}"
                    )
                })?
        } else {
            // Use /me for delegated permissions
            self.graph_client
                .me()
                .message(message_id)
                .attachments()
                .list_attachments()
                .send()
                .await
                .with_context(|| {
                    format!(
                        "[ingest_imap]: microsoft_365. Failed to get attachments for message {message_id}"
                    )
                })?
        };

        let attachments_list: AttachmentList = res.json().await.with_context(|| {
            "[ingest_imap]: microsoft_365. Deserializing attachment list failed"
        })?;

        let mut attachments = Vec::new();

        for att in attachments_list.value {
            // Get attachment content
            let response = if let Some(mailbox) = &self.mailbox {
                self.graph_client
                    .user(mailbox)
                    .message(message_id)
                    .attachment(att.id.clone())
                    .get_attachments_content()
                    .send()
                    .await
                    .with_context(|| {
                        format!(
                            "[ingest_imap]: microsoft_365. Failed to get attachment content for message {message_id}"
                        )
                    })?
            } else {
                self.graph_client
                    .me()
                    .message(message_id)
                    .attachment(att.id.clone())
                    .get_attachments_content()
                    .send()
                    .await
                    .with_context(|| {
                        format!(
                            "[ingest_imap]: microsoft_365. Failed to get attachment content for message {message_id}"
                        )
                    })?
            };

            let content = response.bytes().await.with_context(|| {
                "[ingest_imap]: microsoft_365. Getting attachment content bytes failed"
            })?;

            attachments.push(Attachment {
                name: Some(att.name),
                uri: att.id,
                content: Some(content.to_vec()),
                nature: Some(att.content_type),
                size: Some(att.size),
                checksum: {
                    let mut hasher = Sha1::new();
                    hasher.update(content);
                    Some(format!("{:x}", hasher.finalize()))
                },
            });
        }

        Ok(attachments)
    }

    pub async fn messages(
        &self,
        folder: &str,
        batch_size: usize,
        skip: usize,
    ) -> anyhow::Result<Vec<EmailResource>> {
        let res = if let Some(mailbox) = &self.mailbox {
            // Use /users/{mailbox} for application permissions
            self.graph_client
                .user(mailbox)
                .mail_folder(folder)
                .messages()
                .list_messages()
                .top(batch_size.to_string())
                .skip(skip.to_string())
                .send()
                .await
                .with_context(|| {
                    format!(
                        "[ingest_imap]: microsoft_365. Failed to get emails in the {folder} folder for mailbox {}",
                        mailbox
                    )
                })?
        } else {
            // Use /me for delegated permissions
            self.graph_client
                .me()
                .mail_folder(folder)
                .messages()
                .list_messages()
                .top(batch_size.to_string())
                .skip(skip.to_string())
                .send()
                .await
                .with_context(|| {
                    format!(
                        "[ingest_imap]: microsoft_365. Failed to get emails in the {folder} folder"
                    )
                })?
        };

        let message_list: MessageList = res
            .json()
            .await
            .with_context(|| "[ingest_imap]: microsoft_365. Deserializing message list failed")?;

        let mut emails = Vec::new();

        for message in message_list.value {
            let has_attachments = message.has_attachments;
            let message_id = message.id.clone();

            let mut email = EmailResource::try_from(message)?;

            if has_attachments && !matches!(self.extract_attachments, AttachmentExtraction::Skip) {
                let attachments = self.message_attachments(&message_id).await?;
                email.attachments = Some(attachments);
            }

            emails.push(email);
        }

        Ok(emails)
    }
}
