use super::{ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration};
use crate::persist::DbConn;
use anyhow::Context;
use rusqlite::Transaction;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct OwlAdapter {
    /// The RSSD path
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    /// Reduce data duplication
    pub reduce_data_duplication: bool,
    /// Reset transforms
    pub reset_transforms: bool,
}

impl OwlAdapter {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
    ) -> Self {
        OwlAdapter {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
        }
    }
}

impl Transformer for OwlAdapter {
    fn nature(&self) -> &'static str {
        "owl"
    }

    fn db_path(&self) -> String {
        self.db_path.clone()
    }

    fn cli_command(&self) -> String {
        self.cmd.clone()
    }

    fn reduce_data_duplication(&self) -> bool {
        false // Views need the original content to remain available
    }

    fn reset_transforms(&self) -> bool {
        self.reset_transforms
    }

    fn resources(&self, tx: &Transaction) -> anyhow::Result<Vec<ResourceContent>> {
        let mut results = Vec::new();

        // Get OWL resources that have been transformed to JSON (xml->json transform only)
        // Exclude the view metadata transforms (owl->sql_views) to avoid duplicates
        let sql = r#"
            SELECT urt.content, urt.uniform_resource_id, ur.uri
            FROM uniform_resource_transform urt
            JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
            WHERE ur.nature = 'owl'
              AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
              AND json_extract(urt.elaboration, '$.to_nature') = 'json'
        "#;

        let mut stmt = tx.prepare_cached(sql)?;
        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            results.push(ResourceContent {
                content: row.get(0)?,
                ur_id: row.get(1)?,
                uri: row.get(2)?,
                file_path_abs: None,
            });
        }

        Ok(results)
    }

    fn transform(&mut self, tx: &Transaction) -> anyhow::Result<Vec<TransformedContent>> {
        let resources = self.resources(tx)?;
        let mut all_views = Vec::new();

        for resource in resources {
            // Parse the JSON to understand the structure
            let _json: Value = serde_json::from_str(&resource.content)
                .context("Failed to parse OWL JSON")?;

            // Generate SQL views from the OWL JSON
            let views = self.generate_ontology_views(&_json, &resource.uri, tx)?;

            all_views.push(TransformedContent {
                ur_id: resource.ur_id.clone(),
                uri: resource.uri.clone(),
                content: views,
                elaboration: UniformResourceTransformerElaboration {
                    uniform_resource_id: resource.ur_id,
                    new_table: None,
                    from_nature: "owl".to_string(),
                    to_nature: "sql_views".to_string(),
                    cmd: self.cmd.clone(),
                },
            });
        }

        Ok(all_views)
    }

    /// Override insert() to create views without inserting into uniform_resource_transform
    fn insert(&mut self) -> anyhow::Result<()> {
        let db_path = self.db_path();
        let mut dbc = DbConn::new(&db_path, 0, None)
            .with_context(|| format!("[owl-adapter] SQLite transaction in {db_path}"))?;

        let tx = dbc
            .init(None, None)
            .with_context(|| "[owl-adapter] Failed to start a database transaction")?;

        // Call transform() which creates the views via generate_ontology_views()
        // We don't need to do anything with the results since views are already created
        let _views = self.transform(&tx)
            .with_context(|| "[owl-adapter] Failed to create ontology views")?;

        tx.commit()
            .with_context(|| "[owl-adapter] Failed to commit the transaction")?;

        Ok(())
    }
}

