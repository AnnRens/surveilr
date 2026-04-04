use crate::{cmd::{CarverTaskState, IngestFilesArgs}, shell::transformers::UniformResourceTransformerElaboration};
use anyhow::{Context, Result};
use autometrics::autometrics;
use resource::{
    collection::ResourcesCollection,
    resource_type::{capexec::CapturableExecutable, *},
    shell::{ShellResult, ShellStdIn},
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha1::Digest;

use crate::persist::*;
use resource::*;

mod files;
mod imap;
mod statements;
mod tasks;
mod watcher;

pub mod shared;
pub use files::ingest_files;
pub use imap::ingest_imap;
pub use statements::*;
pub use tasks::ingest_tasks;
pub use watcher::{start_file_watching, WatchConfig};

#[allow(dead_code)]
#[derive(Debug)]
pub struct IngestContext<'conn> {
    ins_ur_isfsp_stmt: rusqlite::Statement<'conn>,
    ins_ur_stmt: rusqlite::Statement<'conn>,
    ins_ur_transform_stmt: rusqlite::Statement<'conn>,
    ins_ur_isfsp_entry_stmt: rusqlite::Statement<'conn>,
    ins_ur_is_task_stmt: rusqlite::Statement<'conn>,
    ur_ingest_session_imap_account_stmt: rusqlite::Statement<'conn>,
    ur_ingest_session_imap_acct_folder_stmt: rusqlite::Statement<'conn>,
    ur_ingest_session_imap_acct_folder_message_stmt: rusqlite::Statement<'conn>,
    ur_ingest_session_attachment_stmt: rusqlite::Statement<'conn>,
    device_party_ins_stmt: rusqlite::Statement<'conn>,
    organization_ins_stmt: rusqlite::Statement<'conn>,
    party_ins_stmt: rusqlite::Statement<'conn>,
    ur_graph_node_ins_stmt: rusqlite::Statement<'conn>,
    ur_graph_edge_ins_stmt: rusqlite::Statement<'conn>,
}

impl<'conn> IngestContext<'conn> {

    // #[autometrics]
    pub fn from_conn(conn: &'conn Connection, db_fs_path: &str) -> Result<IngestContext<'conn>> {
        ensure_schema_compatibility(conn).with_context(|| 
            format!("[IngestContext::from_conn] schema compatibility check failed for {db_fs_path}"))?;
        let ins_ur_isfsp_stmt = conn.prepare(INS_UR_ISFSP_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ins_ur_isfsp_stmt` SQL {INS_UR_ISFSP_SQL} in {db_fs_path}"
            )
        })?;
        let ins_ur_stmt = conn.prepare(INS_UR_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ins_ur_stmt` SQL {INS_UR_SQL} in {db_fs_path}"
            )
        })?;
        let ins_ur_transform_stmt = conn.prepare(INS_UR_TRANSFORM_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ins_ur_transform_stmt` SQL {INS_UR_TRANSFORM_SQL} in {db_fs_path}"
            )
        })?;
        let ins_ur_isfsp_entry_stmt = conn.prepare(INS_UR_ISFSP_ENTRY_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ins_ur_isfsp_entry_stmt` SQL {INS_UR_ISFSP_ENTRY_SQL} in {db_fs_path}"
            )
        })?;
        let ins_ur_istask_entry_stmt = conn.prepare(INS_UR_IS_TASK_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ins_ur_istask_entry_stmt` SQL {INS_UR_ISFSP_ENTRY_SQL} in {db_fs_path}"
            )
        })?;

        let ur_ingest_session_imap_account_stmt = conn.prepare(INS_UR_INGEST_SESSION_IMAP_ACCT).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ur_ingest_session_imap_account_stmt` SQL {INS_UR_ISFSP_ENTRY_SQL} in {db_fs_path}"
            )
        })?;

        let ur_ingest_session_imap_acct_folder_stmt = conn.prepare(INS_UR_INGEST_SESSION_IMAP_ACCT_FOLDER).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ur_ingest_session_imap_acct_folder_stmt` SQL {INS_UR_ISFSP_ENTRY_SQL} in {db_fs_path}"
            )
        })?;

        let ur_ingest_session_imap_acct_folder_message_stmt = conn.prepare(INS_UR_INGEST_SESSION_IMAP_ACCT_FOLDER_MESSAGE).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ur_ingest_session_imap_acct_folder_message_stmt` SQL {INS_UR_ISFSP_ENTRY_SQL} in {db_fs_path}"
            )
        })?;

        let ur_ingest_session_attachment_stmt = conn.prepare(UR_INGEST_ATTACHMENT_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ur_ingest_session_attachment_stmt` SQL {INS_UR_ISFSP_ENTRY_SQL} in {db_fs_path}"
            )
        })?;

        let device_party_ins_stmt = conn.prepare(DEVICE_PARTY_INS_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `device_party_stmt` SQL {DEVICE_PARTY_INS_SQL} in {db_fs_path}"
            )
        })?;

        let party_ins_stmt = conn.prepare(PARTY_INS_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `party_ins_stmt` SQL {PARTY_INS_SQL} in {db_fs_path}"
            )
        })?;

        let organization_ins_stmt = conn.prepare(ORGANIZATION_INS_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `organization_ins_stmt` SQL {ORGANIZATION_INS_SQL} in {db_fs_path}"
            )
        })?;

        let ur_graph_edge_ins_stmt = conn.prepare(UR_GRAPH_EDGE_INS_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ur_graph_edge_ins_stmt` SQL {UR_GRAPH_EDGE_INS_SQL} in {db_fs_path}"
            )
        })?;

        let ur_graph_node_ins_stmt = conn.prepare(UR_GRAPH_NODE_INS_SQL).with_context(|| {
            format!(
                "[IngestContext::from_conn] unable to create `ur_graph_node_ins_stmt` SQL {UR_GRAPH_NODE_INS_SQL} in {db_fs_path}"
            )
        })?;

        Ok(IngestContext {
            ins_ur_isfsp_stmt,
            ins_ur_stmt,
            ins_ur_transform_stmt,
            ins_ur_isfsp_entry_stmt,
            ins_ur_is_task_stmt: ins_ur_istask_entry_stmt,
            ur_ingest_session_imap_account_stmt,
            ur_ingest_session_imap_acct_folder_stmt,
            ur_ingest_session_imap_acct_folder_message_stmt,
            ur_ingest_session_attachment_stmt,
            device_party_ins_stmt,
            party_ins_stmt,
            organization_ins_stmt,
            ur_graph_edge_ins_stmt,
            ur_graph_node_ins_stmt,
        })
    }
}

