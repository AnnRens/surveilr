use super::{TransformedContent, Transformer, UniformResourceTransformerElaboration};
use anyhow::Context;
use rusqlite::Transaction;
use std::{io::Write, path::Path};
use tempfile::NamedTempFile;
use sha1::{Sha1, Digest};

#[derive(Debug, Clone)]
pub struct CsvTransformer {
    /// The RSSD path.
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    /// Reduce the data duplication
    pub reduce_data_duplication: bool,
    /// Reset the transformations
    pub reset_transforms: bool,
    /// Optional tenant ID for the transformation
    pub tenant_id: Option<String>,
    /// Optional tenant name for the transformation
    pub tenant_name: Option<String>,
}

impl CsvTransformer {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
        tenant_id: Option<&str>,
        tenant_name: Option<&str>,
    ) -> Self {
        CsvTransformer {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
            tenant_id: tenant_id.map(|id| id.to_string()),
            tenant_name: tenant_name.map(|name| name.to_string()),
        }
    }

    fn get_file_name_without_extension(&self, path: &str) -> Option<String> {
        let path = Path::new(path);
        if let Some(stem) = path.file_stem() {
            if let Some(stem_str) = stem.to_str() {
                return Some(stem_str.to_string());
            }
        }
        None
    }
    
    // Check if a table exists in the database
    fn table_exists(&self, tx: &Transaction, table_name: &str) -> anyhow::Result<bool> {
        let query = "SELECT name FROM sqlite_master WHERE type='table' AND name=?";
        let mut stmt = tx.prepare(query)?;
        let exists = stmt.exists([table_name])?;
        Ok(exists)
    }

    // Generate SHA-1 hash of content for duplicate detection
    fn generate_content_hash(&self, content: &str) -> String {
        let mut hasher = Sha1::new();
        hasher.update(content.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    // Check if content has already been processed by comparing hashes
    fn content_already_processed(&self, tx: &Transaction, ur_id: &str, content_hash: &str) -> anyhow::Result<bool> {
        // Check if uniform_resource_transform_log table exists, create if not
        let create_log_table = r#"
            CREATE TABLE IF NOT EXISTS uniform_resource_transform_log (
                uniform_resource_id TEXT,
                table_name TEXT,
                content_hash TEXT,
                processed_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                tenant_id TEXT,
                tenant_name TEXT,
                PRIMARY KEY (uniform_resource_id, table_name, content_hash)
            )
        "#;
        
        tx.execute_batch(create_log_table)?;

        // Check if this content hash has been processed for this resource
        let query = "SELECT 1 FROM uniform_resource_transform_log WHERE uniform_resource_id = ? AND content_hash = ?";
        let mut stmt = tx.prepare(query)?;
        let exists = stmt.exists([ur_id, content_hash])?;
        Ok(exists)
    }

    // Log that content has been processed
    fn log_processed_content(&self, tx: &Transaction, ur_id: &str, table_name: &str, content_hash: &str) -> anyhow::Result<()> {
        let insert_log = "INSERT OR REPLACE INTO uniform_resource_transform_log 
                         (uniform_resource_id, table_name, content_hash, tenant_id, tenant_name) 
                         VALUES (?, ?, ?, ?, ?)";
        
        tx.execute(insert_log, [
            ur_id,
            table_name,
            content_hash,
            self.tenant_id.as_deref().unwrap_or(""),
            self.tenant_name.as_deref().unwrap_or(""),
        ])?;
        
        Ok(())
    }

    // Clear existing data for a table (used when reset_transforms is true)
    fn clear_table_data(&self, tx: &Transaction, table_name: &str, ur_id: &str) -> anyhow::Result<()> {
        // Remove existing data for this specific resource
        let delete_sql = format!("DELETE FROM '{}' WHERE uniform_resource_id = ?", table_name);
        tx.execute(&delete_sql, [ur_id])?;
        
        // Also remove from log
        let delete_log = "DELETE FROM uniform_resource_transform_log WHERE uniform_resource_id = ? AND table_name = ?";
        tx.execute(delete_log, [ur_id, table_name])?;
        
        Ok(())
    }
}

impl Transformer for CsvTransformer {
    fn nature(&self) -> &'static str {
        "csv"
    }

    fn reduce_data_duplication(&self) -> bool {
        self.reduce_data_duplication
    }

    fn reset_transforms(&self) -> bool {
        self.reset_transforms
    }

    fn db_path(&self) -> String {
        self.db_path.clone()
    }

    fn cli_command(&self) -> String {
        self.cmd.clone()
    }

    fn transform(&mut self, tx: &Transaction) -> anyhow::Result<Vec<super::TransformedContent>> {
        let resources = self.resources(tx)?;
        let mut transformed_contents = Vec::new();
        let mut processed_tables = std::collections::HashSet::new();

        for resource in resources {
            let name = match self.get_file_name_without_extension(&resource.uri) {
                Some(name) => name,
                None => format!("uniform_resource_{}", resource.ur_id),
            };

            let name = common::format::to_sql_friendly_identifier(&name);
            let name = format!("uniform_resource_{}", name);

            // Generate content hash for duplicate detection
            let content_hash = self.generate_content_hash(&resource.content);

            // Check if table exists (needed for various logic below)
            let table_exists = self.table_exists(tx, &name)?;

            // Check if we should skip processing due to duplicate content
            if self.reduce_data_duplication && !self.reset_transforms {
                if self.content_already_processed(tx, &resource.ur_id, &content_hash)? {
                    println!("Skipping {} - content unchanged", resource.uri);
                    continue;
                } else {
                    // Content has changed, so we need to clear existing data for this resource
                    // before inserting the updated content
                    if table_exists {
                        println!("Content changed for {} - replacing existing data", resource.uri);
                        self.clear_table_data(tx, &name, &resource.ur_id)?;
                    }
                }
            }

            let temp_file = NamedTempFile::new()?;
            let temp_file_path = temp_file.path().with_extension("csv");

            let mut file = temp_file.persist(&temp_file_path)?;
            file.write_all(resource.content.as_bytes())?;

            let sql = format!(
                "CREATE VIRTUAL TABLE ur_csv_temp_table USING csv(filename='{}', header=yes)",
                temp_file_path.to_str().unwrap()
            );

            tx.execute_batch(&sql).with_context(|| {
                format!(
                    "Failed to create virtual table for resource {}",
                    resource.ur_id
                )
            })?;
            
            if !table_exists || (self.reset_transforms && !processed_tables.contains(&name)) {
                // If table doesn't exist or we're resetting and haven't processed this table yet,
                // create a new table
                let permanent_table_sql = format!(
                    "DROP TABLE IF EXISTS '{}'; CREATE TABLE IF NOT EXISTS '{}' AS SELECT *, NULL as tenant_id, NULL as tenant_name, NULL as uniform_resource_id FROM ur_csv_temp_table WHERE 1=0", 
                    name,
                    name
                );
                
                tx.execute_batch(&permanent_table_sql).with_context(|| {
                    format!(
                        "Failed to create permanent table for resource {}",
                        resource.ur_id
                    )
                })?;
                
                processed_tables.insert(name.clone());
            } else if self.reset_transforms {
                // Clear existing data for this resource if resetting
                self.clear_table_data(tx, &name, &resource.ur_id)?;
            } else if self.reduce_data_duplication && table_exists {
                // If we reach here, it means content has changed and we already cleared the data above
                // No additional action needed, just proceed with insertion
            }

            // Insert data with tenant information and uniform_resource_id
            let insert_sql = match (&self.tenant_id, &self.tenant_name) {
                (Some(tenant_id), Some(tenant_name)) => format!(
                    "INSERT INTO '{}' SELECT *, '{}' as tenant_id, '{}' as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    name,
                    tenant_id,
                    tenant_name,
                    resource.ur_id
                ),
                (Some(tenant_id), None) => format!(
                    "INSERT INTO '{}' SELECT *, '{}' as tenant_id, NULL as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    name,
                    tenant_id,
                    resource.ur_id
                ),
                (None, Some(tenant_name)) => format!(
                    "INSERT INTO '{}' SELECT *, NULL as tenant_id, '{}' as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    name,
                    tenant_name,
                    resource.ur_id
                ),
                (None, None) => format!(
                    "INSERT INTO '{}' SELECT *, NULL as tenant_id, NULL as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    name,
                    resource.ur_id
                ),
            };
            
            tx.execute_batch(&insert_sql).with_context(|| {
                format!(
                    "Failed to copy data to permanent table for resource {}",
                    resource.ur_id
                )
            })?;

            // Log that this content has been processed
            self.log_processed_content(tx, &resource.ur_id, &name, &content_hash)?;

            let elaboration = UniformResourceTransformerElaboration {
                uniform_resource_id: resource.ur_id.clone(),
                new_table: Some(name.clone()),
                from_nature: String::from("csv"),
                to_nature: String::from("table"),
                cmd: self.cli_command().to_string(),
            };
            
            transformed_contents.push(TransformedContent {
                ur_id: resource.ur_id.clone(),
                uri: resource.uri,
                content: vec![],
                elaboration,
            });

            tx.execute_batch("DROP TABLE ur_csv_temp_table")
                .with_context(|| {
                    format!(
                        "Failed to delete temp table for resource {}",
                        resource.ur_id
                    )
                })?;
        }

        Ok(transformed_contents)
    }
}