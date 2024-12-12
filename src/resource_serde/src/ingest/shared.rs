use anyhow::{anyhow, Context};
use resource::{Attachment, AttachmentExtraction};
use resource_imap::elaboration::ImapElaboration;
use resource_plm::elaboration::PlmElaboration;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::script::Script;

use super::{upserted_device, DbConn, IngestContext, INS_UR_INGEST_SESSION_SQL};

/// Establishes a connection to the database.
pub fn establish_db_connection(state_db_fs_path: &str, command: &str) -> anyhow::Result<DbConn> {
    DbConn::new(state_db_fs_path, 0, None).with_context(|| {
        format!(
            "[ingest_{command}] SQLite transaction in {}",
            state_db_fs_path
        )
    })
}

pub fn start_transaction<'a>(
    dbc: &'a mut DbConn,
    state_db_fs_path: &'a Vec<String>,
    cmd: &str,
    lifecycle_sql: Option<Script>,
) -> anyhow::Result<rusqlite::Transaction<'a>> {
    dbc.init(Some(state_db_fs_path), lifecycle_sql)
        .with_context(|| format!("[ingest_{cmd}] Failed to start a database transaction"))
}

pub fn upsert_device(tx: &rusqlite::Transaction, cmd: &str) -> anyhow::Result<(String, String)> {
    upserted_device(tx, &common::DEVICE)
        .with_context(|| format!("[ingest_{cmd}] upserted_device {}", common::DEVICE.name))
}

pub fn create_ingest_session(
    tx: &rusqlite::Transaction,
    device_id: &String,
    cmd: &str,
) -> anyhow::Result<String> {
    let session_agent = json!({
        "agent": "surveilr",
        "version": env!("CARGO_PKG_VERSION")
    });
    tx.query_row(
        INS_UR_INGEST_SESSION_SQL,
        params![
            device_id,
            None::<String>,
            None::<String>,
            session_agent.to_string()
        ],
        |row| row.get(0),
    )
    .with_context(|| format!("[ingest_{cmd}] Failed to create an ingest session"))
}

pub fn finalize_transaction(tx: rusqlite::Transaction, cmd: &str) -> anyhow::Result<()> {
    tx.commit()
        .with_context(|| format!("[ingest_{cmd}] Failed to commit the transaction"))
}

/// All ingestable resource should implement this
pub trait InsertableResource<Elaboration> {
    /// Insert a resource and return the ID of that resource.
    /// It takes in optional arguments that the query might need
    fn insert(
        &self,
        ingest_stmts: &mut IngestContext,
        args: Option<(String, String, String)>,
        elaboration: &mut ResourceElaboration<Elaboration>,
    ) -> anyhow::Result<String>;
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ResourceElaborationType {
    Imap,
    Plm,
}

#[derive(Debug, Serialize, Deserialize)]
/// Elaboration on the events and happenings while ingesting resources
pub struct ResourceElaboration<Elaboration> {
    pub resource_type: ResourceElaborationType,
    pub device_id: String,
    pub ingest_session_id: String,
    pub progress: bool,
    pub extract_attachment_method: AttachmentExtraction,
    pub elaboration: Elaboration,
}

impl InsertableResource<PlmElaboration> for Attachment {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
        elaboration: &mut ResourceElaboration<PlmElaboration>,
    ) -> anyhow::Result<String> {
        let (project_id, _, _) = args.expect("project_id must be passed to insert an attachment");

        let url = if self.uri.is_empty() {
            format!("{}/{}", &self.uri, self.name.clone().unwrap())
        } else {
            format!("{}/{}", &self.uri, &self.uri)
        };

        let mut attachment_id = String::new();

        match elaboration.extract_attachment_method {
            AttachmentExtraction::AttachmentTable => {
                attachment_id = ingest_stmt
                    .ur_ingest_session_attachment_stmt
                    .query_row(
                        params![
                            &None::<String>,
                            &self.name,
                            url,
                            &self.content,
                            &self.nature,
                            &self.size,
                            &self.checksum,
                            &None::<String>
                        ],
                        |row| row.get(0),
                    )
                    .map_err(|err| anyhow!("[insert attachment: {}]", err.to_string()))?;
            }
            AttachmentExtraction::UniformResource => {
                let uniform_resource_id: String = {
                    ingest_stmt.ins_ur_stmt.query_row(
                        params![
                            elaboration.device_id,
                            elaboration.ingest_session_id,
                            &None::<String>,
                            url,
                            &self.nature,
                            &self.content,
                            &self.checksum,
                            &self.size,
                            &None::<String>,
                            &None::<String>, // content_fm_body_attrs
                            &None::<String>, // frontmatter
                            project_id,
                            &None::<String>
                        ],
                        |row| row.get(0),
                    )?
                };

                attachment_id = ingest_stmt
                    .ur_ingest_session_attachment_stmt
                    .query_row(
                        params![
                            uniform_resource_id,
                            &self.name,
                            url,
                            &self.content,
                            &self.nature,
                            &self.size,
                            &self.checksum,
                            &None::<String>
                        ],
                        |row| row.get(0),
                    )
                    .map_err(|err| anyhow!("[insert attachment: {}]", err.to_string()))?;
            }
            AttachmentExtraction::Skip => {}
        };

        // handle compressed files
        if let Some(sub_attachments) = self.decompress().with_context(|| {
            format!(
                "[ingest_plm]: [decompress attachment]: {:#?} of type {:#?}",
                &self.name, &self.nature
            )
        })? {
            for att in sub_attachments {
                att.insert(
                    ingest_stmt,
                    Some((project_id.clone(), "".to_string(), "".to_string())),
                    elaboration,
                )
                .with_context(|| {
                    format!(
                        "[ingest_plm]: Failed to insert sub attachment: {:#?}",
                        att.name
                    )
                })?;
            }
        }

        Ok(attachment_id)
    }
}