pub struct UniformResourceWriterState<'a, 'conn> {
    state_db_fs_path: &'a str,
    env_current_dir: &'a str,
    device_id: &'a str,
    ingest_session_id: &'a str,
    resources: &'a ResourcesCollection,
    ingest_stmts: &'a mut IngestContext<'conn>,
    ingest_files_behavior: Option<&'a IngestFilesBehavior>,
    ingest_fs_path_id: Option<&'a String>,
    carver_state: Option<CarverTaskState>,
    ingest_args: Option<&'a crate::cmd::IngestFilesArgs>,
}

impl UniformResourceWriterState<'_, '_> {
    fn capturable_exec_ctx(&self, entry: &mut UniformResourceWriterEntry) -> ShellStdIn {
        let path = if entry.path.is_some() {
            json!({ "path": entry.path.unwrap() })
        } else {
            json!(null)
        };

        // Check if we should use capex-stdin configuration
        if let Some(ingest_args) = &self.ingest_args {
            if let (Some(_key), Some(sql)) = (&ingest_args.capex_stdin_key, &ingest_args.capex_stdin_sql) {
                // Execute the SQL query to get configuration data
                if let Ok(config_data) = self.execute_capex_stdin_sql(sql) {
                    return ShellStdIn::Json(config_data);
                }
                // Fall through to default behavior if SQL execution fails
            }
        }

        let ctx = match &self.carver_state {
            Some(c) => {
                json!({
                    "surveilr-osquery-ms": {
                        "args": { "state_db_fs_path": self.state_db_fs_path },
                        "env": { "current_dir": self.env_current_dir },
                        "device": { "device_id": self.device_id },
                        "session": {
                            "osquery-node": { "id": c.node_id, "hostName": c.host_name },
                            "osquery-carved-file": {
                                "path": c.carved_file_path
                            }
                        },
                    }
                })
            }
            None => {
                json!({
                    "surveilr-ingest": {
                        "args": { "state_db_fs_path": self.state_db_fs_path },
                        "env": { "current_dir": self.env_current_dir },
                        "behavior": self.ingest_files_behavior,
                        "device": { "device_id": self.device_id },
                        "session": {
                            "walk-session-id": self.ingest_session_id,
                            "walk-path-id": self.ingest_fs_path_id,
                            "dir-entry": path,
                        },
                    }
                })
            }
        };
        ShellStdIn::Json(ctx)
    }

    fn execute_capex_stdin_sql(&self, sql: &str) -> Result<serde_json::Value> {
        use rusqlite::Connection;
        
        let conn = Connection::open(self.state_db_fs_path)?;
        let mut stmt = conn.prepare(sql)?;
        
        // Get column names from the statement
        let column_names: Vec<String> = stmt.column_names().into_iter().map(|s| s.to_string()).collect();
        
        // Execute query and collect results as JSON
        let rows = stmt.query_map([], |row| {
            let mut map = serde_json::Map::new();
            
            // Get values for each column
            for (i, column_name) in column_names.iter().enumerate() {
                // Try different types to get the value
                let value = if let Ok(string_val) = row.get::<_, String>(i) {
                    serde_json::Value::String(string_val)
                } else if let Ok(int_val) = row.get::<_, i64>(i) {
                    serde_json::Value::Number(int_val.into())
                } else if let Ok(float_val) = row.get::<_, f64>(i) {
                    serde_json::Value::Number(serde_json::Number::from_f64(float_val).unwrap_or_else(|| serde_json::Number::from(0)))
                } else if let Ok(bool_val) = row.get::<_, bool>(i) {
                    serde_json::Value::Bool(bool_val)
                } else {
                    serde_json::Value::Null
                };
                
                map.insert(column_name.clone(), value);
            }
            
            Ok(serde_json::Value::Object(map))
        })?;

        // If we have exactly one row, return it as an object
        // If we have multiple rows, return them as an array
        let results: Result<Vec<_>, _> = rows.collect();
        match results? {
            rows if rows.is_empty() => Ok(json!({})),
            rows if rows.len() == 1 => Ok(rows.into_iter().next().unwrap()),
            rows => Ok(json!(rows)),
        }
    }
}

pub struct UniformResourceWriterEntry<'a> {
    path: Option<&'a str>,
    tried_alternate_nature: Option<String>,
}

#[derive(Debug)]
pub enum UniformResourceWriterAction {
    Inserted(String, Option<String>),
    InsertedExecutableOutput(String, Option<String>, serde_json::Value),
    CapturedExecutableSqlOutput(String, serde_json::Value),
    CapturedExecutableNonZeroExit(ShellResult, serde_json::Value),
    ContentSupplierError(Box<dyn std::error::Error>),
    ContentUnavailable(),
    CapturableExecNotExecutable(),
    CapturableExecError(anyhow::Error),
    CapturableExecUrCreateError(Box<dyn std::error::Error>),
    Error(anyhow::Error),
}

impl UniformResourceWriterAction {
    fn ur_status(&self) -> Option<String> {
        match self {
            UniformResourceWriterAction::Inserted(_, ur_status) => ur_status.clone(),
            UniformResourceWriterAction::InsertedExecutableOutput(_, ur_status, _) => {
                ur_status.clone()
            }
            UniformResourceWriterAction::CapturedExecutableSqlOutput(_, _) => None,
            UniformResourceWriterAction::CapturedExecutableNonZeroExit(_, _) => {
                Some(String::from("ERROR"))
            }
            UniformResourceWriterAction::ContentSupplierError(_)
            | UniformResourceWriterAction::Error(_)
            | UniformResourceWriterAction::CapturableExecError(_)
            | UniformResourceWriterAction::CapturableExecUrCreateError(_) => {
                Some(String::from("ERROR"))
            }
            UniformResourceWriterAction::ContentUnavailable()
            | UniformResourceWriterAction::CapturableExecNotExecutable() => {
                Some(String::from("ISSUE"))
            }
        }
    }

