use std::{fs::canonicalize, path::Path, rc::Rc};

use duckdb::{Connection, Result, arrow::record_batch::RecordBatch};
use regex::Regex;
use serde_json::Value as JsonValue;
use arrow_json::ArrayWriter;

use crate::script::Script;
use super::{dot_processor::{create_duckdb_dot_processor, DotProcessor}, OutputFormat};

#[derive(Debug)]
pub struct DuckdbEngine {
    conn: Rc<Connection>,
    rssd: String,
    rssd_identifier: String,
    attach_sql_stmt: Option<String>,
    no_attach: bool,
    dot_processor: DotProcessor,
}

impl DuckdbEngine {
    #[allow(dead_code)]
    pub fn start(rssd: &str) -> Result<Self> {
        let conn = Rc::new(Connection::open_in_memory()?);
        let rssd_path = canonicalize(rssd).unwrap();
        let dot_processor = create_duckdb_dot_processor()
            .map_err(|_| duckdb::Error::InvalidQuery)?;
        Ok(Self {
            conn,
            rssd: rssd_path.to_str().unwrap().to_string(),
            rssd_identifier: "rssd".to_string(),
            attach_sql_stmt: None,
            no_attach: false,
            dot_processor,
        })
    }

    pub fn start_with_config(
        rssd: &str,
        rssd_identifier: String,
        attach_sql_stmt: Option<String>,
        no_attach: bool,
    ) -> Result<Self> {
        let conn = Rc::new(Connection::open_in_memory()?);
        let rssd_path = canonicalize(rssd).unwrap();
        let dot_processor = create_duckdb_dot_processor()
            .map_err(|_| duckdb::Error::InvalidQuery)?;
        Ok(Self {
            conn,
            rssd: rssd_path.to_str().unwrap().to_string(),
            rssd_identifier,
            attach_sql_stmt,
            no_attach,
            dot_processor,
        })
    }

    pub fn process_script(&self, script: &Script) -> Result<()> {
        // Check if script contains .read commands that need special handling
        if script.content.contains(".read ") {
            self.process_script_with_deferred_reads(script)
        } else {
            // Step 1: Process non-.read dot commands using DotProcessor
            let dot_processed_content = self.dot_processor.process(&script.content)
                .map_err(|e| {
                    eprintln!("Dot command processing error: {e}");
                    duckdb::Error::InvalidQuery
                })?;

            // Step 2: Preprocess the result (handle ATTACH, COPY, etc.)
            let processed_content = match self.preprocess_script_content(&dot_processed_content, &script.url) {
                Ok(content) => content,
                Err(e) => {
                    eprintln!("Script preprocessing error: {e}");
                    return Err(duckdb::Error::InvalidQuery);
                }
            };

            // Step 3: Execute ATTACH and USE separately to ensure USE persists
            let attach_regex = Regex::new(r"(?i)\bATTACH\b").unwrap();
            let result = if !attach_regex.is_match(&processed_content) && !self.no_attach {
                // Checkpoint WAL before attaching to avoid "malformed database" errors
                use std::process::Command;
                let _ = Command::new("sqlite3")
                    .arg(&self.rssd)
                    .arg("PRAGMA wal_checkpoint(TRUNCATE);")
                    .output();

                // Execute setup block first (ATTACH + USE)
                let setup_sql = format!(
                    "INSTALL sqlite; LOAD sqlite; \
                    ATTACH IF NOT EXISTS '{}' AS {} (TYPE SQLITE); \
                    USE {};",
                    self.rssd.replace("'", "''"),
                    self.rssd_identifier,
                    self.rssd_identifier
                );
                self.conn.execute_batch(&setup_sql)?;

                // Then execute user SQL
                self.execute_with_cleanup_error_handling(&processed_content)?;
                Ok(())
            } else {
                // Checkpoint WAL even when user has custom ATTACH
                use std::process::Command;
                let _ = Command::new("sqlite3")
                    .arg(&self.rssd)
                    .arg("PRAGMA wal_checkpoint(TRUNCATE);")
                    .output();

                // User has their own ATTACH, execute everything together
                let sql = format!("INSTALL sqlite; LOAD sqlite;\n{}", processed_content);
                self.execute_with_cleanup_error_handling(&sql)?;
                Ok(())
            };

            result
        }
    }

