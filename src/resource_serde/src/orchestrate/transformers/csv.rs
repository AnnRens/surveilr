use super::{Transformer, UniformResourceTransformerElaboration};
use anyhow::Context;
use rusqlite::Transaction;
use std::{io::Write, path::Path};
use tempfile::NamedTempFile;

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
    elaboration: Option<UniformResourceTransformerElaboration>
}

impl CsvTransformer {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
    ) -> Self {
        CsvTransformer {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
            elaboration: None,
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

        for resource in resources {
            let name = match self.get_file_name_without_extension(&resource.uri) {
                Some(name) => name,
                None => format!("uniform_resource_{}", resource.ur_id),
            };

            let name = common::format::to_sql_friendly_identifier(&name);
            let name = format!("uniform_resource_{}", name);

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

            let permanent_table_sql = format!(
                "CREATE TABLE IF NOT EXISTS '{}' AS SELECT * FROM ur_csv_temp_table WHERE 1=0",
                name
            );
            tx.execute_batch(&permanent_table_sql).with_context(|| {
                format!(
                    "Failed to create permanent table for resource {}",
                    resource.ur_id
                )
            })?;

            let insert_sql = format!(
                "INSERT INTO '{}' SELECT * FROM ur_csv_temp_table",
                name
            );
            tx.execute_batch(&insert_sql).with_context(|| {
                format!(
                    "Failed to copy data to permanent table for resource {}",
                    resource.ur_id
                )
            })?;

            let elaboration = UniformResourceTransformerElaboration {
                uniform_resource_id: resource.ur_id.clone(),
                new_table: Some(name.clone()),
                from_nature: String::from("csv"),
                to_nature: String::from("table"),
                cmd: self.cli_command().to_string(),
            };
            self.elaboration = Some(elaboration);
            // let elaboration = serde_json::to_string_pretty(&elaboration)?;

            // let add_elaboration_sql = format!(
            //     "
            //     UPDATE {}
            //     SET elaboration = '{}'
            //     WHERE rowid = (SELECT rowid FROM {} LIMIT 1);
            //     ",
            //     name, elaboration, name
            // );
            // tx.execute_batch(&add_elaboration_sql).with_context(|| {
            //     format!(
            //         "Failed to update elaboration data to permanent table for resource {}",
            //         resource.ur_id
            //     )
            // })?;

            tx.execute_batch("DROP TABLE ur_csv_temp_table")
                .with_context(|| {
                    format!(
                        "Failed to delete temp table for resource {}",
                        resource.ur_id
                    )
                })?;
        }

        Ok(vec![])
    }
}