    fn ur_diagnostics(&self) -> Option<String> {
        match self {
            UniformResourceWriterAction::Inserted(_, _) => None,
            UniformResourceWriterAction::InsertedExecutableOutput(_, _, _) => None,
            UniformResourceWriterAction::CapturedExecutableSqlOutput(_, _) => None,
            UniformResourceWriterAction::CapturedExecutableNonZeroExit(_, diags) => {
                Some(serde_json::to_string_pretty(&json!({
                    "instance": "UniformResourceWriterAction::CapturedExecutableError(exit, stderr, diags)",
                    "message": "Non-zero exit status when executing capturable executable",
                    "diagnostics": diags // this includes exit_status and stderr already
                })).unwrap())
            }
            UniformResourceWriterAction::ContentSupplierError(err) =>
                Some(serde_json::to_string_pretty(&json!({
                    "instance": "UniformResourceWriterAction::ContentSupplierError(err)",
                    "message": "Error when trying to get content from the resource",
                    "error": format!("{:?}", err)
                })).unwrap()),
            UniformResourceWriterAction::ContentUnavailable() =>
                Some(serde_json::to_string_pretty(&json!({
                    "instance": "UniformResourceWriterAction::ContentUnavailable",
                    "message": "content supplier was not provided",
                    "remediation": "see CLI args/config and request content for this extension; for security reasons this service does not load any content it has not been explicitly asked to (e.g. by extension or filename pattern in behaviors)"
                })).unwrap()),
            UniformResourceWriterAction::CapturableExecNotExecutable() =>
                Some(serde_json::to_string_pretty(&json!({
                    "instance": "UniformResourceWriterAction::CapturableExecNotExecutable",
                    "message": "File matched as a potential capturable executable but the file permissions do not allow execution",
                })).unwrap()),
            UniformResourceWriterAction::CapturableExecError(err) =>
                Some(serde_json::to_string_pretty(&json!({
                    "instance": "UniformResourceWriterAction::CapturableExecError",
                    "message": "File matched as a potential capturable executable but could not be executed",
                    "error": err.to_string()
                })).unwrap()),
            UniformResourceWriterAction::CapturableExecUrCreateError(err) =>
                Some(serde_json::to_string_pretty(&json!({
                    "instance": "UniformResourceWriterAction::CapturableExecUrCreateError",
                    "message": "File matched as a potential capturable executable and was executed but could create a new uniform resource",
                    "error": err.to_string()
                })).unwrap()),
            UniformResourceWriterAction::Error(err) =>
                Some(serde_json::to_string_pretty(&json!({
                    "message": "UniformResourceWriterAction::Error(err)",
                    "error": err.to_string()
                })).unwrap()),
        }
    }
}

#[derive(Debug)]
pub struct UniformResourceWriterResult {
    uri: String,
    action: UniformResourceWriterAction,
}

