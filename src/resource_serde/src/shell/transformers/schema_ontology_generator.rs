use super::{ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration};
use crate::persist::{DbConn, upserted_device};
use anyhow::Context;
use rusqlite::Transaction;
use sha1::{Digest, Sha1};
use common::DEVICE;

#[derive(Debug, Clone)]
pub struct SchemaOntologyGenerator {
    /// The RSSD path
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    /// Include system tables (sqlite_*)
    pub include_system_tables: bool,
    /// Specific tables to generate ontology for (None = all tables)
    pub specific_tables: Option<Vec<String>>,
    /// Reduce data duplication
    pub reduce_data_duplication: bool,
    /// Reset transforms
    pub reset_transforms: bool,
}

impl SchemaOntologyGenerator {
    pub fn new(
        db_path: &str,
        cmd: &str,
        include_system_tables: bool,
        specific_tables: Option<Vec<String>>,
        reduce_data_duplication: bool,
        reset_transforms: bool,
    ) -> Self {
        SchemaOntologyGenerator {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            include_system_tables,
            specific_tables,
            reduce_data_duplication,
            reset_transforms,
        }
    }

    fn generate_owl_from_schema(&self, tx: &Transaction) -> anyhow::Result<String> {
        let mut owl = String::new();

        // OWL Header
        owl.push_str(r#"<?xml version="1.0"?>
<rdf:RDF xmlns="http://surveilr.com/ontology#"
         xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"
         xmlns:rdfs="http://www.w3.org/2000/01/rdf-schema#"
         xmlns:owl="http://www.w3.org/2002/07/owl#"
         xmlns:xsd="http://www.w3.org/2001/XMLSchema#">

    <owl:Ontology rdf:about="http://surveilr.com/ontology">
        <rdfs:label>Auto-generated Database Schema Ontology</rdfs:label>
        <rdfs:comment>Ontology automatically generated from RSSD database schema</rdfs:comment>
    </owl:Ontology>

"#);

        // Get all tables/views
        let tables = self.get_tables(tx)?;

        // Generate owl:Class for each table/view
        for (table_name, table_type) in &tables {
            let escaped_table = escape_xml(table_name);
            owl.push_str(&format!(
                "    <!-- Class: {} -->\n    <owl:Class rdf:about=\"#{}\">\n        <rdfs:label>{}</rdfs:label>\n        <rdfs:comment>Database {}: {}</rdfs:comment>\n    </owl:Class>\n\n",
                escaped_table, escaped_table, escaped_table, table_type, escaped_table
            ));
        }

        // Generate properties for columns
        for (table_name, _) in &tables {
            let columns = self.get_columns(tx, table_name)?;
            for column in columns {
                owl.push_str(&self.generate_datatype_property(&column, table_name));
            }
        }

        // Generate object properties from foreign keys
        for (table_name, _) in &tables {
            let foreign_keys = self.get_foreign_keys(tx, table_name)?;
            for fk in foreign_keys {
                owl.push_str(&self.generate_object_property(&fk, table_name));
            }
        }

        owl.push_str("</rdf:RDF>\n");
        Ok(owl)
    }

    fn get_tables(&self, tx: &Transaction) -> anyhow::Result<Vec<(String, String)>> {
        let mut query = String::from(
            "SELECT name, type FROM sqlite_master WHERE (type='table' OR type='view')"
        );

        if !self.include_system_tables {
            query.push_str(" AND name NOT LIKE 'sqlite_%'");
        }

        if let Some(ref tables) = self.specific_tables {
            let table_list = tables
                .iter()
                .map(|t| format!("'{}'", t))
                .collect::<Vec<_>>()
                .join(",");
            query.push_str(&format!(" AND name IN ({})", table_list));
        }

        query.push_str(" ORDER BY name");

        let mut stmt = tx.prepare(&query)?;
        let tables = stmt
            .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(tables)
    }

    fn get_columns(&self, tx: &Transaction, table_name: &str) -> anyhow::Result<Vec<ColumnInfo>> {
        let mut stmt = tx.prepare(&format!("PRAGMA table_info({})", table_name))?;
        let columns = stmt
            .query_map([], |row| {
                Ok(ColumnInfo {
                    name: row.get(1)?,
                    data_type: row.get(2)?,
                    not_null: row.get::<_, i32>(3)? == 1,
                    pk: row.get::<_, i32>(5)? == 1,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(columns)
    }

    fn get_foreign_keys(&self, tx: &Transaction, table_name: &str) -> anyhow::Result<Vec<ForeignKeyInfo>> {
        let mut stmt = tx.prepare(&format!("PRAGMA foreign_key_list({})", table_name))?;
        let fks = stmt
            .query_map([], |row| {
                Ok(ForeignKeyInfo {
                    from_column: row.get(3)?,
                    to_table: row.get(2)?,
                    to_column: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(fks)
    }

    fn generate_datatype_property(&self, column: &ColumnInfo, table_name: &str) -> String {
        let property_name = format!("{}_{}", table_name, column.name);
        let xsd_type = map_sql_type_to_xsd(&column.data_type);
        let escaped_prop = escape_xml(&property_name);
        let escaped_col = escape_xml(&column.name);
        let escaped_table = escape_xml(table_name);

        // Build constraint annotations
        let mut constraints = Vec::new();
        if column.pk {
            constraints.push("PRIMARY KEY");
        }
        if column.not_null {
            constraints.push("NOT NULL");
        }
        let constraint_str = if constraints.is_empty() {
            String::new()
        } else {
            format!(" [{}]", constraints.join(", "))
        };

        format!(
            "    <!-- Datatype Property: {} -->\n    <owl:DatatypeProperty rdf:about=\"#{}\">\n        <rdfs:label>{}</rdfs:label>\n        <rdfs:domain rdf:resource=\"#{}\"/>\n        <rdfs:range rdf:resource=\"{}\"/>\n        <rdfs:comment>Column: {}.{}{}</rdfs:comment>\n    </owl:DatatypeProperty>\n\n",
            escaped_prop,
            escaped_prop,
            escaped_col,
            escaped_table,
            xsd_type,
            escaped_table,
            escaped_col,
            constraint_str
        )
    }

    fn generate_object_property(&self, fk: &ForeignKeyInfo, from_table: &str) -> String {
        let property_name = format!("{}_references_{}", from_table, fk.to_table);
        let escaped_prop = escape_xml(&property_name);
        let escaped_from_table = escape_xml(from_table);
        let escaped_to_table = escape_xml(&fk.to_table);
        let escaped_from_col = escape_xml(&fk.from_column);
        let escaped_to_col = escape_xml(&fk.to_column);

        format!(
            "    <!-- Object Property: {} -->\n    <owl:ObjectProperty rdf:about=\"#{}\">\n        <rdfs:label>{} references {}</rdfs:label>\n        <rdfs:domain rdf:resource=\"#{}\"/>\n        <rdfs:range rdf:resource=\"#{}\"/>\n        <rdfs:comment>Foreign key: {}.{} -> {}.{}</rdfs:comment>\n    </owl:ObjectProperty>\n\n",
            escaped_prop,
            escaped_prop,
            escaped_from_table,
            escaped_to_table,
            escaped_from_table,
            escaped_to_table,
            escaped_from_table,
            escaped_from_col,
            escaped_to_table,
            escaped_to_col
        )
    }
}

impl Transformer for SchemaOntologyGenerator {
    fn nature(&self) -> &'static str {
        "schema-ontology"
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

    /// For schema-ontology, resources() doesn't query uniform_resource
    /// Instead, it returns a synthetic resource representing the schema
    fn resources(&self, _tx: &Transaction) -> anyhow::Result<Vec<ResourceContent>> {
        // Return a synthetic resource representing the schema
        // The actual schema reading happens in transform()
        Ok(vec![ResourceContent {
            ur_id: "schema-generated".to_string(),
            uri: "schema://auto-generated-ontology.owl".to_string(),
            content: String::new(), // Content will be generated in transform()
            file_path_abs: None,
        }])
    }

    fn transform(&mut self, tx: &Transaction) -> anyhow::Result<Vec<TransformedContent>> {
        // Generate OWL from schema
        let owl_content = self.generate_owl_from_schema(tx)?;

        // Return as transformed content
        Ok(vec![TransformedContent {
            ur_id: "schema-generated".to_string(),
            uri: "schema://auto-generated-ontology.owl".to_string(),
            content: vec![serde_json::json!({
                "owl_content": owl_content.clone(),
                "generated_from": "database_schema",
                "tables_count": self.get_tables(tx)?.len()
            })],
            elaboration: UniformResourceTransformerElaboration {
                uniform_resource_id: "schema-generated".to_string(),
                new_table: None,
                from_nature: "schema".to_string(),
                to_nature: "owl".to_string(),
                cmd: self.cmd.clone(),
            },
        }])
    }

    /// Override insert() to save generated OWL as uniform_resource and run XML transform
    fn insert(&mut self) -> anyhow::Result<()> {
        let db_path = self.db_path();
        let mut dbc = DbConn::new(&db_path, 0, None)
            .with_context(|| format!("[schema-ontology-generator] SQLite transaction in {db_path}"))?;

        let tx = dbc
            .init(None, None)
            .with_context(|| "[schema-ontology-generator] Failed to start a database transaction")?;

        // Get device_id
        let (device_id, _) = upserted_device(&tx, &DEVICE)
            .with_context(|| "[schema-ontology-generator] Failed to upsert device")?;

        // Create session_agent JSON
        let session_agent = serde_json::json!({
            "agent": "surveilr-schema-ontology-generator",
            "version": env!("CARGO_PKG_VERSION")
        });

        // Create ingest session for schema ontology generation
        let session_id: String = tx.query_row(
            "INSERT INTO ur_ingest_session (ur_ingest_session_id, device_id, behavior_id, session_agent, ingest_started_at)
             VALUES (ulid(), ?, NULL, ?, CURRENT_TIMESTAMP)
             RETURNING ur_ingest_session_id",
            (&device_id, session_agent.to_string()),
            |row| row.get(0),
        )?;

        // Generate the OWL
        let transformed = self.transform(&tx)
            .with_context(|| "[schema-ontology-generator] Failed to generate ontology")?;

        if let Some(tc) = transformed.first() {
            if let Some(owl_json) = tc.content.first() {
                if let Some(owl_content) = owl_json.get("owl_content").and_then(|v| v.as_str()) {
                    // Insert the generated OWL as a uniform_resource entry
                    let uri = &tc.uri;
                    let size = owl_content.len() as i64;
                    let mut hasher = Sha1::new();
                    hasher.update(owl_content.as_bytes());
                    let digest = format!("{:x}", hasher.finalize());

                    tx.execute(
                        "INSERT INTO uniform_resource (uniform_resource_id, device_id, ingest_session_id, uri, content, nature, size_bytes, content_digest)
                         VALUES (ulid(), ?1, ?2, ?3, ?4, 'owl', ?5, ?6)
                         ON CONFLICT(device_id, content_digest, uri, size_bytes) DO UPDATE SET
                            content = excluded.content,
                            last_modified_at = CURRENT_TIMESTAMP",
                        (&device_id, &session_id, uri, owl_content, size, &digest),
                    )?;

                    eprintln!("✓ Generated ontology saved to uniform_resource: {}", uri);
                    eprintln!("  Tables analyzed: {}", owl_json.get("tables_count").and_then(|v| v.as_i64()).unwrap_or(0));
                    eprintln!("  Next steps:");
                    eprintln!("    1. Run 'surveilr orchestrate transform-xml' to convert OWL to JSON");
                    eprintln!("    2. Run 'surveilr orchestrate adapt-owl' to create ontology views");
                }
            }
        }

        tx.commit()
            .with_context(|| "[schema-ontology-generator] Failed to commit the transaction")?;

        Ok(())
    }
}

#[derive(Debug)]
struct ColumnInfo {
    name: String,
    data_type: String,
    not_null: bool,
    pk: bool,
}

#[derive(Debug)]
struct ForeignKeyInfo {
    from_column: String,
    to_table: String,
    to_column: String,
}

fn map_sql_type_to_xsd(sql_type: &str) -> &str {
    let sql_type_upper = sql_type.to_uppercase();
    match sql_type_upper.as_str() {
        t if t.contains("INT") => "http://www.w3.org/2001/XMLSchema#integer",
        t if t.contains("REAL") || t.contains("FLOAT") || t.contains("DOUBLE") => {
            "http://www.w3.org/2001/XMLSchema#double"
        }
        t if t.contains("NUMERIC") || t.contains("DECIMAL") => {
            "http://www.w3.org/2001/XMLSchema#decimal"
        }
        t if t.contains("BOOL") => "http://www.w3.org/2001/XMLSchema#boolean",
        t if t.contains("DATE") => "http://www.w3.org/2001/XMLSchema#date",
        t if t.contains("TIME") => "http://www.w3.org/2001/XMLSchema#dateTime",
        t if t.contains("BLOB") => "http://www.w3.org/2001/XMLSchema#hexBinary",
        _ => "http://www.w3.org/2001/XMLSchema#string",
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
