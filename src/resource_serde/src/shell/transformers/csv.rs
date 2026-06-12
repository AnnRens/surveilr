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
    fn content_already_processed(&self, tx: &Transaction, ur_id: &str, table_name: &str, content_hash: &str) -> anyhow::Result<bool> {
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

        // Check if this content hash has been processed for this specific resource and table
        let query = "SELECT 1 FROM uniform_resource_transform_log WHERE uniform_resource_id = ? AND table_name = ? AND content_hash = ?";
        let mut stmt = tx.prepare(query)?;
        let exists = stmt.exists([ur_id, table_name, content_hash])?;
        Ok(exists)
    }

    // Retrieve tenant information from the party table via device relationship
    fn get_tenant_info_from_db(&self, tx: &Transaction) -> anyhow::Result<(Option<String>, Option<String>)> {
        // First try to get tenant info from CLI args (for backward compatibility)
        if let (Some(tenant_id), Some(tenant_name)) = (&self.tenant_id, &self.tenant_name) {
            return Ok((Some(tenant_id.clone()), Some(tenant_name.clone())));
        }

        // Query to get tenant information from party table via device relationship
        let query = r#"
            SELECT p.party_id, p.party_name 
            FROM party p
            JOIN device_party_relationship dpr ON p.party_id = dpr.party_id
            JOIN device d ON dpr.device_id = d.device_id
            WHERE p.party_type_id = (SELECT party_type_id FROM party_type WHERE value = 'Organization')
            LIMIT 1
        "#;
        
        let mut stmt = tx.prepare(query)?;
        let result = stmt.query_row([], |row| {
            let party_id: String = row.get(0)?;
            let party_name: String = row.get(1)?;
            Ok((Some(party_id), Some(party_name)))
        });
        
        match result {
            Ok(tenant_info) => Ok(tenant_info),
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                // No tenant information found, return None values
                Ok((None, None))
            }
            Err(e) => Err(anyhow::anyhow!("Failed to query tenant information: {}", e)),
        }
    }

    // Log that content has been processed
    fn log_processed_content(&self, tx: &Transaction, ur_id: &str, table_name: &str, content_hash: &str) -> anyhow::Result<()> {
        let (tenant_id, tenant_name) = self.get_tenant_info_from_db(tx)?;
        
        let insert_log = "INSERT OR REPLACE INTO uniform_resource_transform_log 
                         (uniform_resource_id, table_name, content_hash, tenant_id, tenant_name) 
                         VALUES (?, ?, ?, ?, ?)";
        
        tx.execute(insert_log, [
            ur_id,
            table_name,
            content_hash,
            tenant_id.as_deref().unwrap_or(""),
            tenant_name.as_deref().unwrap_or(""),
        ])?;
        
        Ok(())
    }

    // Clear existing data for a table (used when reset_transforms is true or content changes)
    fn clear_table_data(&self, tx: &Transaction, table_name: &str, _ur_id: &str) -> anyhow::Result<()> {
        // Simply delete all data from the table, don't drop the table structure
        // This preserves the table schema while removing all data
        let delete_sql = format!("DELETE FROM '{table_name}'");
        tx.execute(&delete_sql, [])?;
        
        // Also remove from log for this table completely  
        let delete_log = "DELETE FROM uniform_resource_transform_log WHERE table_name = ?";
        tx.execute(delete_log, [table_name])?;
        
        Ok(())
    }

    // NEW: Separate method to handle different files with same name
    // This method determines if we need to use ur_id suffix for table naming
    fn should_use_unique_table_name(&self, tx: &Transaction, current_uri: &str, current_ur_id: &str) -> anyhow::Result<bool> {
        let current_base_name = match self.get_file_name_without_extension(current_uri) {
            Some(name) => name,
            None => return Ok(false),
        };
        
        let resources = self.resources(tx)?;
        
        // Check if there are other resources with the same filename but different URI path
        // (not just different ur_id, but actually different file paths)
        for resource in resources {
            if resource.ur_id != current_ur_id && resource.uri != current_uri {
                if let Some(base_name) = self.get_file_name_without_extension(&resource.uri) {
                    if base_name == current_base_name {
                        return Ok(true);
                    }
                }
            }
        }
        
        Ok(false)
    }

    // NEW: Separate method to determine the correct table name
    fn determine_table_name(&self, tx: &Transaction, uri: &str, ur_id: &str) -> anyhow::Result<String> {
        let base_name = match self.get_file_name_without_extension(uri) {
            Some(name) => name,
            None => format!("uniform_resource_{ur_id}"),
        };

        let base_name = common::format::to_sql_friendly_identifier(&base_name);

        // Use unique table name only if there are truly different files with same filename
        if self.should_use_unique_table_name(tx, uri, ur_id)? {
            Ok(format!("uniform_resource_{base_name}_{ur_id}"))
        } else {
            Ok(format!("uniform_resource_{base_name}"))
        }
    }

    // NEW: Separate method to handle content change detection and table clearing
    fn handle_content_update(&self, tx: &Transaction, ur_id: &str, table_name: &str, content_hash: &str) -> anyhow::Result<bool> {
        // If we're not reducing data duplication or we're resetting, always process
        if !self.reduce_data_duplication || self.reset_transforms {
            return Ok(true);
        }

        // Check if content has already been processed
        if self.content_already_processed(tx, ur_id, table_name, content_hash)? {
            return Ok(false); // Skip processing
        }

        // Content has changed - clear existing data and process
        if self.table_exists(tx, table_name)? {
            self.clear_table_data(tx, table_name, ur_id)?;
        }

        Ok(true)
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
            // Determine the appropriate table name
            let table_name = self.determine_table_name(tx, &resource.uri, &resource.ur_id)?;

            // Determine content source: database BLOB vs file system (streaming mode)
            let (csv_file_path, is_streaming) = if resource.content.is_empty() && resource.file_path_abs.is_some() {
                // Streaming mode: content is NULL, read from file_path_abs
                let file_path = resource.file_path_abs.as_ref().unwrap();

                // Validate file exists
                if !std::path::Path::new(file_path).exists() {
                    eprintln!(
                        "Warning: Skipping CSV transformation for resource {}.\n\
                         File not found at path: '{}'\n\
                         The file may have been moved or deleted since ingestion.\n\
                         Remediation: Re-ingest the file or restore it to the original path.",
                        resource.ur_id, file_path
                    );
                    continue; // Skip this resource and continue with the next one
                }

                (file_path.clone(), true) // Use file directly, no cleanup needed
            } else {
                // Non-streaming mode: content in database BLOB
                let content_hash = self.generate_content_hash(&resource.content);

                // Handle content update logic - skip if already processed
                if !self.handle_content_update(tx, &resource.ur_id, &table_name, &content_hash)? {
                    continue;
                }

                // Create temporary CSV file from database content
                let temp_file = NamedTempFile::new()?;
                let temp_file_path = temp_file.path().with_extension("csv");

                let mut file = temp_file.persist(&temp_file_path)?;
                file.write_all(resource.content.as_bytes())?;

                (temp_file_path.to_str().unwrap().to_string(), false)
            };

            // Check if table exists (needed for table creation logic)
            let table_exists = self.table_exists(tx, &table_name)?;

            // Create virtual table from file (works for both streaming and non-streaming modes)
            let sql = format!(
                "CREATE VIRTUAL TABLE ur_csv_temp_table USING csv(filename='{}', header=yes)",
                csv_file_path
            );

            tx.execute_batch(&sql).with_context(|| {
                format!(
                    "Failed to create virtual table for resource {}",
                    resource.ur_id
                )
            })?;
            
            // Create table if it doesn't exist or if we're resetting and haven't processed this table yet
            if !table_exists || (self.reset_transforms && !processed_tables.contains(&table_name)) {
                let permanent_table_sql = format!(
                    "DROP TABLE IF EXISTS '{table_name}'; CREATE TABLE IF NOT EXISTS '{table_name}' AS SELECT *, NULL as tenant_id, NULL as tenant_name, NULL as uniform_resource_id FROM ur_csv_temp_table WHERE 1=0"
                );
                
                tx.execute_batch(&permanent_table_sql).with_context(|| {
                    format!(
                        "Failed to create permanent table for resource {}",
                        resource.ur_id
                    )
                })?;
                
                processed_tables.insert(table_name.clone());
            } else if self.reset_transforms {
                // Clear existing data for this resource if resetting
                self.clear_table_data(tx, &table_name, &resource.ur_id)?;
            }

            // Get tenant information from database
            let (tenant_id, tenant_name) = self.get_tenant_info_from_db(tx)?;
            
            // Insert data with tenant information and uniform_resource_id
            let insert_sql = match (&tenant_id, &tenant_name) {
                (Some(tenant_id), Some(tenant_name)) => format!(
                    "INSERT INTO '{}' SELECT *, '{}' as tenant_id, '{}' as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    table_name,
                    tenant_id,
                    tenant_name,
                    resource.ur_id
                ),
                (Some(tenant_id), None) => format!(
                    "INSERT INTO '{}' SELECT *, '{}' as tenant_id, NULL as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    table_name,
                    tenant_id,
                    resource.ur_id
                ),
                (None, Some(tenant_name)) => format!(
                    "INSERT INTO '{}' SELECT *, NULL as tenant_id, '{}' as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    table_name,
                    tenant_name,
                    resource.ur_id
                ),
                (None, None) => format!(
                    "INSERT INTO '{}' SELECT *, NULL as tenant_id, NULL as tenant_name, '{}' as uniform_resource_id FROM ur_csv_temp_table", 
                    table_name,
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
            if is_streaming {
                // Streaming mode: use file modification time as pseudo-hash
                if let Ok(metadata) = std::fs::metadata(&csv_file_path) {
                    if let Ok(modified) = metadata.modified() {
                        let content_hash = format!("{:?}", modified);
                        let _ = self.log_processed_content(tx, &resource.ur_id, &table_name, &content_hash);
                    }
                }
            } else {
                // Non-streaming: use actual content hash
                let content_hash = self.generate_content_hash(&resource.content);
                self.log_processed_content(tx, &resource.ur_id, &table_name, &content_hash)?;
            }

            let elaboration = UniformResourceTransformerElaboration {
                uniform_resource_id: resource.ur_id.clone(),
                new_table: Some(table_name.clone()),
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