pub trait UniformResourceWriter<Resource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult;

    fn insert_text(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        resource: &ContentResource,
        _entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = resource.uri.clone();

        // Check if this is a JSONL file with the CONTENT_REPLACE_JSON_LINES flag
        if resource.flags.contains(resource::ContentResourceFlags::CONTENT_REPLACE_JSON_LINES) {
            // For large JSONL files, stream line-by-line from disk instead of loading into memory
            if let Some(ingest_args) = &urw_state.ingest_args {
                if ingest_args.storable_resource_max_size > 0
                   && resource.size.unwrap_or(0) > ingest_args.storable_resource_max_size {
                    return self.process_large_jsonl_from_file(urw_state, resource);
                }
            }

            // Handle JSONL line-by-line processing (for files that fit in memory)
            match resource.content_text_supplier.as_ref() {
                Some(text_supplier) => match text_supplier() {
                    Ok(text) => {
                        let content = text.content_text();
                        let lines = content.lines();
                        let mut last_result = None;
                        let mut _line_count = 0;
                        
                        for (line_number, line) in lines.enumerate() {
                            let line = line.trim();
                            if line.is_empty() {
                                continue; // Skip empty lines
                            }
                            
                            // Validate that the line is valid JSON
                            match serde_json::from_str::<serde_json::Value>(line) {
                                Ok(_) => {
                                    // Create a hash for this specific JSON line
                                    let line_hash = {
                                        let mut hasher = sha1::Sha1::new();
                                        hasher.update(line.as_bytes());
                                        format!("{:x}", hasher.finalize())
                                    };
                                    
                                    // Create a unique URI for this line
                                    let line_uri = format!("{}#L{}", resource.uri, line_number + 1);
                                    
                                    // Insert each JSON line as a separate row
                                    match urw_state.ingest_stmts.ins_ur_stmt.query_row(
                                        params![
                                            urw_state.device_id,
                                            urw_state.ingest_session_id,
                                            urw_state.ingest_fs_path_id,
                                            line_uri,
                                            resource.nature,
                                            line,
                                            line_hash,
                                            line.len() as u64,
                                            resource.last_modified_at.unwrap().to_string(),
                                            &None::<String>, // content_fm_body_attrs
                                            &None::<String>, // frontmatter
                                            &None::<String>, // ur_ingest_session_imap_acct_folder_id
                                        ],
                                        |row| row.get(0),
                                    ) {
                                        Ok(new_or_existing_ur_id) => {
                                            _line_count += 1;
                                            last_result = Some(UniformResourceWriterResult {
                                                uri: line_uri,
                                                action: UniformResourceWriterAction::Inserted(new_or_existing_ur_id, None),
                                            });
                                        }
                                        Err(err) => {
                                            return UniformResourceWriterResult {
                                                uri,
                                                action: UniformResourceWriterAction::Error(err.into()),
                                            };
                                        }
                                    }
                                }
                                Err(json_err) => {
                                    return UniformResourceWriterResult {
                                        uri,
                                        action: UniformResourceWriterAction::Error(
                                            anyhow::anyhow!("Invalid JSON on line {}: {}", line_number + 1, json_err)
                                        ),
                                    };
                                }
                            }
                        }
                        
                        // Return the result of the last inserted line, or indicate no lines were processed
                        last_result.unwrap_or(UniformResourceWriterResult {
                            uri,
                            action: UniformResourceWriterAction::ContentUnavailable(),
                        })
                    }
                    Err(err) => UniformResourceWriterResult {
                        uri,
                        action: UniformResourceWriterAction::ContentSupplierError(err),
                    },
                },
                None => UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::ContentUnavailable(),
                },
            }
        } else {
            // Check storable resource max size for non-JSONL text files - store NULL content for large files
            if let Some(ingest_args) = &urw_state.ingest_args {
                if ingest_args.storable_resource_max_size > 0
                   && resource.size.unwrap_or(0) > ingest_args.storable_resource_max_size {
                    return self.insert_resource_with_null_content(urw_state, resource);
                }
            }

            // Regular text file processing
            match resource.content_text_supplier.as_ref() {
                Some(text_supplier) => match text_supplier() {
                    Ok(text) => match urw_state.ingest_stmts.ins_ur_stmt.query_row(
                        params![
                            urw_state.device_id,
                            urw_state.ingest_session_id,
                            urw_state.ingest_fs_path_id,
                            resource.uri,
                            resource.nature,
                            text.content_text(),
                            text.content_digest_hash(),
                            resource.size,
                            resource.last_modified_at.unwrap().to_string(),
                            &None::<String>, // content_fm_body_attrs
                            &None::<String>, // frontmatter
                            &None::<String>, // ur_ingest_session_imap_acct_folder_id
                        ],
                        |row| row.get(0),
                    ) {
                        Ok(new_or_existing_ur_id) => UniformResourceWriterResult {
                            uri,
                            action: UniformResourceWriterAction::Inserted(new_or_existing_ur_id, None),
                        },
                        Err(err) => UniformResourceWriterResult {
                            uri,
                            action: UniformResourceWriterAction::Error(err.into()),
                        },
                    },
                    Err(err) => UniformResourceWriterResult {
                        uri,
                        action: UniformResourceWriterAction::ContentSupplierError(err),
                    },
                },
                None => UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::ContentUnavailable(),
                },
            }
        }
    }

    fn insert_resource_with_null_content(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        resource: &ContentResource,
    ) -> UniformResourceWriterResult {
        let uri = resource.uri.clone();

        // For large files exceeding storable_resource_max_size, we store NULL content and rely on file_path_abs
        // Generate digest from URI + size since content not available
        let content_digest = {
            let mut hasher = sha1::Sha1::new();
            hasher.update(uri.as_bytes());
            if let Some(size) = resource.size {
                hasher.update(size.to_string().as_bytes());
            }
            format!("{:x}", hasher.finalize())
        };

        // Insert with NULL content
        match urw_state.ingest_stmts.ins_ur_stmt.query_row(
            params![
                urw_state.device_id,
                urw_state.ingest_session_id,
                urw_state.ingest_fs_path_id,
                uri,
                resource.nature,
                None::<String>, // NULL content for streaming - prevents SQLITE_TOOBIG
                content_digest,
                resource.size.unwrap_or(0),
                resource.last_modified_at.unwrap().to_string(),
                &None::<String>, // content_fm_body_attrs
                &None::<String>, // frontmatter
                &None::<String>, // ur_ingest_session_imap_acct_folder_id
            ],
            |row| row.get(0),
        ) {
            Ok(uniform_resource_id) => {
                UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::Inserted(
                        uniform_resource_id,
                        Some("LARGE_FILE_NULL_CONTENT".to_string())
                    ),
                }
            }
            Err(err) => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::Error(err.into()),
            },
        }
    }

    fn process_large_jsonl_from_file(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        resource: &ContentResource,
    ) -> UniformResourceWriterResult {
        let uri = resource.uri.clone();

        // For file ingestion, the URI is the file path
        let file_path = std::path::Path::new(&uri);

        // Validate file exists
        if !file_path.exists() {
            return UniformResourceWriterResult {
                uri: uri.clone(),
                action: UniformResourceWriterAction::Error(
                    anyhow::anyhow!("Large JSONL file not found at path: {}", uri)
                ),
            };
        }

        // Open file for streaming line-by-line reading
        let file = match std::fs::File::open(file_path) {
            Ok(f) => f,
            Err(err) => {
                return UniformResourceWriterResult {
                    uri: uri.clone(),
                    action: UniformResourceWriterAction::Error(
                        anyhow::anyhow!("Failed to open large JSONL file: {}", err)
                    ),
                };
            }
        };

        use std::io::{BufRead, BufReader};
        let reader = BufReader::new(file);
        let mut last_result = None;
        let mut line_count = 0;

        // Process each line from the file stream
        for (line_number, line_result) in reader.lines().enumerate() {
            let line = match line_result {
                Ok(l) => l,
                Err(err) => {
                    return UniformResourceWriterResult {
                        uri: uri.clone(),
                        action: UniformResourceWriterAction::Error(
                            anyhow::anyhow!("Failed to read line {} from large JSONL file: {}", line_number + 1, err)
                        ),
                    };
                }
            };

            let line = line.trim();
            if line.is_empty() {
                continue; // Skip empty lines
            }

            // Validate that the line is valid JSON
            match serde_json::from_str::<serde_json::Value>(line) {
                Ok(_) => {
                    // Create a hash for this specific JSON line
                    let line_hash = {
                        let mut hasher = sha1::Sha1::new();
                        hasher.update(line.as_bytes());
                        format!("{:x}", hasher.finalize())
                    };

                    // Create a unique URI for this line
                    let line_uri = format!("{}#L{}", resource.uri, line_number + 1);

                    // Insert each JSON line as a separate row
                    match urw_state.ingest_stmts.ins_ur_stmt.query_row(
                        params![
                            urw_state.device_id,
                            urw_state.ingest_session_id,
                            urw_state.ingest_fs_path_id,
                            line_uri,
                            resource.nature,
                            line,
                            line_hash,
                            line.len() as u64,
                            resource.last_modified_at.unwrap().to_string(),
                            &None::<String>, // content_fm_body_attrs
                            &None::<String>, // frontmatter
                            &None::<String>, // ur_ingest_session_imap_acct_folder_id
                        ],
                        |row| row.get(0),
                    ) {
                        Ok(new_or_existing_ur_id) => {
                            line_count += 1;
                            last_result = Some(UniformResourceWriterResult {
                                uri: line_uri,
                                action: UniformResourceWriterAction::Inserted(
                                    new_or_existing_ur_id,
                                    Some(format!("LARGE_JSONL_STREAMING_L{}", line_count))
                                ),
                            });
                        }
                        Err(err) => {
                            return UniformResourceWriterResult {
                                uri: uri.clone(),
                                action: UniformResourceWriterAction::Error(err.into()),
                            };
                        }
                    }
                }
                Err(json_err) => {
                    return UniformResourceWriterResult {
                        uri: uri.clone(),
                        action: UniformResourceWriterAction::Error(
                            anyhow::anyhow!("Invalid JSON on line {} in large JSONL file: {}", line_number + 1, json_err)
                        ),
                    };
                }
            }
        }

        // Return the result of the last inserted line, or indicate no lines were processed
        last_result.unwrap_or(UniformResourceWriterResult {
            uri: uri.clone(),
            action: UniformResourceWriterAction::ContentUnavailable(),
        })
    }

    fn insert_binary(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        resource: &ContentResource,
        bc: Box<dyn BinaryContent>,
        _entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = resource.uri.clone();

        // Check storable resource max size - store NULL content for large binary files
        if let Some(ingest_args) = &urw_state.ingest_args {
            if ingest_args.storable_resource_max_size > 0
               && resource.size.unwrap_or(0) > ingest_args.storable_resource_max_size {
                return self.insert_resource_with_null_content(urw_state, resource);
            }
        }

        // Extract metadata if the resource has the metadata flag
        let metadata_json = if resource.flags.contains(resource::ContentResourceFlags::CONTENT_ACQUIRABLE_METADATA) {
            match resource.extract_metadata() {
                Ok(Some(metadata)) => {
                    match serde_json::to_string(&metadata) {
                        Ok(json_str) => Some(json_str),
                        Err(e) => {
                            eprintln!("Failed to serialize metadata for {}: {}", resource.uri, e);
                            None
                        }
                    }
                }
                Ok(None) => None,
                Err(e) => {
                    eprintln!("Failed to extract metadata for {}: {}", resource.uri, e);
                    None
                }
            }
        } else {
            None
        };

        // Transform to markdown if the resource has the transform flag
        let markdown_content = if resource.flags.contains(resource::ContentResourceFlags::CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN) {
            match resource.transform_to_markdown() {
                Ok(Some(markdown)) => Some(markdown),
                Ok(None) => None,
                Err(e) => {
                    // Store transformation error in diagnostics for better debugging
                    eprintln!("Markdown transformation failed for {}: {}", resource.uri, e);
                    None
                }
            }
        } else {
            None
        };

        // Prepare frontmatter JSON if we have markdown content
        let frontmatter_json = if let Some(_markdown) = &markdown_content {
            let mut frontmatter = serde_json::Map::new();
            frontmatter.insert("transformed_to_markdown".to_string(), serde_json::Value::Bool(true));
            if let Some(nature) = &resource.nature {
                frontmatter.insert("original_format".to_string(), serde_json::Value::String(nature.clone()));
            }
            
            serde_json::to_string(&frontmatter).ok()
        } else {
            None
        };

        // Always store the original file with its correct nature
        let original_result = urw_state.ingest_stmts.ins_ur_stmt.query_row(
            params![
                urw_state.device_id,
                urw_state.ingest_session_id,
                urw_state.ingest_fs_path_id,
                resource.uri,
                resource.nature,  // Keep original nature (pdf, docx, etc.)
                rusqlite::types::Value::Blob(bc.content_binary().clone()), // Store original binary content
                bc.content_digest_hash(),
                resource.size,
                resource.last_modified_at.unwrap().to_string(),
                metadata_json.as_deref(), // content_fm_body_attrs
                frontmatter_json.as_deref(), // frontmatter
                &None::<String>, // ur_ingest_session_imap_acct_folder_id
            ],
            |row| row.get(0),
        );

        // If we have markdown content, store it as a transformation
        if let Some(markdown) = markdown_content {
            if let Ok(uniform_resource_id) = &original_result {
                let markdown_hash = {
                    let mut hasher = sha1::Sha1::new();
                    hasher.update(markdown.as_bytes());
                    format!("{:x}", hasher.finalize())
                };

                // Store the markdown transformation in uniform_resource_transform
                let transform_uri = format!("{}/md", resource.uri);
                let _transform_result = urw_state.ingest_stmts.ins_ur_transform_stmt.query_row(
                    params![
                        uniform_resource_id,
                        transform_uri,
                        "md", // nature of the transformation
                        markdown_hash,
                        markdown,
                        markdown.len(),
                        serde_json::to_string(&serde_json::json!({
                            "transformer": "markitdown",
                            "original_nature": resource.nature,
                            "transformation_type": "document_to_markdown"
                        })).unwrap(),
                    ],
                    |row| row.get::<_, String>(0),
                );
            }
        }

        match original_result {
            Ok(new_or_existing_ur_id) => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::Inserted(new_or_existing_ur_id, None),
            },
            Err(err) => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::Error(err.into()),
            },
        }
    }
}