impl OwlAdapter {
    /// Generate SQL views from OWL ontology JSON - comprehensive extraction of ALL information
    fn generate_ontology_views(
        &self,
        _json: &Value,
        _source_uri: &str,
        tx: &Transaction,
    ) -> anyhow::Result<Vec<Value>> {
        let mut views_created = Vec::new();

        // 1. Ontology Metadata View
        let ontology_metadata_sql = self.generate_ontology_metadata_view()?;
        tx.execute(&ontology_metadata_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_metadata",
            "view_type": "owl:Ontology",
            "sql": ontology_metadata_sql
        }));

        // 2. Classes View (enhanced with full support)
        let classes_view_sql = self.generate_classes_view_enhanced()?;
        tx.execute(&classes_view_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_classes",
            "view_type": "owl:Class",
            "sql": classes_view_sql
        }));

        // 3. Class Hierarchies (multiple subClassOf support)
        let class_hierarchy_sql = self.generate_class_hierarchy_view()?;
        tx.execute(&class_hierarchy_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_class_hierarchy",
            "view_type": "rdfs:subClassOf",
            "sql": class_hierarchy_sql
        }));

        // 4. Object Properties View
        let object_properties_view_sql = self.generate_object_properties_view()?;
        tx.execute(&object_properties_view_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_object_properties",
            "view_type": "owl:ObjectProperty",
            "sql": object_properties_view_sql
        }));

        // 5. Datatype Properties View
        let datatype_properties_view_sql = self.generate_datatype_properties_view()?;
        tx.execute(&datatype_properties_view_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_datatype_properties",
            "view_type": "owl:DatatypeProperty",
            "sql": datatype_properties_view_sql
        }));

        // 6. Annotation Properties (generic annotations)
        let annotation_properties_sql = self.generate_annotation_properties_view()?;
        tx.execute(&annotation_properties_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_annotations",
            "view_type": "owl:Annotation",
            "sql": annotation_properties_sql
        }));

        // 7. Restrictions View (cardinality and property constraints)
        let restrictions_sql = self.generate_restrictions_view()?;
        tx.execute(&restrictions_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_restrictions",
            "view_type": "owl:Restriction",
            "sql": restrictions_sql
        }));

        // 8. Disjoint Classes View
        let disjoint_classes_sql = self.generate_disjoint_classes_view()?;
        tx.execute(&disjoint_classes_sql, [])?;
        views_created.push(serde_json::json!({
            "view_name": "ontology_disjoint_classes",
            "view_type": "owl:AllDisjointClasses",
            "sql": disjoint_classes_sql
        }));

        Ok(views_created)
    }

    /// Extract ontology metadata (title, version, creator, etc.)
    fn generate_ontology_metadata_view(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_metadata AS
SELECT
    ur.uniform_resource_id,
    ur.uri as ontology_uri,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."$"."rdf:about"') as ontology_id,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."dcterms:title"[0]') as title,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."dcterms:description"[0]') as description,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."dcterms:creator"[0]') as creator,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."dcterms:created"[0]."_"') as created_date,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."dcterms:modified"[0]."_"') as modified_date,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."owl:versionInfo"[0]') as version,
    json_extract(urt.content, '$."rdf:RDF"."owl:Ontology"[0]."rdfs:comment"[0]') as comment
