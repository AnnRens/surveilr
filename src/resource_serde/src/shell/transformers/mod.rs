use std::collections::HashSet;

use anyhow::{Context,anyhow};
use common::{query_sql_rows, internal_dependencies_versions};
use rusqlite::{params, Connection, OptionalExtension, Result as RusqliteResult, ToSql, Transaction};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use ulid::Ulid;

mod csv;
mod html;
mod md;
mod singer;
mod singer_adapter;
mod owl_adapter;
mod schema_ontology_generator;
mod xml;

use crate::{
    ingest::INS_UR_TRANSFORM_SQL,
    persist::{DbConn, upserted_device},
};
pub use csv::CsvTransformer;
pub use html::HtmlTransformer;
pub use md::MarkdownTransformer;
pub use singer::SingerTransformer;
pub use singer_adapter::SingerAdapter;
pub use owl_adapter::OwlAdapter;
pub use schema_ontology_generator::SchemaOntologyGenerator;
pub use xml::XmlTransformer;

use super::{
    execution_statements::ExecutionStatements,
    orchestration::{
        ExecutionNature, InsertableOrchestrableData, OrchestratedItem, OrchestrationNature,
        SessionExecution, SessionState,
    },
    TRANSFORM_CSV, TRANSFORM_HTML, TRANSFORM_XML, TRANSFORM_MARKDOWN, TRANSFORM_SINGER,
};

query_sql_rows!(
    get_content_by_nature,
    "SELECT content, uniform_resource_id, uri FROM uniform_resource WHERE nature = ?",
    nature: &str;
    content: String, uniform_resource_id: String, uri: String
);

#[derive(Debug)]
/// A transformed content
pub struct TransformedContent {
    /// Uniform Resource ID
    pub ur_id: String,
    pub uri: String,
    pub content: Vec<serde_json::Value>,
    pub elaboration: UniformResourceTransformerElaboration,
}

#[derive(Debug)]
/// A transformed content
pub struct ResourceContent {
    /// Uniform Resource ID
    pub ur_id: String,
    pub uri: String,
    pub content: String,
    /// Absolute file path for streaming mode (when content is NULL)
    pub file_path_abs: Option<String>,
}

#[derive(Debug)]
/// The extension to convert the transformed content to
pub enum TransformExt {
    Json,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// This stands for elaboration on what was transformed
pub struct UniformResourceTransformerElaboration {
    /// The Uniform Resource ID of the row
    pub uniform_resource_id: String,
    /// Sometimes, transformation entails converting the row into a new table. The new table name
    pub new_table: Option<String>,
    /// The nature of the uniform resource content to be transformed
    pub from_nature: String,
    /// The target nature to be transformed into
    pub to_nature: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
}

/// A transformer trait that should be implemented by all transformers
pub trait Transformer {
    /// The file extension for the group of resources to be transformed
    fn nature(&self) -> &'static str;
    /// Returns a handle to the underlying DbConn
    fn db_path(&self) -> String;
    /// The full CLI command that was executed for this transformation to occur
    fn cli_command(&self) -> String;
    fn reduce_data_duplication(&self) -> bool;
    fn reset_transforms(&self) -> bool;