// this is the unknown resource content handler
impl UniformResourceWriter<ContentResource> for ContentResource {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = self.uri.clone();
        match urw_state.ingest_stmts.ins_ur_stmt.query_row(
            params![
                urw_state.device_id,
                urw_state.ingest_session_id,
                urw_state.ingest_fs_path_id,
                self.uri,
                self.nature,
                &None::<String>,   // not storing content
                String::from("-"), // no hash being computed
                self.size,
                self.last_modified_at.unwrap().to_string(),
                &None::<String>, // content_fm_body_attrs
                &None::<String>, // frontmatter
                &None::<String>, // ur_ingest_session_imap_acct_folder_id
            ],
            |row| row.get(0),
        ) {
            Ok(new_or_existing_ur_id) => {
                let nature_info = if let Some(alternate) = entry.tried_alternate_nature.clone() {
                    alternate
                } else {
                    self.nature.clone().unwrap_or("?".to_string())
                };
                let diagnostic_msg = format!(
                    "File type '{}' was recognized but no content processing is configured for this extension. The file has been recorded in the database but content was not extracted. To enable content processing, this file type needs to be added to the content acquisition patterns or transform rules.",
                    nature_info
                );
                UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::Inserted(
                        new_or_existing_ur_id,
                        Some(diagnostic_msg),
                    ),
                }
            },
            Err(err) => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::Error(err.into()),
            },
        }
    }
}

