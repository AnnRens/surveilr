use anyhow::{anyhow, Context};
use resource::AttachmentExtraction;
use resource_imap::{
    elaboration::{FolderElaboration, ImapElaboration},
    EmailResource, Folder,
};
use rusqlite::params;
use serde_json::json;
use sha1::{Digest, Sha1};
use std::time::Instant;
use tracing::debug;

use crate::ingest::{
    shared::{InsertableResource, ResourceElaboration},
    IngestContext,
};

impl InsertableResource<ImapElaboration> for Folder {
    fn insert(
        &self,
        ingest_stmts: &mut IngestContext,
        args: Option<(String, String, String)>,
        elaboration: &mut ResourceElaboration<ImapElaboration>,
    ) -> anyhow::Result<String> {
        let (acct_id, username, _) = args.expect("ingest_session_id is needed to insert a folder");

        elaboration
            .elaboration
            .init_progress(self.messages.len() as u64, &self.name);

        let account_elaboration =
            json!({ "metadata": serde_json::to_string_pretty(&self.metadata)? });
        let mut folder_elaboration = FolderElaboration::new(&self.name, self.messages.len());

        let start = Instant::now();
        let folder_id: String = ingest_stmts
            .ur_ingest_session_imap_acct_folder_stmt
            .query_row(
                params![
                    elaboration.ingest_session_id,
                    acct_id,
                    &self.name,
                    account_elaboration.to_string(),
                ],
                |row| row.get(0),
            )
            .map_err(|err| anyhow!("[insert imap folder author: {}]", err.to_string()))
            .context("[ingest imap]: adding a new folder")?;
        debug!("Account folder ID query time: {:.2?}", start.elapsed());

        let mut text_plain_count = 0;
        let mut html_content_count = 0;

        for email in self.messages.iter() {
            email.insert(
                ingest_stmts,
                Some((username.to_string(), folder_id.clone(), "".to_string())),
                elaboration,
            )?;
            text_plain_count += email.text_plain.len();
            html_content_count += email.text_html.len();
        }

        folder_elaboration.html_content_count = html_content_count;
        folder_elaboration.text_plain_count = text_plain_count;
        elaboration
            .elaboration
            .folders
            .insert(self.name.to_string(), folder_elaboration);

        if elaboration.progress {
            let pb = elaboration
                .elaboration
                .pb
                .as_ref()
                .expect("Failed to initialize progress bar");
            pb.finish_with_message(format!("Finished processing folder: {}", self.name));
        }

        Ok(folder_id)
    }
}