    /// Create or get existing orchestration nature ID for this transformer
    fn create_orchestration_nature_id(&self, tx: &Transaction) -> anyhow::Result<String> {
        let (nature_id, nature_label): (String, &str) = match self.nature() {
            "csv" => (OrchestrationNature::TransformCsv.to_string(), TRANSFORM_CSV),
            "html" => (OrchestrationNature::TransformHtml.to_string(), TRANSFORM_HTML),
            "xml" => (OrchestrationNature::TransformXml.to_string(), TRANSFORM_XML),
            "md" | "markdown" => (OrchestrationNature::TransformMarkdown.to_string(), TRANSFORM_MARKDOWN),
            "singer" => (OrchestrationNature::TransformSinger.to_string(), TRANSFORM_SINGER),
            _ => (Ulid::new().to_string(), "Unknown Transform"),
        };

        let orchestration_nature_id: Option<String> = tx
            .query_row(
                "SELECT orchestration_nature_id FROM orchestration_nature WHERE nature = ?",
                params![nature_label],
                |row| row.get(0),
            )
            .optional()?;

        let id = match orchestration_nature_id {
            Some(existing_id) => existing_id,
            None => {
                tx.execute(
                    "INSERT INTO orchestration_nature (orchestration_nature_id, nature) VALUES (?, ?)",
                    params![nature_id, nature_label],
                )?;
                nature_id.to_string()
            }
        };

        Ok(id)
    }
    /// Fetches all the resources matching the specified extension from the RSSD.
    /// Returns the `uniform_resource_id`, content and uri.
    fn resources(&self, tx: &Transaction) -> anyhow::Result<Vec<ResourceContent>> {
        let mut results = Vec::new();

        // For CSV, join to get file_path_abs for streaming mode (when content is NULL)
        let sql = if self.nature() == "csv" {
            "SELECT ur.content, ur.uniform_resource_id, ur.uri, pe.file_path_abs
             FROM uniform_resource ur
             LEFT JOIN ur_ingest_session_fs_path_entry pe
               ON ur.uniform_resource_id = pe.uniform_resource_id
             WHERE ur.nature = ?"
        } else {
            "SELECT content, uniform_resource_id, uri, NULL as file_path_abs
             FROM uniform_resource
             WHERE nature = ?"
        };

        let mut stmt = tx.prepare_cached(sql)?;
        let mut rows = stmt.query(params![self.nature()])?;
        while let Some(row) = rows.next()? {
            let content: Option<String> = row.get(0)?;
            let file_path_abs: Option<String> = row.get(3)?;

            results.push(ResourceContent {
                ur_id: row.get(1)?,
                uri: row.get(2)?,
                content: content.unwrap_or_default(), // Empty string if NULL
                file_path_abs,
            })
        }

        Ok(results)
    }
    /// Implement specific resource transformation
    fn transform(&mut self, tx: &Transaction) -> anyhow::Result<Vec<TransformedContent>>;

    /// Set the `content` field of the corresponding Uniform Resource to NULL
    fn null_ur_content(&self, tx: &Transaction) -> anyhow::Result<()> {
        let resources = self.resources(tx)?;
        for resource in resources {
            tx.execute(
                "UPDATE \"uniform_resource\" SET \"content\" = NULL WHERE \"uniform_resource_id\" = ?;",
                params![resource.ur_id]
            )?;
        }
        Ok(())
    }

    fn orchestrate_item(
        &self,
        transformed_resource: &TransformedContent,
        tx: &Transaction,
        orchestration_session_id: &str,
    ) -> anyhow::Result<()> {
        let elaboration_value = serde_json::to_value(&transformed_resource.elaboration)?;

        let session_state = SessionState {
            from_state: transformed_resource.elaboration.from_nature.clone(),
            to_state: transformed_resource.elaboration.to_nature.clone(),
            transition_result: Some(serde_json::to_value(transformed_resource.content.clone())?),
            transition_reason: None,
            transitioned_at: None,
            elaboration: Some(elaboration_value.clone()),
        };

        let session_exec = SessionExecution {
            exec_nature: ExecutionNature::Transformation,
            exec_code: 0,
            exec_identity: format!("surveilr-transform-{}", self.nature()),
            exec_status: String::from("SUCCESS"),
            elaboration: Some(elaboration_value),
            ..Default::default()
        };

        let item = OrchestratedItem {
            state: session_state,
            exec: session_exec,
            session_issue: Default::default(),
        };

        item.insert(
            tx,
            Some((
                orchestration_session_id.to_string(),
                "cli".to_string(),
                String::from(""),
            )),
        )
        .unwrap();

        Ok(())
    }

