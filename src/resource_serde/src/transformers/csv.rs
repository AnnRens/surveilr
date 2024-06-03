use super::Transformer;
use anyhow::Context;
use rusqlite::Transaction;
use std::{fs::File, io::Write};
use tempfile::NamedTempFile;

#[derive(Debug, Clone)]
pub struct CsvTransformer {
    /// The RSSD path.
    pub db_path: String,
}

impl CsvTransformer {
    pub fn new(db_path: &str) -> Self {
        CsvTransformer {
            db_path: db_path.to_string(),
        }
    }
}

impl Transformer for CsvTransformer {
    fn nature(&self) -> &'static str {
        "csv"
    }

    fn db_path(&self) -> String {
        self.db_path.clone()
    }

    fn transform(&self, tx: &Transaction) -> anyhow::Result<Vec<super::TransformedContent>> {
        let resources = self.resources()?;

        for resource in resources {
            let mut temp_file = NamedTempFile::new()?;
            let temp_file_path = temp_file.path().with_extension("csv");
            temp_file.write_all(resource.content.as_bytes())?;

            let _path = temp_file.persist(&temp_file_path)?;

            // Step 3: Create a virtual table using the CSV extension for each temporary file
            let sql = format!(
                "CREATE VIRTUAL TABLE uniform_resource_{} USING csv(filename='{}', header=yes)",
                resource.ur_id,
                temp_file_path.to_str().unwrap()
            );
            tx.execute_batch(&sql).with_context(|| {
                format!(
                    "Failed to create virtual table for resource {}",
                    resource.ur_id
                )
            })?;
        }

        Ok(vec![])
    }
}