impl UniformResourceWriter<ContentResource> for CapturableExecResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        // if resources collection instance wants to, store the executable as a uniform_resource itself so we have history;
        self.insert_text(urw_state, &self.resource, entry);

        // now try to execute the capturable executable and store its output
        match &self.executable {
            CapturableExecutable::UriShellExecutive(
                executive,
                interpretable_code,
                nature,
                is_batched_sql,
            ) => {
                let stdin = urw_state.capturable_exec_ctx(entry);

                // Use streaming execution only for file-based executables to avoid memory issues.
                // For DenoTaskShellLine (shell command strings), use the regular execution path
                // which properly handles shell command parsing via deno_task_shell.
                let is_file_executable = std::path::Path::new(interpretable_code).exists();
                if is_file_executable {
                    use resource::shell::execute_subprocess_streaming;
                    use sha1::Digest;

                    // Use direct streaming execution with chunked storage
                    let command_path = interpretable_code.clone();
                    let line_count = std::sync::Arc::new(std::sync::Mutex::new(0u32));
                    let json_count = std::sync::Arc::new(std::sync::Mutex::new(0u32));
                    let total_bytes = std::sync::Arc::new(std::sync::Mutex::new(0usize));
                    let chunk_buffer = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
                    let _chunk_size = 1000; // Process in chunks of 1000 lines
                    
                    let count_clone = line_count.clone();
                    let json_clone = json_count.clone();
                    let bytes_clone = total_bytes.clone();
                    let buffer_clone = chunk_buffer.clone();
                    
                    match execute_subprocess_streaming(&command_path, stdin.clone(), move |line| {
                        let mut count = count_clone.lock().unwrap();
                        *count += 1;
                        
                        // Skip empty lines
                        if line.trim().is_empty() {
                            return Ok(());
                        }
                        
                        // Track bytes
                        {
                            let mut bytes = bytes_clone.lock().unwrap();
                            *bytes += line.len();
                        }
                        
                        // Count JSON lines
                        if serde_json::from_str::<serde_json::Value>(line).is_ok() {
                            let mut json_count = json_clone.lock().unwrap();
                            *json_count += 1;
                        }
                        
                        // Add to chunk buffer
                        {
                            let mut buffer = buffer_clone.lock().unwrap();
                            buffer.push(line.to_string());
                            
                            // When chunk is full, we could process it here
                            // For now, we'll process all at the end to avoid complexity
                        }
                        
                        Ok(())
                    }) {
                        Ok(_shell_result) => {
                            let final_count = *line_count.lock().unwrap();
                            let final_json_count = *json_count.lock().unwrap();
                            let final_bytes = *total_bytes.lock().unwrap();
                            let buffer = chunk_buffer.lock().unwrap();
                            
                            // Check if this should be processed as JSONL line-by-line
                            if !buffer.is_empty() {
                                // Detect if this is a JSONL emitter by checking the filename pattern
                                let should_process_as_jsonl = self.resource.uri.contains(".surveilr[singer].") 
                                    || self.resource.uri.contains(".surveilr[meltano].") 
                                    || self.resource.uri.contains(".surveilr[airbyte].")
                                    || self.resource.uri.contains(".surveilr[jsonl].");
                                
                                if should_process_as_jsonl && final_json_count > 0 {
                                    // Process each JSON line separately like JSONL files
                                    for (line_number, line) in buffer.iter().enumerate() {
                                        let line = line.trim();
                                        if line.is_empty() || serde_json::from_str::<serde_json::Value>(line).is_err() {
                                            continue;
                                        }
                                        
                                        // Normalize Singer RECORD content before hashing to avoid duplicates from time_extracted
                                        let normalize_timestamps = urw_state.ingest_args
                                            .map(|args| args.normalize_singer_timestamps)
                                            .unwrap_or(true); // Default to true if no args
                                        
                                        let normalized_content = if normalize_timestamps {
                                            if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(line) {
                                                if let Some(obj) = json_value.as_object() {
                                                    if obj.get("type").and_then(|v| v.as_str()) == Some("RECORD") {
                                                        // For Singer RECORD messages, remove time_extracted before hashing
                                                        let mut normalized = obj.clone();
                                                        normalized.remove("time_extracted");
                                                        serde_json::to_string(&normalized).unwrap_or_else(|_| line.to_string())
                                                    } else {
                                                        line.to_string()
                                                    }
                                                } else {
                                                    line.to_string()
                                                }
                                            } else {
                                                line.to_string()
                                            }
                                        } else {
                                            // Don't normalize, use original content
                                            line.to_string()
                                        };
                                        
                                        let line_hash = format!("{:x}", sha1::Sha1::digest(normalized_content.as_bytes()));

                                        // For Singer RECORD messages, create deterministic line number based on record ID
                                        // This ensures same RECORD always gets same URI, enabling deduplication
                                        let line_uri = if normalize_timestamps {
                                            if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(&normalized_content) {
                                                if let Some(obj) = json_value.as_object() {
                                                    if obj.get("type").and_then(|v| v.as_str()) == Some("RECORD") {
                                                        // Extract record ID to create deterministic line number
                                                        if let Some(record) = obj.get("record").and_then(|v| v.as_object()) {
                                                            if let Some(id_value) = record.get("id") {
                                                                // Hash the ID to get a consistent "line number"
                                                                let id_str = match id_value {
                                                                    serde_json::Value::Number(n) => n.to_string(),
                                                                    serde_json::Value::String(s) => s.clone(),
                                                                    _ => serde_json::to_string(id_value).unwrap_or_default()
                                                                };
                                                                let id_hash = format!("{:x}", sha1::Sha1::digest(id_str.as_bytes()));
                                                                // Use first 8 hex chars as deterministic line number
                                                                let deterministic_line = u32::from_str_radix(&id_hash[..8], 16).unwrap_or(line_number as u32 + 1);
                                                                format!("{}#L{}", self.resource.uri, deterministic_line)
                                                            } else {
                                                                // No ID, use content hash for line number
                                                                let deterministic_line = u32::from_str_radix(&line_hash[..8], 16).unwrap_or(line_number as u32 + 1);
                                                                format!("{}#L{}", self.resource.uri, deterministic_line)
                                                            }
                                                        } else {
                                                            format!("{}#L{}", self.resource.uri, line_number + 1)
                                                        }
                                                    } else {
                                                        format!("{}#L{}", self.resource.uri, line_number + 1)
                                                    }
                                                } else {
                                                    format!("{}#L{}", self.resource.uri, line_number + 1)
                                                }
                                            } else {
                                                format!("{}#L{}", self.resource.uri, line_number + 1)
                                            }
                                        } else {
                                            format!("{}#L{}", self.resource.uri, line_number + 1)
                                        };

                                        // Insert each JSON line as a separate row (use normalized content)
                                        let _ = urw_state.ingest_stmts.ins_ur_stmt.query_row(
                                            params![
                                                urw_state.device_id,
                                                urw_state.ingest_session_id,
                                                urw_state.ingest_fs_path_id,
                                                line_uri,
                                                "jsonl", // Set nature as jsonl for line-by-line entries
                                                normalized_content, // Use normalized content without time_extracted
                                                line_hash,
                                                normalized_content.len() as u64, // Use normalized length
                                                chrono::Utc::now().to_string(),
                                                &None::<String>,
                                                &None::<String>,
                                                &None::<String>,
                                            ],
                                            |row| row.get::<_, String>(0),
                                        );
                                    }
                                } else {
                                    // Regular processing for non-JSONL output
                                    let combined_output = buffer.join("\n");
                                    let output_size = combined_output.len();
                                    
                                    let hash = format!("{:x}", sha1::Sha1::digest(combined_output.as_bytes()));
                                    let output_res = ContentResource {
                                        flags: self.resource.flags,
                                        uri: self.resource.uri.clone(),
                                        nature: Some(nature.clone()),
                                        size: Some(output_size.try_into().unwrap()),
                                        created_at: Some(chrono::Utc::now()),
                                        last_modified_at: Some(chrono::Utc::now()),
                                        content_binary_supplier: None,
                                        content_text_supplier: Some(Box::new({
                                            let output = combined_output.clone();
                                            let hash = hash.clone();
                                            move || -> Result<Box<dyn resource::TextContent>, Box<dyn std::error::Error>> {
                                                Ok(Box::new(resource::ResourceTextContent { 
                                                    text: output.clone(), 
                                                    hash: hash.clone() 
                                                }) as Box<dyn resource::TextContent>)
                                            }
                                        })),
                                    };
                                    
                                    let _insert_result = self.insert_text(urw_state, &output_res, entry);
                                }
                            }
                            
                            return UniformResourceWriterResult {
                                uri: self.resource.uri.clone(),
                                action: UniformResourceWriterAction::Inserted(
                                    self.resource.uri.clone(),
                                    Some(format!("Streamed and stored {} lines ({} JSON, {} bytes) from capturable executable", final_count, final_json_count, final_bytes))
                                ),
                            };
                        },
                        Err(streaming_err) => {
                            return UniformResourceWriterResult {
                                uri: self.resource.uri.clone(),
                                action: UniformResourceWriterAction::CapturableExecError(streaming_err),
                            };
                        }
                    }
                }
                
                // Fallback to original non-streaming execution for non-JSONL outputs
                match executive.execute(stdin.clone()) {
                    Ok(shell_result) => {
                        let captured_executable_diags = json!({
                            "args": [],
                            "interpretable-code": interpretable_code,
                            "stdin": stdin.json(),
                            "exit-status": format!("{:?}", shell_result.status),
                            "stderr": shell_result.stderr,
                        });

                        if shell_result.success() {
                            if *is_batched_sql {
                                // the text is considered SQL and should be executed by the
                                // caller so we do not store anything in uniform_resource here.
                                return UniformResourceWriterResult {
                                    uri: self.resource.uri.clone(),
                                    action:
                                        UniformResourceWriterAction::CapturedExecutableSqlOutput(
                                            shell_result.stdout,
                                            captured_executable_diags,
                                        ),
                                };
                            }

                            let hash = shell_result.stdout_hash();
                            let output_res = ContentResource {
                                flags: self.resource.flags,
                                uri: self.resource.uri.clone(),
                                nature: Some(nature.clone()),
                                size: Some(shell_result.stdout.len().try_into().unwrap()),
                                created_at: Some(chrono::Utc::now()),
                                last_modified_at: Some(chrono::Utc::now()),
                                content_binary_supplier: None,
                                content_text_supplier: Some(Box::new(
                                    move || -> Result<Box<dyn TextContent>, Box<dyn std::error::Error>> {
                                        // TODO: do we really need to make clone these, can't we just
                                        // pass in self.executable.capturable_exec_text_supplier!?!?
                                        Ok(Box::new(ResourceTextContent { text: shell_result.stdout.clone(), hash: hash.clone() })
                                            as Box<dyn TextContent>)
                                    },
                                )),
                            };

                            match urw_state.resources.uniform_resource(output_res) {
                                Ok(output_ur) => {
                                    let ur = *(output_ur);
                                    let inserted_output =
                                        insert_uniform_resource(&ur, urw_state, entry);
                                    match inserted_output.action {
                                        UniformResourceWriterAction::Inserted(ur_id, ur_status) => {
                                            UniformResourceWriterResult {
                                                uri: inserted_output.uri,
                                                action: UniformResourceWriterAction::InsertedExecutableOutput(ur_id, ur_status,
                                                    captured_executable_diags),
                                            }
                                        },
                                        _ => inserted_output
                                    }
                                }
                                Err(err) => UniformResourceWriterResult {
                                    uri: self.resource.uri.clone(),
                                    action:
                                        UniformResourceWriterAction::CapturableExecUrCreateError(
                                            err,
                                        ),
                                },
                            }
                        } else {
                            UniformResourceWriterResult {
                                uri: self.resource.uri.clone(),
                                action: UniformResourceWriterAction::CapturedExecutableNonZeroExit(
                                    shell_result,
                                    captured_executable_diags,
                                ),
                            }
                        }
                    }
                    Err(err) => UniformResourceWriterResult {
                        uri: self.resource.uri.clone(),
                        action: UniformResourceWriterAction::CapturableExecError(err),
                    },
                }
            }
            CapturableExecutable::RequestedButNotExecutable(_src) => UniformResourceWriterResult {
                uri: self.resource.uri.clone(),
                action: UniformResourceWriterAction::CapturableExecNotExecutable(),
            },
        }
    }
}

