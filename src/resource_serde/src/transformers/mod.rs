use std::collections::HashSet;

use anyhow::Context;
use common::query_sql_rows;
use rusqlite::{params, Connection, Result as RusqliteResult, ToSql, Transaction};
use sha1::{Digest, Sha1};

mod csv;
mod html;

use crate::{ingest::INS_UR_TRANSFORM_SQL, persist::DbConn};
pub use csv::CsvTransformer;
pub use html::HtmlTransformer;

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
}

#[derive(Debug)]
/// A transformed content
pub struct ResourceContent {
    /// Uniform Resource ID
    pub ur_id: String,
    pub uri: String,
    pub content: String,
}

#[derive(Debug)]
/// The extension to convert the transformed content to
pub enum TransformExt {
    Json,
}

/// A transformer trait that should be implemented by all transformers
pub trait Transformer {
    /// The file extension for the group of resources to be transformed
    fn nature(&self) -> &'static str;
    /// Returns a handle to the underlying DbConn
    fn db_path(&self) -> String;
    /// Fetches all the resources matching the specified extension from the RSSD.
    /// Returns the `uniform_resource_id`, content and uri.
    fn resources(&self, tx: &Transaction) -> anyhow::Result<Vec<ResourceContent>> {
        let mut results = Vec::new();

        let sql = "SELECT content, uniform_resource_id, uri FROM uniform_resource WHERE nature = ?";
        let mut stmt = tx.prepare_cached(sql)?;
        let mut rows = stmt.query(params![self.nature()])?;
        while let Some(row) = rows.next()? {
            results.push(ResourceContent {
                ur_id: row.get(1)?,
                uri: row.get(2)?,
                content: row.get(0)?,
            })
        }

        Ok(results)
    }
    /// Implement specific resource transformation
    fn transform(&self, tx: &Transaction) -> anyhow::Result<Vec<TransformedContent>>;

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
    /// Inserts the transformed resource into `uniform_resource_transform`
    fn insert(&self, reset: bool, reduce_data_suplication: bool) -> anyhow::Result<()> {
        let db_path = self.db_path();
        let mut dbc = DbConn::new(&db_path, 0)
            .with_context(|| format!("[ingest_imap] SQLite transaction in {}", db_path))?;

        if self.nature() == "csv" {
            dbc.initialize_csv_extension()?;
        }

        let tx = dbc
            .init(None)
            .with_context(|| "[ingest_imap] Failed to start a database transaction")?;
        {
            let mut stmt = tx.prepare(INS_UR_TRANSFORM_SQL)?;

            let transformed_resources = &self.transform(&tx)?;

            if reset {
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
                let content = serde_json::to_string_pretty(&tc.content)?;
                let size = content.as_bytes().len();
                let hash = {
                    let mut hasher = Sha1::new();
                    hasher.update(content.as_bytes());
                    format!("{:x}", hasher.finalize())
                };
                let _ur_transform_id: String = stmt.query_row(
                    params![
                        tc.ur_id,
                        tc.uri,
                        // Since the transform is actually in json
                        "json",
                        hash,
                        content,
                        size,
                        None::<&String>,
                    ],
                    |row| row.get(0),
                )?;
            }
        }

        if reduce_data_suplication {
            self.null_ur_content(&tx)
                .with_context(|| "[transform] Failed deduplicate data")?;
        }

        tx.commit()
            .with_context(|| "[transfrom resources] Failed to commit the transaction")?;

        if reduce_data_suplication {
            dbc.conn
                .execute("VACUUM;", [])
                .with_context(|| "[transfrom resources] Failed to VACUUM database")?;
        }

        Ok(())
    }
}