impl InsertableResource<ImapElaboration> for Attachment {
    fn insert(
        &self,
        ingest_stmt: &mut IngestContext,
        args: Option<(String, String, String)>,
        elaboration: &mut ResourceElaboration<ImapElaboration>,
    ) -> anyhow::Result<String> {
        let (acct_folder_id, uri, _) =
            args.expect("uniform_resource_id must be passed to insert an attachment");

        let url = if self.uri.is_empty() {
            format!("{uri}/{}", self.name.clone().unwrap())
        } else {
            format!("{uri}/{}", &self.uri)
        };

        let mut attachment_id = String::new();

        match elaboration.extract_attachment_method {
            AttachmentExtraction::AttachmentTable => {
                attachment_id = ingest_stmt
                    .ur_ingest_session_attachment_stmt
                    .query_row(
                        params![
                            &None::<String>,
                            &self.name,
                            url,
                            &self.content,
                            &self.nature,
                            &self.size,
                            &self.checksum,
                            &None::<String>
                        ],
                        |row| row.get(0),
                    )
                    .map_err(|err| anyhow!("[insert attachment: {}]", err.to_string()))?;
            }
            AttachmentExtraction::UniformResource => {
                let uniform_resource_id: String = {
                    ingest_stmt.ins_ur_stmt.query_row(
                        params![
                            elaboration.device_id,
                            elaboration.ingest_session_id,
                            &None::<String>,
                            url,
                            &self.nature,
                            &self.content,
                            &self.checksum,
                            &self.size,
                            &None::<String>,
                            &None::<String>, // content_fm_body_attrs
                            &None::<String>, // frontmatter
                            acct_folder_id,
                            &None::<String>
                        ],
                        |row| row.get(0),
                    )?
                };

                attachment_id = ingest_stmt
                    .ur_ingest_session_attachment_stmt
                    .query_row(
                        params![
                            uniform_resource_id,
                            &self.name,
                            url,
                            &self.content,
                            &self.nature,
                            &self.size,
                            &self.checksum,
                            &None::<String>
                        ],
                        |row| row.get(0),
                    )
                    .map_err(|err| anyhow!("[insert attachment: {}]", err.to_string()))?;
            }
            AttachmentExtraction::Skip => {}
        };

        // handle compressed files
        if let Some(sub_attachments) = self.decompress().with_context(|| {
            format!(
                "[ingest_imap]: [decompress attachment]: {:#?} of type {:#?}",
                &self.name, &self.nature
            )
        })? {
            for att in sub_attachments {
                att.insert(
                    ingest_stmt,
                    Some((acct_folder_id.clone(), uri.clone(), "".to_string())),
                    elaboration,
                )
                .with_context(|| {
                    format!(
                        "[ingest_imap]: Failed to insert sub attachment: {:#?}",
                        att.name
                    )
                })?;
            }
        }

        Ok(attachment_id)
    }
}