impl UniformResourceWriter<ContentResource> for HtmlResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        self.insert_text(urw_state, &self.resource, entry)
    }
}

impl UniformResourceWriter<ContentResource> for ImageResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = self.resource.uri.clone();
        match self.resource.content_binary_supplier.as_ref() {
            Some(image_supplier) => match image_supplier() {
                Ok(image_src) => self.insert_binary(urw_state, &self.resource, image_src, entry),
                Err(err) => UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::ContentSupplierError(err),
                },
            },
            None => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::ContentUnavailable(),
            },
        }
    }
}

impl UniformResourceWriter<ContentResource> for JsonResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        self.insert_text(urw_state, &self.resource, entry)
    }
}


impl UniformResourceWriter<ContentResource> for JsonableTextResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        self.insert_text(urw_state, &self.resource, entry)
    }
}

impl UniformResourceWriter<ContentResource> for MarkdownResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        _entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = self.resource.uri.clone();
        match self.resource.content_text_supplier.as_ref() {
            Some(md_supplier) => match md_supplier() {
                Ok(markdown_src) => {
                    let mut fm_attrs = None::<String>;
                    let mut fm_json: Option<String> = None::<String>;
                    let (_, fm_raw, fm_json_value, fm_body) = markdown_src.frontmatter();
                    if fm_json_value.is_ok() {
                        fm_json = Some(serde_json::to_string_pretty(&fm_json_value.ok()).unwrap());
                        // this needs to be JSON parse'd first so that stringify later will work properly
                        let attrs_json: serde_json::Value =
                            serde_json::from_str(&fm_json.clone().unwrap()).unwrap();
                        let fm_attrs_value = serde_json::json!({
                            "frontMatter": fm_raw.unwrap(),
                            "body": fm_body,
                            "attrs": attrs_json
                        });
                        fm_attrs = Some(serde_json::to_string_pretty(&fm_attrs_value).unwrap());
                    }
                    let uri = self.resource.uri.to_string();
                    match urw_state.ingest_stmts.ins_ur_stmt.query_row(
                        params![
                            urw_state.device_id,
                            urw_state.ingest_session_id,
                            urw_state.ingest_fs_path_id,
                            self.resource.uri,
                            self.resource.nature,
                            markdown_src.content_text(),
                            markdown_src.content_digest_hash(),
                            self.resource.size,
                            self.resource.last_modified_at.unwrap().to_string(),
                            fm_attrs,
                            fm_json,
                            &None::<String>, // ur_ingest_session_imap_acct_folder_id
                        ],
                        |row| row.get(0),
                    ) {
                        Ok(new_or_existing_ur_id) => UniformResourceWriterResult {
                            uri,
                            action: UniformResourceWriterAction::Inserted(
                                new_or_existing_ur_id,
                                None,
                            ),
                        },
                        Err(err) => UniformResourceWriterResult {
                            uri,
                            action: UniformResourceWriterAction::Error(err.into()),
                        },
                    }
                }
                Err(err) => UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::ContentSupplierError(err),
                },
            },
            None => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::ContentUnavailable(),
            },
        }
    }
}

