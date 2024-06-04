use super::Transformer;
use anyhow::Context;
use rusqlite::Transaction;
use std::{io::Write, path::Path};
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

    fn get_file_name_without_extension(&self, path: &str) -> Option<String> {
        let path = Path::new(path);
        if let Some(stem) = path.file_stem() {
            if let Some(stem_str) = stem.to_str() {
                return Some(stem_str.to_string());
            }
        }
        None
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
        let resources = self.resources(tx)?;

        for resource in resources {
            let name = match self.get_file_name_without_extension(&resource.uri) {
                Some(name) => name,
                None => format!("uniform_resource_{}", resource.ur_id),
            };

            let temp_file = NamedTempFile::new()?;
            let temp_file_path = temp_file.path().with_extension("csv");

            let mut file = temp_file.persist(&temp_file_path)?;
            file.write_all(resource.content.as_bytes())?;

            // Step 3: Create a virtual table using the CSV extension for each temporary file
            let sql = format!(
                "CREATE VIRTUAL TABLE 'uniform_resource_{}' USING csv(filename='{}', header=yes)",
                name,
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
