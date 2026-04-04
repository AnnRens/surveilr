use super::{ResourceContent, TransformedContent, Transformer, UniformResourceTransformerElaboration};
use anyhow::{Context, Result};
use rusqlite::Transaction;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SingerAdapter {
    /// The RSSD path
    pub db_path: String,
    /// The full CLI command that was executed for this transformation to occur
    pub cmd: String,
    /// Reduce data duplication
    pub reduce_data_duplication: bool,
    /// Reset transforms
    pub reset_transforms: bool,
    /// State mode for incremental processing
    pub state_mode: String,
    /// Stream prefix for view names
    pub stream_prefix: Option<String>,
    /// Filter streams by criteria
    pub filter: Option<String>,
}

impl SingerAdapter {
    pub fn new(
        db_path: &str,
        cmd: &str,
        reduce_data_duplication: bool,
        reset_transforms: bool,
        state_mode: String,
        stream_prefix: Option<String>,
        filter: Option<String>,
    ) -> Self {
        SingerAdapter {
            db_path: db_path.to_string(),
            cmd: cmd.to_string(),
            reduce_data_duplication,
            reset_transforms,
            state_mode,
            stream_prefix,
            filter,
        }
    }
}

impl Transformer for SingerAdapter {
    fn nature(&self) -> &'static str {
        "json"
    }

    fn db_path(&self) -> String {
        self.db_path.clone()
    }

    fn cli_command(&self) -> String {
        self.cmd.clone()
    }

    fn reduce_data_duplication(&self) -> bool {
        // Views need the original content to remain available, so never reduce data
        false
    }

    fn reset_transforms(&self) -> bool {
        self.reset_transforms
    }

    fn resources(&self, tx: &Transaction) -> anyhow::Result<Vec<ResourceContent>> {
        let mut results = Vec::new();
        
        // Get both JSON and JSONL resources for Singer adaptation
        let sql = "SELECT content, uniform_resource_id, uri FROM uniform_resource WHERE nature IN ('json', 'jsonl')";
        let mut stmt = tx.prepare_cached(sql)?;
        let mut rows = stmt.query([])?;

        while let Some(row) = rows.next()? {
            let uri: String = row.get(2)?;
            
            // If CLI prefix is specified, only process files that match the prefix
            if let Some(cli_prefix) = &self.stream_prefix {
                if let Some(file_prefix) = self.extract_filename_prefix(&uri) {
                    // Only process if file prefix matches CLI prefix (e.g., gitlab_ matches gitlab)
                    if file_prefix == cli_prefix.trim_end_matches('_') {
                        results.push(ResourceContent {
                            content: row.get(0)?,
                            ur_id: row.get(1)?,
                            uri,
                            file_path_abs: None,
                        });
                    }
                }
            } else {
                // No CLI prefix specified, process all Singer files
                results.push(ResourceContent {
                    content: row.get(0)?,
                    ur_id: row.get(1)?,
                    uri,
                    file_path_abs: None,
                });
            }
        }

        Ok(results)
    }

    fn transform(&mut self, tx: &Transaction) -> Result<Vec<TransformedContent>> {
        let mut results = Vec::new();
        let resources = self.resources(tx)?;

        // Group resources by their base URI (without #L suffix) to process Singer messages together
        let mut grouped_resources: std::collections::HashMap<String, Vec<ResourceContent>> = std::collections::HashMap::new();
        
        for resource in resources {
            if self.is_singer_content(&resource.content) {
                // Extract base URI by removing #L suffix
                let base_uri = if let Some(pos) = resource.uri.rfind("#L") {
                    resource.uri[..pos].to_string()
                } else {
                    resource.uri.clone()
                };
                
                grouped_resources.entry(base_uri).or_default().push(resource);
            }
        }

        // Process each group of Singer messages
        for (base_uri, group_resources) in grouped_resources {
            // Combine all Singer messages from the same source
            let combined_content = group_resources.iter()
                .map(|r| r.content.as_str())
                .collect::<Vec<&str>>()
                .join("\n");
            
            // Create a virtual resource with combined content
            let combined_resource = ResourceContent {
                content: combined_content,
                ur_id: group_resources[0].ur_id.clone(),
                uri: base_uri,
                file_path_abs: None,
            };
            
            // Parse combined Singer content and extract STATE info
            let (final_state, should_process) = self.analyze_singer_state(&combined_resource.content)?;
            
            if should_process {
                let transformed_data = self.adapt_singer_content(&combined_resource, tx, &final_state)?;
                if !transformed_data.is_empty() {
                    results.push(TransformedContent {
                        ur_id: combined_resource.ur_id.clone(),
                        uri: combined_resource.uri.clone(),
                        content: transformed_data,
                        elaboration: UniformResourceTransformerElaboration {
                            uniform_resource_id: combined_resource.ur_id.clone(),
                            new_table: None,
                            from_nature: "jsonl".to_string(),
                            to_nature: "json".to_string(),
                            cmd: self.cmd.clone(),
                        },
                    });
                }
            }
        }

        Ok(results)
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
enum SingerMessage {
    #[serde(rename = "SCHEMA")]
    Schema {
        stream: String,
        schema: SingerSchema,
        #[allow(dead_code)]
        key_properties: Vec<String>,
    },
    #[serde(rename = "RECORD")]
    Record {
        #[allow(dead_code)]
        stream: String,
        #[allow(dead_code)]
        record: Value,
        #[allow(dead_code)]
        time_extracted: Option<String>,
    },
    #[serde(rename = "STATE")]
    State { value: Value },
}

#[derive(Debug, Deserialize)]
struct SingerSchema {
    #[serde(rename = "type")]
    #[allow(dead_code)]
    pub schema_type: Option<Value>,
    pub properties: HashMap<String, SingerProperty>,
}

#[derive(Debug, Deserialize, Clone)]
struct SingerProperty {
    #[serde(rename = "type")]
    pub property_type: Option<Value>,
    #[serde(rename = "anyOf")]
    pub any_of: Option<Vec<Value>>,
    #[serde(rename = "items")]
    #[allow(dead_code)]
    pub items: Option<Value>,
    #[serde(rename = "properties")]
    #[allow(dead_code)]
    pub properties: Option<HashMap<String, Value>>,
    #[serde(flatten)]
    #[allow(dead_code)]
    pub additional: HashMap<String, Value>,
}

impl SingerAdapter {
    fn extract_filename_prefix(&self, uri: &str) -> Option<String> {
        use std::path::Path;
        let filename = Path::new(uri).file_name()?.to_str()?;
        
        // Look for patterns like "prefix.*.surveilr[service].*" - works for singer, meltano, airbyte
        if let Some(pos) = filename.find(".surveilr[") {
            if let Some(end_pos) = filename[pos..].find("]") {
                let service_part = &filename[pos..pos + end_pos + 1];
                // Extract service type from brackets - support multiple ELT services
                if service_part.contains("singer") || service_part.contains("meltano") || service_part.contains("airbyte") {
                    let prefix_part = &filename[..pos];
                    // Get the first part before any dots
                    if let Some(first_dot) = prefix_part.find('.') {
                        Some(prefix_part[..first_dot].to_string())
                    } else {
                        Some(prefix_part.to_string())
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    }

    fn analyze_singer_state(&self, content: &str) -> Result<(Option<Value>, bool)> {
        let mut final_state: Option<Value> = None;
        let mut has_bookmarks = false;
        
        // Find the final STATE message with complete bookmarks
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            
            if let Ok(SingerMessage::State { value }) = serde_json::from_str::<SingerMessage>(line) {
                final_state = Some(value.clone());
                // Check if this STATE has bookmarks (indicating completion)
                if let Some(_obj) = value.as_object().filter(|obj| obj.contains_key("bookmarks")) {
                    has_bookmarks = true;
                }
            }
        }
        
        // Determine if we should process based on state_mode
        let should_process = match self.state_mode.as_str() {
            "full" => true, // Always process everything, ignore STATE
            "latest" => has_bookmarks, // Only process if we have complete bookmarks
            _ => {
                // Check if state_mode is a timestamp - for future incremental support
                true // For now, default to processing
            }
        };
        
        Ok((final_state, should_process))
    }

    fn is_singer_content(&self, content: &str) -> bool {
        // Check if content contains Singer message types
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            
            if let Ok(message) = serde_json::from_str::<SingerMessage>(line) {
                match message {
                    SingerMessage::Schema { .. } | 
                    SingerMessage::Record { .. } | 
                    SingerMessage::State { .. } => return true,
                }
            }
        }
        false
    }

    fn adapt_singer_content(
        &self,
        resource: &ResourceContent,
        tx: &Transaction,
        _final_state: &Option<Value>,
    ) -> Result<Vec<Value>> {
        let content = &resource.content;
        let mut schemas: HashMap<String, SingerSchema> = HashMap::new();
        let mut views_created = Vec::new();

        // First pass: collect schemas
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            if let Ok(SingerMessage::Schema { stream, schema, .. }) = serde_json::from_str::<SingerMessage>(line) {
                schemas.insert(stream, schema);
            }
        }

        // Second pass: create views based on schemas
        for (stream_name, _schema) in &schemas {
            // Apply stream filtering if specified
            if let Some(filter) = &self.filter {
                if filter.contains("schema_name=") {
                    let filter_stream = filter.replace("schema_name=", "").replace("'", "").replace("\"", "");
                    if stream_name != &filter_stream {
                        continue; // Skip this stream
                    }
                }
            }
            
            // Use CLI prefix if specified, otherwise use filename prefix, or just stream name
            let view_name = if let Some(cli_prefix) = &self.stream_prefix {
                let sanitized_prefix = self.sanitize_table_name(cli_prefix);
                let sanitized_stream = self.sanitize_table_name(stream_name);
                format!("{}_{}", sanitized_prefix, sanitized_stream)
            } else if let Some(prefix) = self.extract_filename_prefix(&resource.uri) {
                let sanitized_prefix = self.sanitize_table_name(&prefix);
                let sanitized_stream = self.sanitize_table_name(stream_name);
                format!("{}_{}", sanitized_prefix, sanitized_stream)
            } else {
                self.sanitize_table_name(stream_name).to_string()
            };

            // Generate view SQL based on JSON schema
            let view_sql = self.generate_view_sql_from_schema(&view_name, stream_name, _schema, &resource.uri)?;

            // Execute DROP and CREATE as separate statements
            let drop_sql = format!("DROP VIEW IF EXISTS {}", view_name);
            tx.execute(&drop_sql, [])
                .with_context(|| format!("Failed to drop existing view: {}", view_name))?;
                
            tx.execute(&view_sql, [])
                .with_context(|| format!("Failed to create Singer view: {}", view_name))?;

            // Create performance indexes for this view
            // Note: Index creation is now handled generically without base_uri parsing

            // URI index for exact equality matching
            let index_name = format!("idx_singer_uri_{}", view_name);
            let create_index_sql = format!(
                "CREATE INDEX IF NOT EXISTS {} ON uniform_resource(uri)",
                index_name
            );
            tx.execute(&create_index_sql, [])
                .with_context(|| format!("Failed to create URI index for view: {}", view_name))?;

            // JSON type and stream composite index for performance
            let json_composite_index = format!("idx_singer_composite_{}", view_name);
            let create_composite_index = format!(
                "CREATE INDEX IF NOT EXISTS {} ON uniform_resource(JSON_EXTRACT(content, '$.type'), JSON_EXTRACT(content, '$.stream'), uri)",
                json_composite_index
            );
            tx.execute(&create_composite_index, [])
                .unwrap_or(0); // Non-critical, continue if fails

            views_created.push(view_name.clone());

            // Create attachments view for any stream with attachment-containing fields
            // Check for common text fields: body, description, content, notes, comment, text
            let text_attachment_field = ["body", "description", "content", "notes", "comment", "text"]
                .iter()
                .find(|&&field| _schema.properties.contains_key(field))
                .map(|s| s.to_string());

            if let Some(field_name) = text_attachment_field {
                // Check if any records actually have markdown links/images OR HTML img/a tags OR plain URLs before creating view
                let check_sql = format!(
                    "SELECT COUNT(*) FROM {} WHERE {} IS NOT NULL AND ({} LIKE '%![%](%' OR {} LIKE '%[%](http%' OR {} LIKE '%<img%src=%' OR {} LIKE '%<a%href=%' OR {} LIKE '%http://%' OR {} LIKE '%https://%')",
                    view_name, field_name, field_name, field_name, field_name, field_name, field_name, field_name
                );

                let has_attachments: i64 = tx
                    .query_row(&check_sql, [], |row| row.get(0))
                    .unwrap_or(0);

                // Only create attachments view if there's actual data with markdown or HTML patterns
                if has_attachments > 0 {
                    let attachments_view_name = format!("{}_attachments", view_name);
                    let attachments_view_sql = self.generate_attachments_view_sql(
                        &attachments_view_name,
                        &view_name,
                        &field_name
                    )?;

                    let drop_attachments_sql = format!("DROP VIEW IF EXISTS {}", attachments_view_name);
                    tx.execute(&drop_attachments_sql, [])
                        .with_context(|| format!("Failed to drop existing attachments view: {}", attachments_view_name))?;

                    tx.execute(&attachments_view_sql, [])
                        .with_context(|| format!("Failed to create attachments view: {}", attachments_view_name))?;

                    views_created.push(attachments_view_name);
                }
            }

            // Check for JSON array attachment fields (Jira, etc.)
            let json_attachment_field = ["attachment", "attachments"]
                .iter()
                .find(|&&field| _schema.properties.contains_key(field))
                .map(|s| s.to_string());

            if let Some(field_name) = json_attachment_field {
                // Check if any records have non-empty JSON arrays
                let check_sql = format!(
                    "SELECT COUNT(*) FROM {} WHERE {} IS NOT NULL AND {} != '[]' AND {} != ''",
                    view_name, field_name, field_name, field_name
                );

                let has_attachments: i64 = tx
                    .query_row(&check_sql, [], |row| row.get(0))
                    .unwrap_or(0);

                // Only create attachments view if there's actual data
                if has_attachments > 0 {
                    let attachments_view_name = format!("{}_attachments", view_name);
                    let attachments_view_sql = self.generate_json_attachments_view_sql(
                        &attachments_view_name,
                        &view_name,
                        &field_name
                    )?;

                    let drop_attachments_sql = format!("DROP VIEW IF EXISTS {}", attachments_view_name);
                    tx.execute(&drop_attachments_sql, [])
                        .with_context(|| format!("Failed to drop existing attachments view: {}", attachments_view_name))?;

                    tx.execute(&attachments_view_sql, [])
                        .with_context(|| format!("Failed to create attachments view: {}", attachments_view_name))?;

                    views_created.push(attachments_view_name);
                }
            }
        }

        // Return metadata about what was processed
        Ok(vec![serde_json::json!({
            "processed_streams": schemas.keys().collect::<Vec<_>>(),
            "views_created": views_created,
            "total_lines_processed": content.lines().count(),
            "uniform_resource_id": resource.ur_id
        })])
    }

    fn sanitize_table_name(&self, name: &str) -> String {
        name.chars()
            .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
            .collect()
    }

    fn determine_sqlite_type(&self, field_schema: &SingerProperty) -> &'static str {
        // Handle simple type field
        if let Some(type_val) = &field_schema.property_type {
            match type_val {
                Value::String(s) => match s.as_str() {
                    "integer" => "INTEGER",
                    "number" => "REAL",
                    "boolean" => "BOOLEAN",
                    _ => "TEXT",
                },
                Value::Array(arr) => {
                    // Handle array types like ["null", "integer"]
                    for item in arr {
                        if let Value::String(s) = item {
                            match s.as_str() {
                                "integer" => return "INTEGER",
                                "number" => return "REAL", 
                                "boolean" => return "BOOLEAN",
                                "string" => return "TEXT",
                                _ => continue,
                            }
                        }
                    }
                    "TEXT"
                },
                _ => "TEXT",
            }
        }
        // Handle anyOf field
        else if let Some(any_of) = &field_schema.any_of {
            for option in any_of {
                if let Some(obj) = option.as_object() {
                    if let Some(Value::String(s)) = obj.get("type") {
                        match s.as_str() {
                            "integer" => return "INTEGER",
                            "number" => return "REAL",
                            "boolean" => return "BOOLEAN", 
                            "string" => return "TEXT",
                            _ => continue,
                        }
                    }
                }
            }
            "TEXT"
        }
        // Default for complex objects, arrays, etc.
        else {
            "TEXT"
        }
    }

    fn generate_view_sql_from_schema(
        &self,
        view_name: &str,
        stream_name: &str,
        schema: &SingerSchema,
        source_uri: &str,
    ) -> anyhow::Result<String> {
        
        // Generate column selections from schema properties
        let mut column_selections = Vec::new();
        
        if !schema.properties.is_empty() {
            for (field_name, field_schema) in &schema.properties {
                let sanitized_field = self.sanitize_table_name(field_name);
                let json_path = format!("$.record.{}", field_name);
                
                // Determine SQLite type based on schema type
                let cast_type = self.determine_sqlite_type(field_schema);
                
                column_selections.push(format!(
                    "    CAST(JSON_EXTRACT(content, '{}') AS {}) as \"{}\"",
                    json_path, cast_type, sanitized_field
                ));
            }
        }
        
        // If no properties found, create basic columns
        if column_selections.is_empty() {
            column_selections.push("    JSON_EXTRACT(content, '$.record') as record_data".to_string());
            column_selections.push("    uniform_resource_id".to_string());
            column_selections.push("    uri".to_string());
        } else {
            // Add metadata columns
            column_selections.push("    uniform_resource_id".to_string());
            column_selections.push("    uri".to_string());
        }
        
        // Extract source URI base for exact filtering (remove #L suffixes)
        let base_uri = source_uri.split('#').next().unwrap_or(source_uri);
        
        // Performance optimization: Use exact equality by identifying the source file
        // Filter by the exact source file URI (without #L fragments) and let JSON filtering handle the rest
        let base_uri_escaped = base_uri.replace("'", "''");
        let uri_filter = format!(
            "SUBSTR(uri, 1, LENGTH('{}')) = '{}'",
            base_uri_escaped, base_uri_escaped
        );
        
        // Note: Indexes are created at the execution level, not here
        
        // Special filtering for GitHub issues to exclude pull requests
        let additional_where = if view_name == "github_issues" {
            "\n  AND JSON_EXTRACT(content, '$.record.pull_request') IS NULL"
        } else {
            ""
        };
        
        let create_view_sql = format!(
            "CREATE VIEW {} AS\nSELECT\n{}\nFROM uniform_resource\nWHERE {}\n  AND JSON_EXTRACT(content, '$.type') = 'RECORD'\n  AND JSON_EXTRACT(content, '$.stream') = '{}'{}",
            view_name,
            column_selections.join(",\n"),
            uri_filter,
            stream_name,
            additional_where
        );
        
        // Return the view creation SQL - indexes will be created separately
        // Note: Index creation should be handled at the caller level
        
        Ok(create_view_sql)
    }

    fn generate_attachments_view_sql(
        &self,
        attachments_view_name: &str,
        source_view_name: &str,
        content_field_name: &str,
    ) -> anyhow::Result<String> {
        // Generate SQL view that extracts attachment URLs from text fields (body, description, notes, etc.)
        // Works for GitHub, GitLab, Jira, and any other platform
        // Handles both markdown format and HTML format (img/a tags)
        let view_sql = format!(
            r#"CREATE VIEW {attachments_view} AS
WITH RECURSIVE
base_content AS (
    SELECT
        id as record_id,
        {content_field} as content
    FROM {source_view}
    WHERE {content_field} IS NOT NULL
      AND (
        {content_field} LIKE '%![%](%' OR
        {content_field} LIKE '%[%](http%' OR
        {content_field} LIKE '%<img%src=%' OR
        {content_field} LIKE '%<a%href=%' OR
        {content_field} LIKE '%http://%' OR
        {content_field} LIKE '%https://%'
      )
),
-- Recursive CTE to extract ALL markdown images ![alt](url)
markdown_images(record_id, content, url, remaining, iteration) AS (
    -- Base case: find first markdown image
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(content, '![') > 0 AND INSTR(SUBSTR(content, INSTR(content, '![')), '](') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    content,
                    INSTR(content, '![') + INSTR(SUBSTR(content, INSTR(content, '![')), '](') + 1,
                    INSTR(SUBSTR(content, INSTR(content, '![') + INSTR(SUBSTR(content, INSTR(content, '![')), '](')), ')') - 2
                ))
                WHERE INSTR(SUBSTR(content, INSTR(content, '![') + INSTR(SUBSTR(content, INSTR(content, '![')), '](')), ')') > 0
            )
        END,
        CASE
            WHEN INSTR(content, '![') > 0
            THEN SUBSTR(content, INSTR(content, '![') + 2)
        END,
        1
    FROM base_content

    UNION ALL

    -- Recursive case: find next markdown image in remaining content
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(remaining, '![') > 0 AND INSTR(SUBSTR(remaining, INSTR(remaining, '![')), '](') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    remaining,
                    INSTR(remaining, '![') + INSTR(SUBSTR(remaining, INSTR(remaining, '![')), '](') + 1,
                    INSTR(SUBSTR(remaining, INSTR(remaining, '![') + INSTR(SUBSTR(remaining, INSTR(remaining, '![')), '](')), ')') - 2
                ))
                WHERE INSTR(SUBSTR(remaining, INSTR(remaining, '![') + INSTR(SUBSTR(remaining, INSTR(remaining, '![')), '](')), ')') > 0
            )
        END,
        CASE
            WHEN INSTR(remaining, '![') > 0
            THEN SUBSTR(remaining, INSTR(remaining, '![') + 2)
        END,
        iteration + 1
    FROM markdown_images
    WHERE remaining IS NOT NULL
      AND INSTR(remaining, '![') > 0
      AND iteration < 50
),
-- Recursive CTE to extract ALL HTML images <img src="url"
html_images(record_id, content, url, remaining, iteration) AS (
    -- Base case: find first HTML image
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(content, '<img') > 0 AND INSTR(SUBSTR(content, INSTR(content, '<img')), 'src="') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    content,
                    INSTR(content, '<img') + INSTR(SUBSTR(content, INSTR(content, '<img')), 'src="') + 4,
                    INSTR(SUBSTR(content, INSTR(content, '<img') + INSTR(SUBSTR(content, INSTR(content, '<img')), 'src="') + 4), '"') - 1
                ))
                WHERE INSTR(SUBSTR(content, INSTR(content, '<img') + INSTR(SUBSTR(content, INSTR(content, '<img')), 'src="') + 4), '"') > 0
            )
        END,
        CASE
            WHEN INSTR(content, '<img') > 0
            THEN SUBSTR(content, INSTR(content, '<img') + 4)
        END,
        1
    FROM base_content

    UNION ALL

    -- Recursive case: find next HTML image
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(remaining, '<img') > 0 AND INSTR(SUBSTR(remaining, INSTR(remaining, '<img')), 'src="') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    remaining,
                    INSTR(remaining, '<img') + INSTR(SUBSTR(remaining, INSTR(remaining, '<img')), 'src="') + 4,
                    INSTR(SUBSTR(remaining, INSTR(remaining, '<img') + INSTR(SUBSTR(remaining, INSTR(remaining, '<img')), 'src="') + 4), '"') - 1
                ))
                WHERE INSTR(SUBSTR(remaining, INSTR(remaining, '<img') + INSTR(SUBSTR(remaining, INSTR(remaining, '<img')), 'src="') + 4), '"') > 0
            )
        END,
        CASE
            WHEN INSTR(remaining, '<img') > 0
            THEN SUBSTR(remaining, INSTR(remaining, '<img') + 4)
        END,
        iteration + 1
    FROM html_images
    WHERE remaining IS NOT NULL
      AND INSTR(remaining, '<img') > 0
      AND iteration < 50
),
-- Recursive CTE to extract ALL markdown links [text](url) - non-images
markdown_links(record_id, content, url, remaining, iteration) AS (
    -- Base case: find first markdown link [text](url)
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(content, '[') > 0 AND INSTR(SUBSTR(content, INSTR(content, '[')), '](http') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    content,
                    INSTR(content, '[') + INSTR(SUBSTR(content, INSTR(content, '[')), '](') + 1,
                    INSTR(SUBSTR(content, INSTR(content, '[') + INSTR(SUBSTR(content, INSTR(content, '[')), '](')), ')') - 2
                ))
                WHERE INSTR(SUBSTR(content, INSTR(content, '[') + INSTR(SUBSTR(content, INSTR(content, '[')), '](')), ')') > 0
            )
        END,
        CASE
            WHEN INSTR(content, '[') > 0
            THEN SUBSTR(content, INSTR(content, '[') + 1)
        END,
        1
    FROM base_content

    UNION ALL

    -- Recursive case: find next markdown link
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(remaining, '[') > 0 AND INSTR(SUBSTR(remaining, INSTR(remaining, '[')), '](http') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    remaining,
                    INSTR(remaining, '[') + INSTR(SUBSTR(remaining, INSTR(remaining, '[')), '](') + 1,
                    INSTR(SUBSTR(remaining, INSTR(remaining, '[') + INSTR(SUBSTR(remaining, INSTR(remaining, '[')), '](')), ')') - 2
                ))
                WHERE INSTR(SUBSTR(remaining, INSTR(remaining, '[') + INSTR(SUBSTR(remaining, INSTR(remaining, '[')), '](')), ')') > 0
            )
        END,
        CASE
            WHEN INSTR(remaining, '[') > 0
            THEN SUBSTR(remaining, INSTR(remaining, '[') + 1)
        END,
        iteration + 1
    FROM markdown_links
    WHERE remaining IS NOT NULL
      AND INSTR(remaining, '[') > 0
      AND iteration < 50
),
-- Recursive CTE to extract ALL plain URLs (https:// or http://)
plain_urls(record_id, content, url, remaining, iteration) AS (
    -- Base case: find first plain URL
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(content, 'https://') > 0 OR INSTR(content, 'http://') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    content,
                    CASE
                        WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://'))
                        THEN INSTR(content, 'https://')
                        ELSE INSTR(content, 'http://')
                    END,
                    CASE
                        -- Find minimum position of any delimiter: space, newline, ), >, <, ", '
                        WHEN (
                            SELECT MIN(pos) FROM (
                                SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), ' '), 0) as pos
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), CHAR(10)), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), ')'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), '>'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), '<'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), '"'), 0)
                            ) WHERE pos IS NOT NULL
                        ) > 0
                        THEN (
                            SELECT MIN(pos) - 1 FROM (
                                SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), ' '), 0) as pos
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), CHAR(10)), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), ')'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), '>'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), '<'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(content, CASE WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://')) THEN INSTR(content, 'https://') ELSE INSTR(content, 'http://') END), '"'), 0)
                            ) WHERE pos IS NOT NULL
                        )
                        ELSE LENGTH(content)
                    END
                ))
            )
        END,
        CASE
            WHEN INSTR(content, 'https://') > 0 OR INSTR(content, 'http://') > 0
            THEN SUBSTR(content,
                CASE
                    WHEN INSTR(content, 'https://') > 0 AND (INSTR(content, 'http://') = 0 OR INSTR(content, 'https://') < INSTR(content, 'http://'))
                    THEN INSTR(content, 'https://') + 8
                    ELSE INSTR(content, 'http://') + 7
                END
            )
        END,
        1
    FROM base_content

    UNION ALL

    -- Recursive case: find next plain URL
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(remaining, 'https://') > 0 OR INSTR(remaining, 'http://') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    remaining,
                    CASE
                        WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://'))
                        THEN INSTR(remaining, 'https://')
                        ELSE INSTR(remaining, 'http://')
                    END,
                    CASE
                        -- Find minimum position of any delimiter: space, newline, ), >, <, ", '
                        WHEN (
                            SELECT MIN(pos) FROM (
                                SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), ' '), 0) as pos
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), CHAR(10)), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), ')'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), '>'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), '<'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), '"'), 0)
                            ) WHERE pos IS NOT NULL
                        ) > 0
                        THEN (
                            SELECT MIN(pos) - 1 FROM (
                                SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), ' '), 0) as pos
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), CHAR(10)), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), ')'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), '>'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), '<'), 0)
                                UNION ALL SELECT NULLIF(INSTR(SUBSTR(remaining, CASE WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://')) THEN INSTR(remaining, 'https://') ELSE INSTR(remaining, 'http://') END), '"'), 0)
                            ) WHERE pos IS NOT NULL
                        )
                        ELSE LENGTH(remaining)
                    END
                ))
            )
        END,
        CASE
            WHEN INSTR(remaining, 'https://') > 0 OR INSTR(remaining, 'http://') > 0
            THEN SUBSTR(remaining,
                CASE
                    WHEN INSTR(remaining, 'https://') > 0 AND (INSTR(remaining, 'http://') = 0 OR INSTR(remaining, 'https://') < INSTR(remaining, 'http://'))
                    THEN INSTR(remaining, 'https://') + 8
                    ELSE INSTR(remaining, 'http://') + 7
                END
            )
        END,
        iteration + 1
    FROM plain_urls
    WHERE remaining IS NOT NULL
      AND (INSTR(remaining, 'https://') > 0 OR INSTR(remaining, 'http://') > 0)
      AND iteration < 50
),
-- Recursive CTE to extract ALL HTML anchor links <a href="url">
html_links(record_id, content, url, remaining, iteration) AS (
    -- Base case: find first HTML anchor
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(content, '<a') > 0 AND INSTR(SUBSTR(content, INSTR(content, '<a')), 'href="') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    content,
                    INSTR(content, '<a') + INSTR(SUBSTR(content, INSTR(content, '<a')), 'href="') + 5,
                    INSTR(SUBSTR(content, INSTR(content, '<a') + INSTR(SUBSTR(content, INSTR(content, '<a')), 'href="') + 5), '"') - 1
                ))
                WHERE INSTR(SUBSTR(content, INSTR(content, '<a') + INSTR(SUBSTR(content, INSTR(content, '<a')), 'href="') + 5), '"') > 0
            )
        END,
        CASE
            WHEN INSTR(content, '<a') > 0
            THEN SUBSTR(content, INSTR(content, '<a') + 2)
        END,
        1
    FROM base_content

    UNION ALL

    -- Recursive case: find next HTML anchor
    SELECT
        record_id,
        content,
        CASE
            WHEN INSTR(remaining, '<a') > 0 AND INSTR(SUBSTR(remaining, INSTR(remaining, '<a')), 'href="') > 0
            THEN (
                SELECT TRIM(SUBSTR(
                    remaining,
                    INSTR(remaining, '<a') + INSTR(SUBSTR(remaining, INSTR(remaining, '<a')), 'href="') + 5,
                    INSTR(SUBSTR(remaining, INSTR(remaining, '<a') + INSTR(SUBSTR(remaining, INSTR(remaining, '<a')), 'href="') + 5), '"') - 1
                ))
                WHERE INSTR(SUBSTR(remaining, INSTR(remaining, '<a') + INSTR(SUBSTR(remaining, INSTR(remaining, '<a')), 'href="') + 5), '"') > 0
            )
        END,
        CASE
            WHEN INSTR(remaining, '<a') > 0
            THEN SUBSTR(remaining, INSTR(remaining, '<a') + 2)
        END,
        iteration + 1
    FROM html_links
    WHERE remaining IS NOT NULL
      AND INSTR(remaining, '<a') > 0
      AND iteration < 50
),
-- Aggregate all URLs per record (UNION removes duplicates automatically)
aggregated_images AS (
    SELECT
        record_id,
        content,
        GROUP_CONCAT(url, CHAR(10)) as all_attachment_urls,
        COUNT(*) as attachment_count
    FROM (
        SELECT record_id, content, url FROM markdown_images WHERE url IS NOT NULL
        UNION
        SELECT record_id, content, url FROM html_images WHERE url IS NOT NULL
        UNION
        SELECT record_id, content, url FROM markdown_links WHERE url IS NOT NULL
        UNION
        SELECT record_id, content, url FROM plain_urls WHERE url IS NOT NULL
        UNION
        SELECT record_id, content, url FROM html_links WHERE url IS NOT NULL
    )
    GROUP BY record_id, content
),
extracted_urls AS (
    SELECT
        record_id,
        content,
        all_attachment_urls,
        attachment_count,
        -- First attachment URL
        CASE
            WHEN all_attachment_urls IS NOT NULL AND INSTR(all_attachment_urls, CHAR(10)) > 0
            THEN SUBSTR(all_attachment_urls, 1, INSTR(all_attachment_urls, CHAR(10)) - 1)
            ELSE all_attachment_urls
        END as first_attachment_url
    FROM aggregated_images
)
SELECT
    record_id,
    content,
    -- First attachment URL
    first_attachment_url,
    -- All attachment URLs (newline-separated)
    all_attachment_urls,
    -- Total attachment count
    attachment_count,
    -- Has attachments flag
    1 as has_attachments,
    -- Detect attachment type based on URL patterns
    CASE
        WHEN all_attachment_urls LIKE '%user-attachments/assets/%' THEN 'github-asset'
        WHEN all_attachment_urls LIKE '%user-images.githubusercontent.com/%' THEN 'github-image'
        WHEN all_attachment_urls LIKE '%github.com/%/files/%' THEN 'github-file'
        WHEN all_attachment_urls LIKE '%private-user-images.githubusercontent.com/%' THEN 'github-private-image'
        WHEN all_attachment_urls LIKE '%gitlab.com/%/uploads/%' THEN 'gitlab-upload'
        WHEN all_attachment_urls LIKE '%secure.gravatar.com/avatar/%' THEN 'gravatar'
        WHEN all_attachment_urls LIKE '%.atlassian.net/%' THEN 'jira-attachment'
        WHEN content LIKE '%<img%' THEN 'html-image'
        WHEN content LIKE '%![%](%' THEN 'markdown-image'
    END as attachment_type
