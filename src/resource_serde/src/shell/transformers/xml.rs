use super::{ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration};
use rusqlite::Transaction;

#[derive(Debug, Clone)]
pub struct XmlTransformer {
    /// The RSSD path
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    /// Reduce data duplication
    pub reduce_data_duplication: bool,
    /// Reset transforms
    pub reset_transforms: bool,
}

impl XmlTransformer {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
    ) -> Self {
        XmlTransformer {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
        }
    }

    fn transform_xml_to_json(&self, xml_content: &str) -> anyhow::Result<String> {
        // Use xml2json-rs with explicit_array to handle duplicate elements
        let json_builder = xml2json_rs::JsonConfig::new()
            .explicit_array(true) // Always create arrays for duplicate elements
            .finalize();

        json_builder
            .build_string_from_xml(xml_content)
            .map_err(|e| anyhow::anyhow!("Failed to convert XML to JSON: {}", e))
    }
}

impl Transformer for XmlTransformer {
    fn nature(&self) -> &'static str {
        "xml"
    }

    fn db_path(&self) -> String {
        self.db_path.clone()
    }

    fn cli_command(&self) -> String {
        self.cmd.clone()
    }

    fn reduce_data_duplication(&self) -> bool {
        self.reduce_data_duplication
    }

    fn reset_transforms(&self) -> bool {
        self.reset_transforms
    }

    /// Query uniform_resource for XML/OWL files that need transformation
    fn resources(&self, tx: &Transaction) -> anyhow::Result<Vec<ResourceContent>> {
        let query = r#"
            SELECT
                ur.content,
                ur.uniform_resource_id,
                ur.uri,
                NULL as file_path_abs
            FROM uniform_resource ur
            WHERE (ur.nature = 'xml' OR ur.nature = 'owl')
              AND ur.content IS NOT NULL
              AND NOT EXISTS (
                  SELECT 1
                  FROM uniform_resource_transform urt
                  WHERE urt.uniform_resource_id = ur.uniform_resource_id
                    AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
                    AND json_extract(urt.elaboration, '$.to_nature') = 'json'
              )
        "#;

        let mut stmt = tx.prepare(query)?;
        let mut rows = stmt.query([])?;
        let mut results = Vec::new();

        while let Some(row) = rows.next()? {
            let content: Option<String> = row.get(0)?;
            let file_path_abs: Option<String> = row.get(3)?;

            results.push(ResourceContent {
                ur_id: row.get(1)?,
                uri: row.get(2)?,
                content: content.unwrap_or_default(),
                file_path_abs,
            });
        }

        Ok(results)
    }

    fn transform(&mut self, tx: &Transaction) -> anyhow::Result<Vec<TransformedContent>> {
        let resources = self.resources(tx)?;
        let mut transformed = Vec::new();

        for resource in resources {
            match self.transform_xml_to_json(&resource.content) {
                Ok(json) => {
                    transformed.push(TransformedContent {
                        ur_id: resource.ur_id.clone(),
                        uri: resource.uri.clone(),
                        content: vec![serde_json::from_str(&json).unwrap_or_else(|_| {
                            serde_json::json!({ "raw_json": json })
                        })],
                        elaboration: UniformResourceTransformerElaboration {
                            uniform_resource_id: resource.ur_id,
                            new_table: None,
                            from_nature: "xml".to_string(),
                            to_nature: "json".to_string(),
                            cmd: self.cmd.clone(),
                        },
                    });
                }
                Err(e) => {
                    eprintln!("⚠ Failed to transform {}: {}", resource.uri, e);
                }
            }
        }

        Ok(transformed)
    }
}