    /// Inserts the transformed resource into `uniform_resource_transform`
    fn insert(&mut self) -> anyhow::Result<()> {
        let db_path = self.db_path();
        let mut dbc = DbConn::new(&db_path, 0, None)
            .with_context(|| format!("[orchestrate] SQLite transaction in {db_path}"))?;

        if self.nature() == "csv" {
            dbc.initialize_csv_extension()?;
        }

        let tx = dbc
            .init(None, None)
            .with_context(|| "[orchestrate] Failed to start a database transaction")?;

        // Create orchestration session
        let stmts = ExecutionStatements::new();
        let (mut version, _) = internal_dependencies_versions();
        version.push_str(&format!("\nsurveilr: {}", env!("CARGO_PKG_VERSION")));
        let (device_id, _) = upserted_device(&tx, &common::DEVICE)?;

        let orchestration_nature_id = self.create_orchestration_nature_id(&tx)
            .with_context(|| "[transform]: creating orchestration nature")?;

        let orchestration_session_id = stmts
            .execute_orchestration_start(
                &tx,
                params![
                    &device_id,
                    &orchestration_nature_id,
                    &version,
                    &None::<String>,
                    &None::<String>,
                    &None::<String>,
                    &None::<String>
                ],
            )
            .with_context(|| "[transform]: creating orchestration session")?;

        {
            let mut stmt = tx.prepare(INS_UR_TRANSFORM_SQL)?;

            let transformed_resources = &self.transform(&tx)?;

            if self.reset_transforms() {
                let mut delete_transforms_stmt = tx.prepare(
                    "DELETE FROM uniform_resource_transform
                    WHERE uniform_resource_id IN (
                        SELECT urt.uniform_resource_id
                        FROM uniform_resource_transform urt
                        JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
                        WHERE ur.nature = ?1 AND urt.uniform_resource_id = ?2
                    );
                    ",
                )?;
                let hash_set: HashSet<_> = transformed_resources
                    .iter()
                    .map(|t| t.ur_id.clone())
                    .collect();
                // println!("{hash_set:#?}");
                for id in hash_set {
                    delete_transforms_stmt.execute([self.nature(), &id])?;
                }
            }

            for tc in transformed_resources {
                let content_text = serde_json::to_string(&tc.content)
                    .with_context(|| format!("failed to serialize transformed content for ur_id={}", tc.ur_id))?;


                validate_json_text(&content_text)
                    .with_context(|| format!("invalid JSON for transformed content ur_id={}", tc.ur_id))?;
                let size = content_text.len();
                let hash = {
                    let mut hasher = Sha1::new();
                    hasher.update(content_text.as_bytes());
                    format!("{:x}", hasher.finalize())
                };
                let _ur_transform_id: String = stmt
                    .query_row(
                        params![
                            tc.ur_id,
                            tc.uri,
                            // Since the transform is actually in json
                            "json",
                            hash,
                            content_text,
                            size as i64,
                            serde_json::to_string(&tc.elaboration)?,
                        ],
                        |row| row.get(0),
                    )
                    .with_context(|| format!("failed to insert transform for ur_id={}", tc.ur_id))?;

                // Log orchestration item for this transformation
                self.orchestrate_item(tc, &tx, &orchestration_session_id)
                    .with_context(|| "[orchestration]: failed to insert orchestration")?;
            }

            // Finish the orchestration session
            stmts.execute_orchestration_finish_sql(&tx, params![&orchestration_session_id])
                .with_context(|| "[transform]: finishing orchestration session")?;
        }

        if self.reduce_data_duplication() {
            self.null_ur_content(&tx)
                .with_context(|| "[transform] Failed to deduplicate data")?;
        }

        tx.commit()
            .with_context(|| "[transfrom resources] Failed to commit the transaction")?;

        if self.reduce_data_duplication() {
            dbc.conn
                .execute("VACUUM;", [])
                .with_context(|| "[transfrom resources] Failed to VACUUM database")?;
        }

        Ok(())
    }
}

fn validate_json_text(s: &str) -> anyhow::Result<()> {
// serde_json::from_str returns an error with a useful message and byte offset.
match serde_json::from_str::<serde_json::Value>(s) {
    Ok(_) => Ok(()),
        Err(e) => {
            // give a helpful snippet in the error
            let len = s.len();
            let snippet = if len <= 1024 { s } else { &s[..1024] };
            Err(anyhow!(
                "JSON validation failed: {}. Snippet (first 1KB):\n{}",
                e,
                snippet
            ))
        }
    }
}