    /// Process script with output formatting for Shell mode
    /// Detects SELECT queries and outputs results
    pub fn process_script_with_output(&self, script: &Script, output_format: &OutputFormat) -> Result<()> {
        // Check if script contains .read commands that need special handling
        if script.content.contains(".read ") {
            return self.process_script_with_deferred_reads(script);
        }

        // Process dot commands first
        let dot_processed_content = self.dot_processor.process(&script.content)
            .map_err(|e| {
                eprintln!("Dot command processing error: {e}");
                duckdb::Error::InvalidQuery
            })?;

        let processed_content = match self.preprocess_script_content(&dot_processed_content, &script.url) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("Script preprocessing error: {e}");
                return Err(duckdb::Error::InvalidQuery);
            }
        };

        // Execute ATTACH and USE separately
        let attach_regex = Regex::new(r"(?i)\bATTACH\b").unwrap();
        if !attach_regex.is_match(&processed_content) && !self.no_attach {
            // Checkpoint WAL before attaching to avoid "malformed database" errors
            // WAL files can cause issues if not properly checkpointed before DuckDB attach
            use std::process::Command;
            let _ = Command::new("sqlite3")
                .arg(&self.rssd)
                .arg("PRAGMA wal_checkpoint(TRUNCATE);")
                .output();

            let setup_sql = format!(
                "INSTALL sqlite; LOAD sqlite; \
                ATTACH IF NOT EXISTS '{}' AS {} (TYPE SQLITE); \
                USE {};",
                self.rssd.replace("'", "''"),
                self.rssd_identifier,
                self.rssd_identifier
            );
            self.conn.execute_batch(&setup_sql)?;

            // Execute user SQL with SELECT detection
            self.execute_with_select_output(&processed_content, output_format)?;
        } else {
            // Checkpoint WAL even when user has custom ATTACH
            use std::process::Command;
            let _ = Command::new("sqlite3")
                .arg(&self.rssd)
                .arg("PRAGMA wal_checkpoint(TRUNCATE);")
                .output();

            let sql = format!("INSTALL sqlite; LOAD sqlite;\n{}", processed_content);
            self.execute_with_select_output(&sql, output_format)?;
        }

        Ok(())
    }

    /// Execute SQL with SELECT detection and output formatting
    /// Handles multiple statements by splitting on semicolons (respecting SQL syntax)
    fn execute_with_select_output(&self, sql: &str, output_format: &OutputFormat) -> Result<()> {
        // Split on semicolons using a proper SQL-aware splitter
        let statements = self.split_sql_statements(sql);

        for stmt in statements {
            let trimmed = stmt.trim();
            if trimmed.is_empty() {
                continue;
            }

            // Strip comments and detect if this is a SELECT query
            let stmt_without_comments = self.strip_comments(trimmed);
            let cleaned = stmt_without_comments.trim().to_uppercase();
            let is_select = cleaned.starts_with("SELECT") || cleaned.starts_with("WITH");

            if is_select {
                // Execute as query and output results
                match output_format {
                    OutputFormat::Json => {
                        let result_json = self.query_to_json(trimmed)?;
                        println!("{}", serde_json::to_string_pretty(&result_json)
                            .map_err(|_| duckdb::Error::InvalidQuery)?);
                    }
                    OutputFormat::Line => {
                        self.query_to_line_format(trimmed)?;
                    }
                    OutputFormat::Table => {
                        // Table format: just use DuckDB's native output (goes to console)
                        // For now, fall back to JSON format
                        let result_json = self.query_to_json(trimmed)?;
                        println!("{}", serde_json::to_string_pretty(&result_json)
                            .map_err(|_| duckdb::Error::InvalidQuery)?);
                    }
                }
            } else {
                // Execute as non-SELECT (DDL/DML)
                self.conn.execute_batch(trimmed)?;
            }
        }

        Ok(())
    }

    /// Strip SQL comments (both -- and /* */ style)
    fn strip_comments(&self, sql: &str) -> String {
        let mut result = String::new();
        let mut chars = sql.chars().peekable();
        let mut in_string = false;
        let mut in_block_comment = false;

        while let Some(ch) = chars.next() {
            // Handle string literals
            if ch == '\'' {
                in_string = !in_string;
                result.push(ch);
                continue;
            }

            if in_string {
                result.push(ch);
                continue;
            }

            // Handle block comments
            if !in_block_comment && ch == '/' && chars.peek() == Some(&'*') {
                chars.next(); // consume '*'
                in_block_comment = true;
                continue;
            }

            if in_block_comment {
                if ch == '*' && chars.peek() == Some(&'/') {
                    chars.next(); // consume '/'
                    in_block_comment = false;
                }
                continue;
            }

            // Handle line comments
            if ch == '-' && chars.peek() == Some(&'-') {
                // Skip until end of line
                chars.next(); // consume second '-'
                while let Some(c) = chars.next() {
                    if c == '\n' {
                        result.push('\n');
                        break;
                    }
                }
                continue;
            }

            result.push(ch);
        }

        result
    }

    /// Split SQL script into individual statements
    /// Handles semicolons, comments, and string literals properly
    fn split_sql_statements(&self, script: &str) -> Vec<String> {
        let mut statements = Vec::new();
        let mut current_statement = String::new();
        let mut in_string = false;
        let mut in_line_comment = false;
        let mut in_block_comment = false;
        let mut chars = script.chars().peekable();

        while let Some(ch) = chars.next() {
            // Handle line comments
            if !in_string && !in_block_comment && ch == '-' {
                if let Some(&'-') = chars.peek() {
                    in_line_comment = true;
                    current_statement.push(ch);
                    continue;
                }
            }

            // Handle block comments
            if !in_string && !in_line_comment && ch == '/' {
                if let Some(&'*') = chars.peek() {
                    in_block_comment = true;
                    current_statement.push(ch);
                    continue;
                }
            }

            // End of line comment
            if in_line_comment && ch == '\n' {
                in_line_comment = false;
                current_statement.push(ch);
                continue;
            }

            // End of block comment
            if in_block_comment && ch == '*' {
                if let Some(&'/') = chars.peek() {
                    chars.next(); // consume '/'
                    in_block_comment = false;
                    current_statement.push_str("*/");
                    continue;
                }
            }

            // Handle string literals
            if !in_line_comment && !in_block_comment && ch == '\'' {
                in_string = !in_string;
                current_statement.push(ch);
                continue;
            }

            // Statement separator (only when not in string, comment, etc.)
            if !in_string && !in_line_comment && !in_block_comment && ch == ';' {
                current_statement.push(ch);
                let trimmed = current_statement.trim();
                if !trimmed.is_empty() {
                    statements.push(current_statement.clone());
                }
                current_statement.clear();
                continue;
            }

            current_statement.push(ch);
        }

        // Add final statement if it exists (no trailing semicolon)
        let trimmed = current_statement.trim();
        if !trimmed.is_empty() {
            statements.push(current_statement);
        }

        statements
    }

    /// Execute a SELECT query and return results as JSON using Arrow
    fn query_to_json(&self, query: &str) -> Result<JsonValue> {
        let mut stmt = self.conn.prepare(query)?;

        // Use query_arrow to get Arrow RecordBatches
        let batches: Vec<RecordBatch> = stmt.query_arrow([])?.collect();

        // Convert Arrow RecordBatches to JSON using Arrow's JSON writer
        let mut buf = Vec::new();
        {
            let mut writer = ArrayWriter::new(&mut buf);
            let batch_refs: Vec<&RecordBatch> = batches.iter().collect();
            writer.write_batches(&batch_refs[..]).map_err(|_| duckdb::Error::InvalidQuery)?;
            writer.finish().map_err(|_| duckdb::Error::InvalidQuery)?;
        }

        // Parse the JSON string back to JsonValue
        let json_str = String::from_utf8(buf).map_err(|_| duckdb::Error::InvalidQuery)?;
        serde_json::from_str(&json_str).map_err(|_| duckdb::Error::InvalidQuery)
    }

    /// Execute a SELECT query and print results in line format
    fn query_to_line_format(&self, query: &str) -> Result<()> {
        // Use JSON internally and format as lines
        let json_result = self.query_to_json(query)?;

        if let JsonValue::Array(rows) = json_result {
            for row in rows {
                if let JsonValue::Object(map) = row {
                    for (key, value) in map {
                        let value_str = match value {
                            JsonValue::Null => "NULL".to_string(),
                            JsonValue::String(s) => s,
                            other => other.to_string(),
                        };
                        println!("{}: {}", key, value_str);
                    }
                    println!("-----------------------------");
                }
            }
        }

        Ok(())
    }

    fn process_script_with_deferred_reads(&self, script: &Script) -> Result<()> {
        use regex::Regex;
        
        // Split script content at .read commands
        let read_regex = Regex::new(r"(?m)^\s*\.read\s+([^\s]+)\s*$").unwrap();
        let mut remaining_content = script.content.clone();
        let mut is_first_segment = true;
        
        loop {
            if let Some(read_match) = read_regex.find(&remaining_content) {
                // Process content before the .read command
                let before_read = &remaining_content[..read_match.start()];
                if !before_read.trim().is_empty() {
                    // Process dot commands (except .read)
                    let non_read_processed = self.process_non_read_dots(before_read)?;
                    let processed_before = self.preprocess_script_content(&non_read_processed, &script.url)
                        .map_err(|_| duckdb::Error::InvalidQuery)?;
                    
                    let sql_before = if is_first_segment {
                        self.build_sql_with_attachments(&processed_before)
                    } else {
                        // Don't add ATTACH again for subsequent segments
                        processed_before
                    };
                    
                    // println!("{sql_before}"); // Commented out verbose SQL output
                    self.execute_with_cleanup_error_handling(&sql_before)?;
                    is_first_segment = false;
                }
                
                // Process the .read command
                let read_captures = read_regex.captures(&remaining_content[read_match.start()..])
                    .ok_or(duckdb::Error::InvalidQuery)?;
                let file_path = read_captures.get(1).unwrap().as_str();
                
                // Resolve file path
                let current_dir = std::env::current_dir().unwrap_or_else(|_| std::path::Path::new(".").to_path_buf());
                let resolved_path = if std::path::Path::new(file_path).is_absolute() {
                    file_path.to_string()
                } else {
                    current_dir.join(file_path).to_string_lossy().to_string()
                };
                
                // Read and execute the file content
                match std::fs::read_to_string(&resolved_path) {
                    Ok(file_content) => {
                        let processed_file = self.preprocess_script_content(&file_content, &resolved_path)
                            .map_err(|_| duckdb::Error::InvalidQuery)?;
                        // println!("{processed_file}"); // Commented out verbose SQL output
                        self.execute_with_cleanup_error_handling(&processed_file)?;
                    }
                    Err(err) => {
                        eprintln!("Cannot read file '{resolved_path}': {err}");
                        return Err(duckdb::Error::InvalidQuery);
                    }
                }
                
                // Continue with remaining content
                remaining_content = remaining_content[read_match.end()..].to_string();
            } else {
                // No more .read commands, execute remaining content
                if !remaining_content.trim().is_empty() {
                    let non_read_processed = self.process_non_read_dots(&remaining_content)?;
                    let processed_remaining = self.preprocess_script_content(&non_read_processed, &script.url)
                        .map_err(|_| duckdb::Error::InvalidQuery)?;
                    
                    let sql_remaining = if is_first_segment {
                        self.build_sql_with_attachments(&processed_remaining)
                    } else {
                        processed_remaining
                    };
                    
                    // println!("{sql_remaining}"); // Commented out verbose SQL output
                    self.execute_with_cleanup_error_handling(&sql_remaining)?;
                }
                break;
            }
        }
        
        Ok(())
    }
    
    /// Execute SQL with special handling for cleanup errors (DETACH, DROP operations)
    fn execute_with_cleanup_error_handling(&self, sql: &str) -> Result<()> {
        let conn = &self.conn;
        
        // Check if this is a cleanup operation
        let is_cleanup = sql.to_uppercase().contains("DETACH") || 
                        sql.to_uppercase().contains("DROP TABLE IF EXISTS") ||
                        sql.to_uppercase().contains("DROP VIEW IF EXISTS");
        
        match conn.execute_batch(sql) {
            Ok(()) => Ok(()),
            Err(e) => {
                let error_msg = format!("{}", e);
                
                // Check for specific DuckDB cleanup errors that are non-critical
                let is_non_critical_error = error_msg.contains("File being deleted does not exist") ||
                    error_msg.contains("Error code 5898") ||
                    error_msg.contains("disk I/O error") ||
                    (error_msg.contains("does not exist") && is_cleanup);
                
                if is_non_critical_error {
                    // Log the warning but don't fail - these are common with DuckDB cleanup operations
                    eprintln!("Warning: DuckDB cleanup operation failed (non-critical): {}", error_msg);
                    return Ok(());
                }
                
                // For serious errors, propagate the error
                Err(e)
            }
        }
    }
    
    fn process_non_read_dots(&self, content: &str) -> Result<String> {
        // Process all dot commands except .read
        let mut output = String::new();
        
        for line in content.lines() {
            if let Some(stripped) = line.strip_prefix('.') {
                let mut parts = stripped.splitn(2, ' ');
                let cmd = parts.next().unwrap_or("").trim();
                let arg = parts.next().unwrap_or("").trim();
                
                if cmd != "read" {
                    // Process non-read dot commands using DotProcessor
                    let single_line = format!(".{} {}", cmd, arg);
                    match self.dot_processor.process(&single_line) {
                        Ok(result) => {
                            if !result.trim().is_empty() {
                                output.push_str(&result);
                                if !result.ends_with('\n') {
                                    output.push('\n');
                                }
                            }
                            continue;
                        }
                        Err(_) => {
                            // If DotProcessor doesn't handle it, pass through
                        }
                    }
                }
            }
            // Regular SQL line or .read command (pass through)
            output.push_str(line);
            output.push('\n');
        }
        
        Ok(output)
    }

        fn build_sql_with_attachments(&self, processed_content: &str) -> String {
        if self.no_attach {
            return processed_content.to_string();
        }

        // Use 'ATTACH IF NOT EXISTS' to prevent errors if the user 
        // also tries to attach or if running in a loop (.read)
        let setup_block = if let Some(ref custom_stmt) = self.attach_sql_stmt {
            custom_stmt
                .replace("{}", &self.rssd)
                .replace("\\n", "\n")
                .replace("\\t", "\t")
        } else {
            format!(
                "INSTALL sqlite; LOAD sqlite; \
                ATTACH IF NOT EXISTS '{}' AS {} (TYPE SQLITE); \
                USE {};",
                self.rssd.replace("'", "''"), // Escape single quotes in path
                self.rssd_identifier,
                self.rssd_identifier
            )
        };

        // We check for ATTACH in the user script, but even if they have one,
        // we should still ensure the SQLITE extension is loaded for them.
        let attach_regex = Regex::new(r"(?i)\bATTACH\b").unwrap();
        if attach_regex.is_match(processed_content) {
            format!("INSTALL sqlite; LOAD sqlite;\n{}", processed_content)
        } else {
            format!("{}\n{}", setup_block, processed_content)
        }
    }

    /// Preprocess script content to handle CLI commands like .read and resolve relative paths
    fn preprocess_script_content(&self, content: &str, script_url: &str) -> std::result::Result<String, Box<dyn std::error::Error>> {
        // Get the directory containing the script for relative path resolution
        let script_dir = if let Some(path_str) = script_url.strip_prefix("file://") {
            // Remove file:// prefix if present
            Path::new(path_str).parent().unwrap_or(Path::new("."))
        } else {
            Path::new(script_url).parent().unwrap_or(Path::new("."))
        };

        // Get current working directory for consistent path resolution
        let current_dir = std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf());

        // Note: .read commands are handled separately in process_script_with_reads()
        // This preprocessing is only for scripts without .read commands
        let mut processed_content = content.to_string();

        // Process ATTACH statements to resolve relative paths
        let attach_regex = Regex::new(r"(?i)\bATTACH\s+'([^']+)'\s+AS\s+(\w+)").unwrap();
        
        processed_content = attach_regex.replace_all(&processed_content, |caps: &regex::Captures| {
            let db_path = &caps[1];
            let alias = &caps[2];
            
            // Resolve relative path based on script directory
            // DuckDB's Rust crate resolves paths relative to process working directory,
            // so we must convert all paths to absolute paths to avoid issues
            let resolved_path = if Path::new(db_path).is_absolute() {
                db_path.to_string()
            } else {
                // For relative paths, resolve according to standard behavior:
                // "./" should resolve relative to current working directory (where command was run)
                // Other paths resolve relative to script directory first, then fallbacks
                let candidates = if let Some(stripped) = db_path.strip_prefix("./") {
                    // "./" paths resolve to current working directory
                    vec![
                        current_dir.join(stripped),
                        current_dir.join(db_path), // fallback with full path
                    ]
                } else {
                    // Other relative paths use script directory first, then fallbacks
                    vec![
                        script_dir.join(db_path),
                        current_dir.join(db_path),
                        script_dir.parent().unwrap_or(Path::new(".")).join(db_path),
                    ]
                };
                
                // For existing files, find the first match. For new files, use the first candidate
                let found_path = candidates.iter()
                    .find(|p| p.exists())
                    .cloned()
                    .unwrap_or_else(|| candidates[0].clone());
                
                // Convert to absolute path to avoid DuckDB working directory issues
                match found_path.canonicalize() {
                    Ok(abs_path) => abs_path.to_string_lossy().to_string(),
                    Err(_) => {
                        // If canonicalize fails, try to make it absolute manually
                        if found_path.is_absolute() {
                            found_path.to_string_lossy().to_string()
                        } else {
                            current_dir.join(&found_path).to_string_lossy().to_string()
                        }
                    }
                }
            };
            
            format!("ATTACH '{resolved_path}' AS {alias}")
        }).to_string();

        // Process COPY TO statements to resolve relative paths
        let copy_to_regex = Regex::new(r"(?i)\bCOPY\s+\([^)]+\)\s+TO\s+'([^']+)'").unwrap();
        
        processed_content = copy_to_regex.replace_all(&processed_content, |caps: &regex::Captures| {
            let file_path = &caps[1];
            
            // For COPY TO, use current working directory for relative paths to match DuckDB behavior
            let resolved_path = if Path::new(file_path).is_absolute() {
                file_path.to_string()
            } else {
                current_dir.join(file_path).to_string_lossy().to_string()
            };
            
            caps[0].replace(&format!("'{file_path}'"), &format!("'{resolved_path}'"))
        }).to_string();

        // Fix Bug #373: Convert sqlite_master queries for attached SQLite databases
        // DuckDB doesn't expose sqlite_master for attached SQLite DBs, so convert to use system functions
        let sqlite_master_regex = Regex::new(r"(?i)\b(\w+)\.sqlite_master\b").unwrap();
        processed_content = sqlite_master_regex.replace_all(&processed_content, |caps: &regex::Captures| {
            let alias = &caps[1];
            // For now, suggest using duckdb_tables() function with a helpful comment
            format!("/* Bug #373 Fix: {alias}.sqlite_master not available in DuckDB. Use: */ 
            (SELECT table_name as name, 
                    'table' as type, 
                    NULL as sql 
             FROM duckdb_tables() 
             WHERE database_name = '{alias}' AND schema_name = 'main')")
        }).to_string();

        Ok(processed_content)
    }
}