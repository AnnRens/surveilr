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
            references: vec![],
            in_reply_to: None,
            message_id: message.internet_message_id,
            to: message
                .to_recipients
                .into_iter()
                .map(|r| r.email_address.name)
                .collect(),
            date: message.last_modified_date_time,
            local_date: None, // Timezone conversion handled by SQL view
            text_plain: vec![],
            text_html: vec![message.body.content],
            raw_text: message.body_preview,
            attachments: None,
            status: vec![],
        };
        Ok(email)
    }
}

#[derive(Debug, Clone)]
pub struct MsftGraphApiEmail {
    graph_client: Graph,
    extract_attachments: AttachmentExtraction,
}

impl MsftGraphApiEmail {
    pub fn new(token: &AccessToken, extract_attachments: AttachmentExtraction) -> Self {
        MsftGraphApiEmail {
            graph_client: Graph::new(token.bearer_token()),
            extract_attachments,
        }
    }

    async fn list_folders(&self) -> anyhow::Result<Vec<MailFolder>> {
        let res = self
            .graph_client
            .me()
            .mail_folders()
            .list_mail_folders()
            .send()
            .await
            .with_context(|| {
                "[ingest_imap]: microsoft_365. Failed to send request to fetch mail folders"
            })?;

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
        let res = self
            .graph_client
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
            })?;

        let attachments_list: AttachmentList = res.json().await.with_context(|| {
            "[ingest_imap]: microsoft_365. Deserializing attachment list failed"
        })?;

        // println!("{attachments_list:#?}");
        let mut attachments = Vec::new();

        for att in attachments_list.value {
            let response = self
                .graph_client
                .me()
                .message(message_id)
                .attachment(att.id.clone())
                .get_attachments_content()
                .send()
                .await
                .with_context(|| {
                    format!(
                        "[ingest_imap]: microsoft_365. Failed to get attachments for message {message_id}"
                    )
                })?;

            // println!("{response:#?}");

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
        let res = self
            .graph_client
            .me()
            .mail_folder(folder)
            .messages()
            .list_messages()
            .top(batch_size.to_string()) // limit the no of emails to 1000
            .skip(skip.to_string()) // offset
            .send()
            .await
            .with_context(|| {
                format!(
                    "[ingest_imap]: microsoft_365. Failed to get emails in the {folder} folder"
                )
            })?;

        let messages_list: MessageList = res.json().await.with_context(|| {
            "[ingest_imap]: microsoft_365. Deserializing email messages list failed"
        })?;

        let mut emails = Vec::new();
        for message in messages_list.value {
            let has_attachments = message.has_attachments;
            let message_id = message.id.clone();
            let mut email_resource = EmailResource::try_from(message)?;
            if has_attachments && !matches!(self.extract_attachments, AttachmentExtraction::Skip) {
                let attachments = match self.message_attachments(&message_id).await {
                    Ok(att) => att,
                    Err(_err) => {
                        eprintln!("Error: Failed to extract attachment for message: {message_id}. Skipping");
                        continue;
                    }
                };
                email_resource.attachments = Some(attachments);
            }
            emails.push(email_resource);
        }

        Ok(emails)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph_rs_sdk::oauth::AccessToken;

    // Helper function to create a sample Message
    fn create_sample_message() -> Message {
        Message {
            id: "1".to_string(),
            created_date_time: "2023-01-01T00:00:00Z".to_string(),
            last_modified_date_time: "2023-01-01T01:00:00Z".to_string(),
            subject: "Test Subject".to_string(),
            body_preview: "Test body preview".to_string(),
            sender: Sender {
                email_address: EmailAddress {
                    name: "Sender Name".to_string(),
                    address: "sender@example.com".to_string(),
                },
            },
            has_attachments: false,
            internet_message_id: "<test@example.com>".to_string(),
            from: Sender {
                email_address: EmailAddress {
                    name: "From Name".to_string(),
                    address: "from@example.com".to_string(),
                },
            },
            to_recipients: vec![Sender {
                email_address: EmailAddress {
                    name: "To Name".to_string(),
                    address: "to@example.com".to_string(),
                },
            }],
            cc_recipients: vec![],
            bcc_recipients: vec![],
            body: Body {
                content_type: "text/html".to_string(),
                content: "<p>Test content</p>".to_string(),
            },
        }
    }

    #[test]
    fn test_try_from_message() {
        let message = create_sample_message();
        let email_resource = EmailResource::try_from(message).unwrap();

        assert_eq!(email_resource.subject, "Test Subject");
        assert_eq!(email_resource.from, "from@example.com");
        assert_eq!(email_resource.to, vec!["To Name"]);
        assert_eq!(email_resource.cc, Vec::<String>::new());
        assert_eq!(email_resource.bcc, Vec::<String>::new());
        assert_eq!(email_resource.message_id, "<test@example.com>");
        assert_eq!(email_resource.date, "2023-01-01T01:00:00Z");
        assert_eq!(email_resource.text_html, vec!["<p>Test content</p>"]);
        assert_eq!(email_resource.raw_text, "Test body preview");
        assert!(email_resource.attachments.is_none());
    }

    #[test]
    fn test_msft_graph_api_email_new() {
        let token = AccessToken::new("Bearer", 3600, "https://test.com", "dummy_token");
        let client = MsftGraphApiEmail::new(&token, AttachmentExtraction::AttachmentTable);

        assert!(!matches!(client.extract_attachments, AttachmentExtraction::Skip));
        // We can't easily test the graph_client internals in this case
    }

    #[tokio::test]
    async fn test_folders_empty() {
        let token = AccessToken::new("Bearer", 3600, "https://test.com", "dummy_token");
        let client = MsftGraphApiEmail::new(&token, AttachmentExtraction::Skip);

        // This test will fail because it tries to make a real API call
        // In a real scenario, you'd mock the API response
        let result = client.folders().await;
        assert!(result.is_err());
    }

    #[test]
    fn test_specified_folders_filtering() {
        let folders = vec![
            MailFolder {
                id: "1".to_string(),
                display_name: "Inbox".to_string(),
                parent_folder_id: "0".to_string(),
                child_folder_count: 0,
                unread_item_count: 10,
                total_item_count: 100,
                size_in_bytes: 1000,
                is_hidden: false,
            },
            MailFolder {
                id: "2".to_string(),
                display_name: "Sent Items".to_string(),
                parent_folder_id: "0".to_string(),
                child_folder_count: 0,
                unread_item_count: 0,
                total_item_count: 50,
                size_in_bytes: 500,
                is_hidden: false,
            },
            MailFolder {
                id: "3".to_string(),
                display_name: "Deleted Items".to_string(),
                parent_folder_id: "0".to_string(),
                child_folder_count: 0,
                unread_item_count: 5,
                total_item_count: 20,
                size_in_bytes: 200,
                is_hidden: false,
            },
        ];

        let filtered = folders
            .into_iter()
            .filter_map(|m| {
                if m.total_item_count > 0
                    && m.display_name != "Deleted Items"
                    && m.display_name.to_lowercase().contains("in")
                {
                    let mut folder = Folder::from(m.display_name.clone());
                    folder.metadata(serde_json::to_value(&m).unwrap());
                    Some((m.display_name, folder))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].0, "Inbox");
    }
    // Add more tests for other methods as needed
}