impl InsertableResource<ImapElaboration> for EmailResource {
    fn insert(
        &self,
        ingest_stmts: &mut IngestContext,
        args: Option<(String, String, String)>,
        elaboration: &mut ResourceElaboration<ImapElaboration>,
    ) -> anyhow::Result<String> {
        let text = &self.raw_text;
        let (username, acct_folder_id, _) =
            args.expect("username is needed to insert an email resource");
        let uri = format!("smtp://{}/{}", username, &self.message_id);

        // println!("acct_id{}==username={}", acct_folder_id, username);

        let ur_sess_message_id: String = {
            let start = Instant::now();
            // println!("{:#?}", self.subject);
            let result = ingest_stmts
                .ur_ingest_session_imap_acct_folder_message_stmt
                .query_row(
                    params![
                        elaboration.ingest_session_id,
                        acct_folder_id,
                        text,
                        &self.message_id,
                        &self.subject,
                        &self.from,
                        serde_json::to_string_pretty(&self.cc).unwrap_or("[]".to_string()),
                        serde_json::to_string_pretty(&self.bcc).unwrap_or("[]".to_string()),
                        serde_json::to_string_pretty(&self.references).unwrap_or("[".to_string()),
                        serde_json::to_string_pretty(&self.status).unwrap_or("[]".to_string()),
                        &self.date
                    ],
                    |row| row.get(0),
                )?;
            debug!("IMAP Acct Message insert time: {:.2?}", start.elapsed());
            result
        };
        // println!("UR Ingest Session Message ID====={ur_sess_message_id:#?}");

        let uniform_resource_id: String = {
            let start = Instant::now();
            let result = ingest_stmts.ins_ur_stmt.query_row(
                params![
                    elaboration.device_id,
                    elaboration.ingest_session_id,
                    &None::<String>,
                    format!("smtp://{}/{}", username, &self.message_id),
                    "text".to_string(),
                    &self.raw_text,
                    {
                        let mut hasher = Sha1::new();
                        hasher.update(self.raw_text.as_bytes());
                        format!("{:x}", hasher.finalize())
                    },
                    &self.raw_text.as_bytes().len(),
                    &self.date,
                    &None::<String>, // content_fm_body_attrs
                    &None::<String>, // frontmatter
                    &ur_sess_message_id,
                    &None::<String>, // ur_ingest_session_issue_acct_project_id
                ],
                |row| row.get(0),
            )?;
            debug!("Uniform Resource insert time: {:.2?}", start.elapsed());
            result
        };

        {
            ingest_stmts
                .ur_graph_edge_ins_stmt
                .execute(params![
                    "imap",
                    "ingest_imap_message",
                    ur_sess_message_id,
                    uniform_resource_id,
                    None::<&String>
                ])
                .with_context(|| "[ingest_imap]: create an edge for imap message")?;
        }

        let json = &self.raw_json;
        let size = json.as_bytes().len();
        let hash = {
            let mut hasher = Sha1::new();
            hasher.update(json.as_bytes());
            format!("{:x}", hasher.finalize())
        };
        let start = Instant::now();
        // 2. insert the whole json into ur, nature is json
        let _: String = ingest_stmts.ins_ur_stmt.query_row(
            params![
                elaboration.device_id,
                elaboration.ingest_session_id,
                &None::<String>,
                format!("{uri}/json"),
                "json".to_string(),
                json,
                hash,
                size,
                &self.date,
                &None::<String>, // content_fm_body_attrs
                &None::<String>, // frontmatter
                &ur_sess_message_id,
                &None::<String>, // ur_ingest_session_issue_acct_project_id
            ],
            |row| row.get(0),
        )?;
        debug!("Full email JSON insert time: {:.2?}", start.elapsed());

        // 3. take out all the text/plain, insert it into ur as a row, nature text
        let start = Instant::now();
        for plain_text in &self.text_plain {
            let size = plain_text.as_bytes().len();
            let hash = {
                let mut hasher = Sha1::new();
                hasher.update(plain_text.as_bytes());
                format!("{:x}", hasher.finalize())
            };

            let _: String = ingest_stmts.ins_ur_stmt.query_row(
                params![
                    elaboration.device_id,
                    elaboration.ingest_session_id,
                    &None::<String>,
                    format!("{uri}/txt"),
                    "txt".to_string(),
                    plain_text,
                    hash,
                    size,
                    self.date,
                    &None::<String>, // content_fm_body_attrs
                    &None::<String>, // frontmatter
                    &ur_sess_message_id,
                    &None::<String>, // ur_ingest_session_issue_acct_project_id
                ],
                |row| row.get(0),
            )?;
        }
        debug!(
            "It took {:.2?} to insert {} plain texts in Uniform Resource",
            start.elapsed(),
            self.text_plain.len()
        );

        let start = Instant::now();
        for html in &self.text_html {
            let size = html.as_bytes().len();
            let hash = {
                let mut hasher = Sha1::new();
                hasher.update(html.as_bytes());
                format!("{:x}", hasher.finalize())
            };
            let _ur_id: String = ingest_stmts.ins_ur_stmt.query_row(
                params![
                    elaboration.device_id,
                    elaboration.ingest_session_id,
                    &None::<String>,
                    format!("{uri}/html"),
                    "html".to_string(),
                    html,
                    hash,
                    size,
                    self.date,
                    &None::<String>, // content_fm_body_attrs
                    &None::<String>, // frontmatter
                    &ur_sess_message_id,
                    &None::<String>, // ur_ingest_session_issue_acct_project_id
                ],
                |row| row.get(0),
            )?;
        }
        debug!(
            "It took {:.2?} to insert {} htmls in Uniform Resource",
            start.elapsed(),
            self.text_html.len()
        );

        if let (Some(attachments), true) = (
            &self.attachments,
            !matches!(
                elaboration.extract_attachment_method,
                AttachmentExtraction::Skip
            ),
        ) {
            let start = Instant::now();
            for attachment in attachments {
                attachment.insert(
                    ingest_stmts,
                    Some((acct_folder_id.clone(), uri.to_string(), "".to_string())),
                    elaboration,
                )?;
            }
            debug!(
                "It took {:.2?} to insert {} attachments in Uniform Resource and the attachments table",
                start.elapsed(),
                attachments.len()
            );
        }

        if elaboration.progress {
            let pb = elaboration
                .elaboration
                .pb
                .as_ref()
                .expect("Failed to initialize progress bar");
            pb.inc(1);
        }

        Ok(ur_sess_message_id)
    }
}
