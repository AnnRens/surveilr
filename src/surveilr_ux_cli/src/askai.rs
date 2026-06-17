use anyhow::{anyhow, Result};
use rusqlite::Connection;
use serde_json::Value;
use resource_serde::cmd::{AskAiArgs, AskAiCommands, OutputFormat};

#[derive(Debug, Default)]
pub struct AskAi {}

impl AskAi {
    pub async fn execute(&self, _cli: &crate::Cli, args: &AskAiArgs) -> Result<()> {
        // Apply profile if specified
        let args = if let Some(profile_name) = self.extract_profile_from_command(&args.command) {
            self.apply_profile_to_askai_args(args, profile_name)?
        } else {
            args.clone()
        };

        match &args.command {
            AskAiCommands::Sql {
                query,
                state_db_fs_path,
                llm_endpoint,
                llm_api_key,
                llm_model,
                output,
                show_query,
                sql_only,
                limit,
                .. // ignore profile field
            } => {
                self.execute_sql_query(
                    query,
                    state_db_fs_path,
                    llm_endpoint,
                    llm_api_key,
                    llm_model,
                    output,
                    *show_query,
                    *sql_only,
                    *limit
                ).await
            }
        }
    }

    fn extract_profile_from_command<'a>(&self, cmd: &'a AskAiCommands) -> Option<&'a str> {
        match cmd {
            AskAiCommands::Sql { profile, .. } => profile.as_deref(),
        }
    }

    fn apply_profile_to_askai_args(
        &self,
        args: &AskAiArgs,
        profile_name: &str,
    ) -> Result<AskAiArgs> {
        use crate::profile::Profile;

        // Load profile
        let profile = Profile::load_profile(profile_name)?;

        // Clone args and reconstruct the enum with merged values
        let merged_command = match &args.command {
            AskAiCommands::Sql {
                profile: _,
                query,
                state_db_fs_path,
                llm_endpoint,
                llm_api_key,
                llm_model,
                output,
                show_query,
                sql_only,
                limit,
            } => {
                // Apply database path if it wasn't explicitly set
                let merged_db_path = if let Some(db_path) = &profile.state_db_fs_path {
                    if state_db_fs_path == "resource-surveillance.sqlite.db" {
                        db_path.clone()
                    } else {
                        state_db_fs_path.clone()
                    }
                } else {
                    state_db_fs_path.clone()
                };

                // Apply output format if using default "table"
                let merged_output = if let Some(output_str) = &profile.output {
                    // Check if output is still the default value
                    if matches!(output, OutputFormat::Table) {
                        Profile::parse_output_format(output_str)?
                    } else {
                        output.clone()
                    }
                } else {
                    output.clone()
                };

                AskAiCommands::Sql {
                    profile: Some(profile_name.to_string()),
                    query: query.clone(),
                    state_db_fs_path: merged_db_path,
                    llm_endpoint: llm_endpoint.clone(),
                    llm_api_key: llm_api_key.clone(),
                    llm_model: llm_model.clone(),
                    output: merged_output,
                    show_query: *show_query,
                    sql_only: *sql_only,
                    limit: *limit,
                }
            }
        };

        Ok(AskAiArgs {
            command: merged_command,
        })
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute_sql_query(
        &self,
        natural_query: &str,
        db_path: &str,
        llm_endpoint: &Option<String>,
        llm_api_key: &Option<String>,
        llm_model: &str,
        output_format: &OutputFormat,
        show_query: bool,
        sql_only: bool,
        limit: usize,
    ) -> Result<()> {
        if sql_only {
            // For SQL-only mode, just show the prompt that would be sent to LLM
            let schema_info = self.get_database_schema(db_path)?;
            let prompt = self.create_sql_generation_prompt(natural_query, &schema_info, db_path);
            
            println!("Generated Prompt for LLM:");
            println!("========================");
            println!("{}", prompt);
            return Ok(());
        }

        // 1. Generate SQL from natural language
        let sql_query = self.generate_sql_from_natural_language(
            natural_query, 
            llm_endpoint, 
            llm_api_key, 
            llm_model,
            db_path
        ).await?;

        if show_query {
            println!("Generated SQL:");
            println!("{}", sql_query);
            println!("\nExecuting query...\n");
        }

        // 2. Execute SQL against database
        let results = self.execute_sql(&sql_query, db_path, limit)?;
        
        // 3. Format and display results
        self.display_results(&results, output_format)?;

        Ok(())
    }

    async fn generate_sql_from_natural_language(
        &self,
        query: &str,
        endpoint: &Option<String>,
        api_key: &Option<String>,
        model: &str,
        db_path: &str,
    ) -> Result<String> {
        // Get database schema information
        let schema_info = self.get_database_schema(db_path)?;
        
        // Create prompt for LLM with AI context from notebook cells
        let prompt = self.create_sql_generation_prompt(query, &schema_info, db_path);
        
        // Call LLM API
        let sql = self.call_llm_api(endpoint, api_key, model, &prompt)?;
        
        Ok(sql)
    }

    fn get_database_schema(&self, db_path: &str) -> Result<String> {
        let conn = Connection::open(db_path)?;
        
        // Get table information with sample data for context
        let mut schema_info = String::new();
        
        // Get all tables
        let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")?;
        let tables: Vec<String> = stmt.query_map([], |row| {
            row.get::<_, String>(0)
        })?.collect::<Result<Vec<_>, _>>()?;

        for table in tables {
            // Skip internal SQLite tables
            if table.starts_with("sqlite_") {
                continue;
            }
            
            // Get table schema
            let mut pragma_stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
            let table_info: Vec<String> = pragma_stmt.query_map([], |row| {
                Ok(format!("{} {}", 
                    row.get::<_, String>(1)?, // column name
                    row.get::<_, String>(2)?  // column type
                ))
            })?.collect::<Result<Vec<_>, _>>()?;
            
            // Get row count for context
            let mut count_stmt = conn.prepare(&format!("SELECT COUNT(*) FROM {}", table))?;
            let row_count: i64 = count_stmt.query_row([], |row| row.get(0))?;
            
            schema_info.push_str(&format!("Table: {} ({} rows)\nColumns: {}\n\n", 
                table, row_count, table_info.join(", ")));
        }

        Ok(schema_info)
    }

    fn create_sql_generation_prompt(&self, query: &str, schema: &str, db_path: &str) -> String {
        // Get relevant AI context from notebook cells
        let ai_context = self.get_ai_context_from_notebooks(db_path, query)
            .unwrap_or_else(|_| "No additional context available.".to_string());

        format!(r#"
You are a SQL expert working with a Surveilr cybersecurity and compliance database. Convert the following natural language query to SQL.

Database Schema:
{}

Surveilr AI Context Documentation:
{}

Rules:
1. Only use tables and columns that exist in the schema above
2. Return only the SQL query, no explanation or markdown formatting
3. Use proper SQLite syntax
4. For date/time queries, use SQLite date functions like datetime('now', '-7 days')
5. Add appropriate LIMIT clauses for large result sets (default 100)
6. Use JOINs when querying related tables
7. When asked about "files", query uniform_resource table
8. When asked about "recent", "last week", etc., use appropriate date filters
9. Use LIKE operators for text searches with % wildcards
10. Use the AI context documentation above for domain-specific knowledge about Surveilr

Natural Language Query: {}

SQL Query:"#, schema, ai_context, query)
    }

    fn get_ai_context_from_notebooks(&self, db_path: &str, query: &str) -> Result<String> {
        let conn = Connection::open(db_path)?;
        
        // Determine which AI context is most relevant based on the query
        let relevant_contexts = self.determine_relevant_contexts(query);
        
        let mut contexts = Vec::new();
        
        for context_type in relevant_contexts {
            let mut stmt = conn.prepare(&format!(r#"
                SELECT cell_name, interpretable_code 
                FROM code_notebook_cell 
                WHERE notebook_kernel_id = 'AI LLM Prompt'
                AND (cell_name LIKE '%{}%' OR interpretable_code LIKE '%{}%')
                ORDER BY created_at DESC
                LIMIT 2
            "#, context_type, context_type))?;
            
            let cell_contexts: Vec<String> = stmt.query_map([], |row| {
                let cell_name: String = row.get(0)?;
                let content: String = row.get(1)?;
                
                // Extract key information from the content (first 1000 chars to avoid token limits)
                let summary = if content.len() > 1000 {
                    format!("{}...", &content[..1000])
                } else {
                    content
                };
                
                Ok(format!("## {}\n{}", cell_name, summary))
            })?.collect::<Result<Vec<_>, _>>()?;
            
            contexts.extend(cell_contexts);
        }
        
        // If no specific context found, get general schema context
        if contexts.is_empty() {
            let mut stmt = conn.prepare(r#"
                SELECT interpretable_code 
                FROM code_notebook_cell 
                WHERE notebook_kernel_id = 'AI LLM Prompt'
                AND (cell_name LIKE '%schema%' OR cell_name LIKE '%core%' OR cell_name LIKE '%overview%')
                ORDER BY created_at DESC
                LIMIT 1
            "#)?;
            
            let general_contexts: Vec<String> = stmt.query_map([], |row| {
                let content: String = row.get(0)?;
                Ok(if content.len() > 1500 {
                    format!("{}...", &content[..1500])
                } else {
                    content
                })
            })?.collect::<Result<Vec<_>, _>>()?;
            
            if let Some(general_context) = general_contexts.first() {
                contexts.push(format!("## General Surveilr Schema Context\n{}", general_context));
            }
        }
        
        if contexts.is_empty() {
            return Ok("No AI context available from notebook cells.".to_string());
        }
        
        Ok(contexts.join("\n\n"))
    }

    fn determine_relevant_contexts(&self, query: &str) -> Vec<&str> {
        let query_lower = query.to_lowercase();
        let mut contexts = Vec::new();
        
        // Map query terms to relevant AI context types
        if query_lower.contains("file") || query_lower.contains("resource") || query_lower.contains("content") {
            contexts.push("uniform_resource");
        }
        
        if query_lower.contains("ingest") || query_lower.contains("import") || query_lower.contains("discovery") {
            contexts.push("ur_ingest");
        }
        
        if query_lower.contains("device") || query_lower.contains("system") || query_lower.contains("endpoint") {
            contexts.push("device");
        }
        
        if query_lower.contains("workflow") || query_lower.contains("orchestrat") || query_lower.contains("automat") {
            contexts.push("orchestration");
        }
        
        if query_lower.contains("organization") || query_lower.contains("party") || query_lower.contains("identity") {
            contexts.push("organization");
        }
        
        if query_lower.contains("osquery") || query_lower.contains("endpoint") || query_lower.contains("monitoring") {
            contexts.push("osquery");
        }
        
        if query_lower.contains("notebook") || query_lower.contains("code") || query_lower.contains("cell") {
            contexts.push("code_notebooks");
        }
        
        // If no specific context detected, include core schema
        if contexts.is_empty() {
            contexts.push("schema");
            contexts.push("core");
        }
        
        contexts
    }

    fn call_llm_api(
        &self,
        endpoint: &Option<String>,
        api_key: &Option<String>,
        model: &str,
        prompt: &str,
    ) -> Result<String> {
        let api_key = api_key.as_ref()
            .ok_or_else(|| anyhow!("LLM API key not provided. Set SURVEILR_LLM_API_KEY environment variable."))?;
            
        let default_endpoint = "https://api.openai.com/v1/chat/completions".to_string();
        let endpoint = endpoint.as_ref().unwrap_or(&default_endpoint);

        // Log the request details (without exposing the full API key)
        let masked_key = format!("{}...{}", 
            &api_key[..std::cmp::min(7, api_key.len())], 
            if api_key.len() > 10 { &api_key[api_key.len()-4..] } else { "" }
        );
        eprintln!("LLM API Request Debug:");
        eprintln!("   Endpoint: {}", endpoint);
        eprintln!("   Model: {}", model);
        eprintln!("   API Key: {}", masked_key);
        eprintln!("   Prompt length: {} characters", prompt.len());

        let request_body = serde_json::json!({
            "model": model,
            "messages": [
                {
                    "role": "user",
                    "content": prompt
                }
            ],
            "temperature": 0.1,
            "max_tokens": 500
        });

        eprintln!("   Request body size: {} bytes", serde_json::to_string(&request_body)?.len());

        let response = ureq::post(endpoint)
            .set("Authorization", &format!("Bearer {}", api_key))
            .set("Content-Type", "application/json")
            .send_json(&request_body)
            .map_err(|e| anyhow!("Failed to send request to LLM API: {}", e))?;

        eprintln!("LLM API Response Debug:");
        eprintln!("   Status: {}", response.status());

        let status = response.status();
        if !(200..300).contains(&status) {
            // Try to get the error response body for debugging
            let error_body = response.into_string().unwrap_or_else(|_| "Could not read error response".to_string());
            eprintln!("   Error response body: {}", error_body);
            return Err(anyhow!("LLM API request failed with status: {} - Body: {}", status, error_body));
        }

        let response_text = response.into_string()
            .map_err(|e| anyhow!("Failed to read response body: {}", e))?;
        
        eprintln!("   Response body length: {} bytes", response_text.len());

        let response_json: Value = serde_json::from_str(&response_text)
            .map_err(|e| anyhow!("Failed to parse JSON response: {} - Response: {}", e, response_text))?;
        
        eprintln!("   JSON structure: {}", serde_json::to_string_pretty(&response_json).unwrap_or("Invalid JSON".to_string()));

        let sql = response_json["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| anyhow!("Invalid response structure from LLM API. Expected choices[0].message.content. Got: {}", response_json))?
            .trim()
            .to_string();

        eprintln!("Successfully extracted SQL from LLM response");

        // Clean up the SQL (remove markdown formatting if present)
        let cleaned_sql = sql
            .strip_prefix("```sql")
            .unwrap_or(&sql)
            .strip_suffix("```")
            .unwrap_or(&sql)
            .strip_prefix("```")
            .unwrap_or(&sql)
            .trim()
            .to_string();

        Ok(cleaned_sql)
    }

    fn execute_sql(&self, sql: &str, db_path: &str, limit: usize) -> Result<Vec<Vec<String>>> {
        let conn = Connection::open(db_path)?;
        
        // Add LIMIT if not present and not a DDL/DML statement
        let final_sql = if sql.to_uppercase().contains("LIMIT") 
            || sql.trim_start().to_uppercase().starts_with("CREATE")
            || sql.trim_start().to_uppercase().starts_with("INSERT")
            || sql.trim_start().to_uppercase().starts_with("UPDATE")
            || sql.trim_start().to_uppercase().starts_with("DELETE") {
            sql.to_string()
        } else {
            format!("{} LIMIT {}", sql, limit)
        };

        let mut stmt = conn.prepare(&final_sql)?;
        let column_count = stmt.column_count();
        
        // Get column names
        let mut headers = Vec::new();
        for i in 0..column_count {
            headers.push(stmt.column_name(i)?.to_string());
        }

        let mut results = vec![headers];
        
        let rows = stmt.query_map([], |row| {
            let mut row_data = Vec::new();
            for i in 0..column_count {
                let value: Result<String, _> = row.get(i);
                row_data.push(value.unwrap_or_else(|_| "NULL".to_string()));
            }
            Ok(row_data)
        })?;

        for row in rows {
            results.push(row?);
        }

        Ok(results)
    }

    fn display_results(&self, results: &[Vec<String>], format: &OutputFormat) -> Result<()> {
        if results.is_empty() {
            println!("No results found.");
            return Ok(());
        }

        match format {
            OutputFormat::Table => self.display_table(results),
            OutputFormat::Json => self.display_json(results),
            OutputFormat::Csv => self.display_csv(results),
            OutputFormat::Markdown => self.display_markdown(results),
        }
    }

    fn display_table(&self, results: &[Vec<String>]) -> Result<()> {
        use comfy_table::Table;
        let mut table = Table::new();
        
        if let Some(headers) = results.first() {
            table.set_header(headers);
        }
        
        for row in results.iter().skip(1) {
            table.add_row(row);
        }
        
        println!("{}", table);
        Ok(())
    }

    fn display_json(&self, results: &[Vec<String>]) -> Result<()> {
        if let Some(headers) = results.first() {
            let mut json_results = Vec::new();
            
            for row in results.iter().skip(1) {
                let mut row_obj = serde_json::Map::new();
                for (i, value) in row.iter().enumerate() {
                    if let Some(header) = headers.get(i) {
                        row_obj.insert(header.clone(), Value::String(value.clone()));
                    }
                }
                json_results.push(Value::Object(row_obj));
            }
            
            println!("{}", serde_json::to_string_pretty(&json_results)?);
        }
        Ok(())
    }

    fn display_csv(&self, results: &[Vec<String>]) -> Result<()> {
        for row in results {
            println!("{}", row.join(","));
        }
        Ok(())
    }

    fn display_markdown(&self, results: &[Vec<String>]) -> Result<()> {
        if let Some(headers) = results.first() {
            // Print headers
            println!("| {} |", headers.join(" | "));
            println!("| {} |", vec!["---"; headers.len()].join(" | "));
            
            // Print data rows
            for row in results.iter().skip(1) {
                println!("| {} |", row.join(" | "));
            }
        }
        Ok(())
    }
}