FROM extracted_urls"#,
            attachments_view = attachments_view_name,
            source_view = source_view_name,
            content_field = content_field_name
        );

        Ok(view_sql)
    }

    fn generate_json_attachments_view_sql(
        &self,
        attachments_view_name: &str,
        source_view_name: &str,
        attachment_field_name: &str,
    ) -> anyhow::Result<String> {
        // Generate SQL view that extracts attachments from JSON array fields (Jira, etc.)
        // Uses json_each to parse array and extract URL fields
        let view_sql = format!(
            r#"CREATE VIEW {attachments_view} AS
SELECT
    s.id as record_id,
    s.{attachment_field} as attachment_json,
    json_extract(att.value, '$.content') as content_url,
    json_extract(att.value, '$.thumbnail') as thumbnail_url,
    json_extract(att.value, '$.filename') as filename,
    json_extract(att.value, '$.mimeType') as mime_type,
    json_extract(att.value, '$.size') as file_size,
    json_extract(att.value, '$.id') as attachment_id,
    CASE
        WHEN json_extract(att.value, '$.content') LIKE '%atlassian.net%' THEN 'jira-attachment'
        WHEN json_extract(att.value, '$.mimeType') LIKE 'image/%' THEN 'image'
        WHEN json_extract(att.value, '$.mimeType') LIKE 'video/%' THEN 'video'
        WHEN json_extract(att.value, '$.mimeType') LIKE 'application/pdf' THEN 'pdf'
        WHEN json_extract(att.value, '$.mimeType') LIKE 'application/%' THEN 'document'
        ELSE 'file'
    END as attachment_type
FROM {source_view} s,
     json_each(s.{attachment_field}) att
WHERE s.{attachment_field} IS NOT NULL
  AND s.{attachment_field} != '[]'
  AND s.{attachment_field} != ''"#,
            attachments_view = attachments_view_name,
            source_view = source_view_name,
            attachment_field = attachment_field_name
        );

        Ok(view_sql)
    }
}