FROM uniform_resource_transform urt
JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
WHERE ur.nature = 'owl'
  AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
  AND json_extract(urt.elaboration, '$.to_nature') = 'json'"##;

        Ok(view_sql.to_string())
    }

    /// Enhanced classes view with all properties
    fn generate_classes_view_enhanced(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_classes AS
WITH owl_json AS (
    SELECT
        CASE
            WHEN json_type(urt.content) = 'array'
            THEN json_extract(urt.content, '$[0]')
            ELSE urt.content
        END as owl_content,
        ur.uniform_resource_id,
        ur.uri
    FROM uniform_resource_transform urt
    JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.nature = 'owl'
      AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
      AND json_extract(urt.elaboration, '$.to_nature') = 'json'
),
class_elements AS (
    SELECT
        uniform_resource_id,
        uri,
        value as class_data
    FROM owl_json, json_each(json_extract(owl_content, '$."rdf:RDF"."owl:Class"'))
)
SELECT
    uniform_resource_id,
    uri,
    json_extract(class_data, '$."$"."rdf:about"') as class_uri,
    json_extract(class_data, '$."rdfs:label"[0]') as label,
    json_extract(class_data, '$."rdfs:comment"[0]') as comment,
    json_extract(class_data, '$."skos:definition"[0]') as definition,
    json_extract(class_data, '$."skos:example"[0]') as example,
    json_extract(class_data, '$."skos:scopeNote"[0]') as scope_note,
    json_extract(class_data, '$."skos:prefLabel"[0]') as pref_label,
    json_extract(class_data, '$."skos:altLabel"[0]') as alt_label,
    json_extract(class_data, '$."dc:description"[0]') as dc_description,
    json_extract(class_data, '$."rdfs:seeAlso"[0]') as see_also,
    json_extract(class_data, '$."rdfs:isDefinedBy"[0]') as is_defined_by,
    -- Store full subClassOf data (may be string or array or object)
    json_extract(class_data, '$."rdfs:subClassOf"') as subclass_of_full,
    class_data as full_class_json
FROM class_elements
WHERE class_uri IS NOT NULL"##;

        Ok(view_sql.to_string())
    }

    /// Extract class hierarchy with support for multiple parents
    fn generate_class_hierarchy_view(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_class_hierarchy AS
WITH owl_json AS (
    SELECT
        CASE
            WHEN json_type(urt.content) = 'array'
            THEN json_extract(urt.content, '$[0]')
            ELSE urt.content
        END as owl_content,
        ur.uniform_resource_id,
        ur.uri
    FROM uniform_resource_transform urt
    JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.nature = 'owl'
      AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
      AND json_extract(urt.elaboration, '$.to_nature') = 'json'
),
class_elements AS (
    SELECT
        uniform_resource_id,
        uri,
        json_extract(value, '$."$"."rdf:about"') as class_uri,
        value as class_data
    FROM owl_json, json_each(json_extract(owl_content, '$."rdf:RDF"."owl:Class"'))
),
-- Handle both array and single subClassOf
subclass_raw AS (
    SELECT
        class_uri,
        uniform_resource_id,
        CASE
            -- If subClassOf is an array
            WHEN json_type(json_extract(class_data, '$."rdfs:subClassOf"')) = 'array' THEN
                value
            -- If subClassOf is an object
            WHEN json_type(json_extract(class_data, '$."rdfs:subClassOf"')) = 'object' THEN
                json_extract(class_data, '$."rdfs:subClassOf"')
            ELSE NULL
        END as subclass_entry
    FROM class_elements, json_each(
        CASE
            WHEN json_type(json_extract(class_data, '$."rdfs:subClassOf"')) = 'array'
            THEN json_extract(class_data, '$."rdfs:subClassOf"')
            WHEN json_type(json_extract(class_data, '$."rdfs:subClassOf"')) = 'object'
            THEN json_array(json_extract(class_data, '$."rdfs:subClassOf"'))
            ELSE '[]'
        END
    )
)
SELECT
    class_uri as child_class,
    uniform_resource_id,
    -- Extract parent class URI (could be direct reference or nested in Restriction)
    json_extract(subclass_entry, '$."$"."rdf:resource"') as parent_class,
    -- Check if this is a restriction
    CASE
        WHEN json_extract(subclass_entry, '$."owl:Restriction"') IS NOT NULL THEN 'restriction'
        ELSE 'simple'
    END as hierarchy_type,
    subclass_entry as full_subclass_json
FROM subclass_raw
WHERE parent_class IS NOT NULL OR hierarchy_type = 'restriction'"##;

        Ok(view_sql.to_string())
    }

    /// Object properties view
    fn generate_object_properties_view(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_object_properties AS
WITH owl_json AS (
    SELECT
        CASE
            WHEN json_type(urt.content) = 'array'
            THEN json_extract(urt.content, '$[0]')
            ELSE urt.content
        END as owl_content,
        ur.uniform_resource_id,
        ur.uri
    FROM uniform_resource_transform urt
    JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.nature = 'owl'
      AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
      AND json_extract(urt.elaboration, '$.to_nature') = 'json'
),
property_elements AS (
    SELECT
        uniform_resource_id,
        uri,
        value as property_data
    FROM owl_json, json_each(json_extract(owl_content, '$."rdf:RDF"."owl:ObjectProperty"'))
)
SELECT
    uniform_resource_id,
    uri,
    json_extract(property_data, '$."$"."rdf:about"') as property_uri,
    json_extract(property_data, '$."rdfs:label"[0]') as label,
    json_extract(property_data, '$."rdfs:comment"[0]') as comment,
    json_extract(property_data, '$."rdfs:domain"[0]."$"."rdf:resource"') as domain,
    json_extract(property_data, '$."rdfs:range"[0]."$"."rdf:resource"') as range,
    json_extract(property_data, '$."owl:inverseOf"[0]."$"."rdf:resource"') as inverse_of,
    json_extract(property_data, '$."skos:definition"[0]') as definition,
    json_extract(property_data, '$."skos:example"[0]') as example,
    json_extract(property_data, '$."rdfs:subPropertyOf"[0]."$"."rdf:resource"') as sub_property_of,
    property_data as full_property_json
FROM property_elements
WHERE property_uri IS NOT NULL"##;

        Ok(view_sql.to_string())
    }

    /// Datatype properties view
    fn generate_datatype_properties_view(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_datatype_properties AS
WITH owl_json AS (
    SELECT
        CASE
            WHEN json_type(urt.content) = 'array'
            THEN json_extract(urt.content, '$[0]')
            ELSE urt.content
        END as owl_content,
        ur.uniform_resource_id,
        ur.uri
    FROM uniform_resource_transform urt
    JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.nature = 'owl'
      AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
      AND json_extract(urt.elaboration, '$.to_nature') = 'json'
),
property_elements AS (
    SELECT
        uniform_resource_id,
        uri,
        value as property_data
    FROM owl_json, json_each(json_extract(owl_content, '$."rdf:RDF"."owl:DatatypeProperty"'))
)
SELECT
    uniform_resource_id,
    uri,
    json_extract(property_data, '$."$"."rdf:about"') as property_uri,
    json_extract(property_data, '$."rdfs:label"[0]') as label,
    json_extract(property_data, '$."rdfs:comment"[0]') as comment,
    json_extract(property_data, '$."rdfs:domain"[0]."$"."rdf:resource"') as domain,
    json_extract(property_data, '$."rdfs:range"[0]."$"."rdf:resource"') as range,
    json_extract(property_data, '$."skos:example"[0]') as example,
    json_extract(property_data, '$."skos:definition"[0]') as definition,
    property_data as full_property_json
FROM property_elements
WHERE property_uri IS NOT NULL"##;

        Ok(view_sql.to_string())
    }

    /// Generic annotation properties extractor
    fn generate_annotation_properties_view(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_annotations AS
WITH owl_json AS (
    SELECT
        CASE
            WHEN json_type(urt.content) = 'array'
            THEN json_extract(urt.content, '$[0]')
            ELSE urt.content
        END as owl_content,
        ur.uniform_resource_id,
        ur.uri
    FROM uniform_resource_transform urt
    JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.nature = 'owl'
      AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
      AND json_extract(urt.elaboration, '$.to_nature') = 'json'
),
annotation_elements AS (
    SELECT
        uniform_resource_id,
        uri,
        value as annotation_data
    FROM owl_json, json_each(json_extract(owl_content, '$."rdf:RDF"."owl:AnnotationProperty"'))
    WHERE json_extract(owl_content, '$."rdf:RDF"."owl:AnnotationProperty"') IS NOT NULL
)
SELECT
    uniform_resource_id,
    uri,
    json_extract(annotation_data, '$."$"."rdf:about"') as annotation_property_uri,
    json_extract(annotation_data, '$."rdfs:label"[0]') as label,
    json_extract(annotation_data, '$."rdfs:comment"[0]') as comment,
    annotation_data as full_annotation_json
FROM annotation_elements
WHERE annotation_property_uri IS NOT NULL"##;

        Ok(view_sql.to_string())
    }

    /// Extract OWL restrictions (cardinality, property constraints)
    fn generate_restrictions_view(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_restrictions AS
WITH owl_json AS (
    SELECT
        CASE
            WHEN json_type(urt.content) = 'array'
            THEN json_extract(urt.content, '$[0]')
            ELSE urt.content
        END as owl_content,
        ur.uniform_resource_id,
        ur.uri
    FROM uniform_resource_transform urt
    JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.nature = 'owl'
      AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
      AND json_extract(urt.elaboration, '$.to_nature') = 'json'
),
class_elements AS (
    SELECT
        uniform_resource_id,
        uri,
        json_extract(value, '$."$"."rdf:about"') as class_uri,
        value as class_data
    FROM owl_json, json_each(json_extract(owl_content, '$."rdf:RDF"."owl:Class"'))
),
-- Extract restrictions from subClassOf
subclass_restrictions AS (
    SELECT
        ce.class_uri,
        ce.uniform_resource_id,
        value as restriction_data
    FROM class_elements ce, json_each(
        CASE
            WHEN json_type(json_extract(ce.class_data, '$."rdfs:subClassOf"')) = 'array'
            THEN json_extract(ce.class_data, '$."rdfs:subClassOf"')
            WHEN json_type(json_extract(ce.class_data, '$."rdfs:subClassOf"')) = 'object'
            THEN json_array(json_extract(ce.class_data, '$."rdfs:subClassOf"'))
            ELSE '[]'
        END
    )
    WHERE json_extract(value, '$."owl:Restriction"') IS NOT NULL
)
SELECT
    class_uri,
    uniform_resource_id,
    json_extract(restriction_data, '$."owl:Restriction"[0]."owl:onProperty"[0]."$"."rdf:resource"') as on_property,
    json_extract(restriction_data, '$."owl:Restriction"[0]."owl:onClass"[0]."$"."rdf:resource"') as on_class,
    json_extract(restriction_data, '$."owl:Restriction"[0]."owl:qualifiedCardinality"[0]."_"') as cardinality,
    json_extract(restriction_data, '$."owl:Restriction"[0]."owl:minQualifiedCardinality"[0]."_"') as min_cardinality,
    json_extract(restriction_data, '$."owl:Restriction"[0]."owl:maxQualifiedCardinality"[0]."_"') as max_cardinality,
    json_extract(restriction_data, '$."owl:Restriction"[0]."owl:someValuesFrom"[0]."$"."rdf:resource"') as some_values_from,
    json_extract(restriction_data, '$."owl:Restriction"[0]."owl:allValuesFrom"[0]."$"."rdf:resource"') as all_values_from,
    restriction_data as full_restriction_json
FROM subclass_restrictions"##;

        Ok(view_sql.to_string())
    }

    /// Extract disjoint classes axioms
    fn generate_disjoint_classes_view(&self) -> anyhow::Result<String> {
        let view_sql = r##"CREATE VIEW IF NOT EXISTS ontology_disjoint_classes AS
WITH owl_json AS (
    SELECT
        urt.content as owl_content,
        ur.uniform_resource_id,
        ur.uri
    FROM uniform_resource_transform urt
    JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.nature = 'owl'
      AND json_extract(urt.elaboration, '$.from_nature') = 'xml'
      AND json_extract(urt.elaboration, '$.to_nature') = 'json'
      AND json_valid(urt.content)
),
-- Pattern 1: owl:disjointWith (binary disjoint relationships)
disjoint_with_raw AS (
    SELECT
        oj.uniform_resource_id,
        oj.uri,
        class_elem.value as class_data
    FROM owl_json oj,
         json_each(
            CASE
                WHEN json_type(json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"')) = 'array'
                THEN json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"')
                WHEN json_type(json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"')) = 'object'
                THEN json_array(json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"'))
                ELSE '[]'
            END
         ) as class_elem
    WHERE json_type(class_elem.value) = 'object'
      AND json_extract(class_elem.value, '$."owl:disjointWith"') IS NOT NULL
),
disjoint_with AS (
    SELECT
        dwr.uniform_resource_id,
        dwr.uri,
        json_extract(dwr.class_data, '$."$"."rdf:about"') as class_uri,
        json_extract(dw.value, '$."$"."rdf:resource"') as disjoint_with_class,
        'owl:disjointWith' as pattern_type,
        dwr.class_data as full_disjoint_json
    FROM disjoint_with_raw dwr,
         json_each(
            CASE
                WHEN json_type(json_extract(dwr.class_data, '$."owl:disjointWith"')) = 'array'
                THEN json_extract(dwr.class_data, '$."owl:disjointWith"')
                WHEN json_type(json_extract(dwr.class_data, '$."owl:disjointWith"')) = 'object'
                THEN json_array(json_extract(dwr.class_data, '$."owl:disjointWith"'))
                ELSE '[]'
            END
         ) as dw
    WHERE json_type(dw.value) = 'object'
      AND class_uri IS NOT NULL
      AND disjoint_with_class IS NOT NULL
),
-- Pattern 2: owl:AllDisjointClasses (multiple mutually exclusive classes)
all_disjoint_classes_raw AS (
    SELECT
        oj.uniform_resource_id,
        oj.uri,
        json_extract(oj.owl_content, '$."rdf:RDF"."owl:AllDisjointClasses"') as adc_data
    FROM owl_json oj
    WHERE adc_data IS NOT NULL
),
all_disjoint_classes AS (
    SELECT
        adcr.uniform_resource_id,
        adcr.uri,
        adc_elem.value as disjoint_data
    FROM all_disjoint_classes_raw adcr,
         json_each(
            CASE
                WHEN json_type(adcr.adc_data) = 'array'
                THEN adcr.adc_data
                WHEN json_type(adcr.adc_data) = 'object'
                THEN json_array(adcr.adc_data)
                ELSE '[]'
            END
         ) as adc_elem
    WHERE json_type(adc_elem.value) = 'object'
      AND json_extract(adc_elem.value, '$."owl:members"') IS NOT NULL
),
all_disjoint_members AS (
    SELECT
        adc.uniform_resource_id,
        adc.uri,
        json_extract(member.value, '$."$"."rdf:about"') as class_uri,
        NULL as disjoint_with_class,
        'owl:AllDisjointClasses' as pattern_type,
        adc.disjoint_data as full_disjoint_json
    FROM all_disjoint_classes adc,
    json_tree(adc.disjoint_data, '$."owl:members"') as member
    WHERE member.type = 'object'
      AND json_extract(member.value, '$."$"."rdf:about"') IS NOT NULL
),
-- Pattern 3: owl:disjointUnionOf (class defined as disjoint union of others)
disjoint_union_raw AS (
    SELECT
        oj.uniform_resource_id,
        oj.uri,
        class_elem.value as class_data
    FROM owl_json oj,
         json_each(
            CASE
                WHEN json_type(json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"')) = 'array'
                THEN json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"')
                WHEN json_type(json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"')) = 'object'
                THEN json_array(json_extract(oj.owl_content, '$."rdf:RDF"."owl:Class"'))
                ELSE '[]'
            END
         ) as class_elem
    WHERE json_type(class_elem.value) = 'object'
      AND json_extract(class_elem.value, '$."owl:disjointUnionOf"') IS NOT NULL
),
disjoint_union AS (
    SELECT
        dur.uniform_resource_id,
        dur.uri,
        json_extract(dur.class_data, '$."$"."rdf:about"') as parent_class_uri,
        COALESCE(
            json_extract(du_member.value, '$."$"."rdf:about"'),
            json_extract(du_member.value, '$."$"."rdf:resource"')
        ) as member_class_uri,
        'owl:disjointUnionOf' as pattern_type,
        dur.class_data as full_disjoint_json
    FROM disjoint_union_raw dur,
         json_tree(dur.class_data, '$."owl:disjointUnionOf"') as du_member
    WHERE du_member.type = 'object'
      AND parent_class_uri IS NOT NULL
      AND member_class_uri IS NOT NULL
)
-- Combine all patterns with UNION (deduplicate)
SELECT DISTINCT
    uniform_resource_id,
    uri,
    class_uri,
    disjoint_with_class,
    pattern_type,
    full_disjoint_json
FROM disjoint_with
UNION
SELECT DISTINCT
    uniform_resource_id,
    uri,
    class_uri,
    disjoint_with_class,
    pattern_type,
    full_disjoint_json
FROM all_disjoint_members
UNION
SELECT DISTINCT
    uniform_resource_id,
    uri,
    member_class_uri as class_uri,
    parent_class_uri as disjoint_with_class,
    pattern_type,
    full_disjoint_json
FROM disjoint_union"##;

        Ok(view_sql.to_string())
    }
}