impl UniformResourceWriter<ContentResource> for PlainTextResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        self.insert_text(urw_state, &self.resource, entry)
    }
}

impl UniformResourceWriter<ContentResource> for SourceCodeResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        self.insert_text(urw_state, &self.resource, entry)
    }
}

impl UniformResourceWriter<ContentResource> for XSVResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        self.insert_text(urw_state, &self.resource, entry)
    }
}

impl UniformResourceWriter<ContentResource> for OfficeFileResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = self.resource.uri.clone();
        match self.resource.content_binary_supplier.as_ref() {
            Some(office_file_supplier) => match office_file_supplier() {
                Ok(file_src) => self.insert_binary(urw_state, &self.resource, file_src, entry),
                Err(err) => UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::ContentSupplierError(err),
                },
            },
            None => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::ContentUnavailable(),
            },
        }
    }
}

impl UniformResourceWriter<ContentResource> for ArchiveResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = self.resource.uri.clone();
        match self.resource.content_binary_supplier.as_ref() {
            Some(archive_supplier) => match archive_supplier() {
                Ok(archive_src) => self.insert_binary(urw_state, &self.resource, archive_src, entry),
                Err(err) => UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::ContentSupplierError(err),
                },
            },
            None => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::ContentUnavailable(),
            },
        }
    }
}

impl UniformResourceWriter<ContentResource> for MediaResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = self.resource.uri.clone();
        match self.resource.content_binary_supplier.as_ref() {
            Some(media_supplier) => match media_supplier() {
                Ok(media_src) => self.insert_binary(urw_state, &self.resource, media_src, entry),
                Err(err) => UniformResourceWriterResult {
                    uri,
                    action: UniformResourceWriterAction::ContentSupplierError(err),
                },
            },
            None => UniformResourceWriterResult {
                uri,
                action: UniformResourceWriterAction::ContentUnavailable(),
            },
        }
    }
}

impl UniformResourceWriter<ContentResource> for XmlResource<ContentResource> {
    fn insert(
        &self,
        urw_state: &mut UniformResourceWriterState<'_, '_>,
        entry: &mut UniformResourceWriterEntry,
    ) -> UniformResourceWriterResult {
        let uri = &self.resource.uri;
        let ur_res = self.insert_text(urw_state, &self.resource, entry);

        if let UniformResourceWriterAction::Inserted(ur_id, _) = &ur_res.action {
            let (json, hash) = match self.transform_to_json() {
                Ok(s) => s,
                Err(err) => {
                    return UniformResourceWriterResult {
                        uri: uri.to_string(),
                        action: UniformResourceWriterAction::Error(err),
                    };
                }
            };

            let elaboration = UniformResourceTransformerElaboration {
                uniform_resource_id: ur_id.clone(),
                new_table: None,
                from_nature: String::from("xml"),
                to_nature: String::from("json"),
                cmd: String::from(""),
            };
            match urw_state.ingest_stmts.ins_ur_transform_stmt.query_row(
                params![
                    ur_id,
                    self.resource.uri.to_string(),
                    "json".to_string(),
                    hash,
                    json,
                    json.len(),
                    serde_json::to_string(&elaboration).unwrap(),
                ],
                |row| row.get::<_, String>(0),
            ) {
                Ok(_transform_id) => UniformResourceWriterResult {
                    uri: uri.to_string(),
                    action: UniformResourceWriterAction::Inserted(ur_id.clone(), None),
                },
                Err(err) => UniformResourceWriterResult {
                    uri: uri.to_string(),
                    action: UniformResourceWriterAction::Error(err.into()),
                },
            }
        } else {
            ur_res
        }
    }
}

fn insert_uniform_resource(
    resource: &UniformResource<ContentResource>,
    urw_state: &mut UniformResourceWriterState<'_, '_>,
    entry: &mut UniformResourceWriterEntry,
) -> UniformResourceWriterResult {
    match resource {
        UniformResource::CapturableExec(capturable) => capturable.insert(urw_state, entry),
        UniformResource::Html(html) => html.insert(urw_state, entry),
        UniformResource::Json(json) => json.insert(urw_state, entry),
        UniformResource::JsonableText(jtr) => jtr.insert(urw_state, entry),
        UniformResource::Image(img) => img.insert(urw_state, entry),
        UniformResource::Markdown(md) => md.insert(urw_state, entry),
        UniformResource::PlainText(txt) => txt.insert(urw_state, entry),
        UniformResource::SourceCode(sc) => sc.insert(urw_state, entry),
        UniformResource::Xml(xml) => xml.insert(urw_state, entry),
        UniformResource::Xsv(xsv) => xsv.insert(urw_state, entry),
        UniformResource::OfficeFile(file) => file.insert(urw_state, entry),
        UniformResource::Archive(archive) => archive.insert(urw_state, entry),
        UniformResource::Media(media) => media.insert(urw_state, entry),
        UniformResource::Unknown(unknown, tried_alternate_nature) => {
            if let Some(tried_alternate_nature) = tried_alternate_nature {
                entry.tried_alternate_nature = Some(tried_alternate_nature.clone());
            }
            unknown.insert(urw_state, entry)
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct IngestFilesBehavior {
    pub classifier: EncounterableResourcePathClassifier,
    pub root_fs_paths: Vec<String>,
}

impl IngestFilesBehavior {
    pub fn from_ingest_args(args: &IngestFilesArgs, conn: &Connection) -> anyhow::Result<Self> {
        // the names in `args` are convenient for CLI usage but the struct
        // field names in IngestBehavior should be longer and more descriptive
        // since IngestBehavior is stored as activity in the database.
        
        let classifier = EncounterableResourcePathClassifier::default_from_conn(conn)?;
        

        Ok(IngestFilesBehavior {
            classifier,
            root_fs_paths: args.root_fs_path.clone(),
        })
    }
}

// #[autometrics]

#[derive(Serialize, Deserialize)]
pub struct IngestTasksBehavior {
    pub lines: Vec<String>,         // what was given
    pub encounterable: Vec<String>, // after filtering for comments, blanks, etc.
}

impl IngestTasksBehavior {
    #[autometrics]
    pub fn from_stdin() -> Self {
        let lines: Vec<_> = std::io::stdin()
            .lines()
            .map(Result::ok)
            .map(|t| t.unwrap())
            .collect();
        IngestTasksBehavior {
            lines: lines.clone(),
            encounterable: lines,
        }
    }

    #[autometrics]
    pub fn persistable_json_text(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
