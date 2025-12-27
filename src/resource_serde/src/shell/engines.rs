use std::{fs::canonicalize, path::Path, rc::Rc};

use duckdb::{Connection, Result};
use regex::Regex;

use crate::script::Script;
use super::dot_processor::{create_duckdb_dot_processor, DotProcessor};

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
            
            // Step 3: Build final SQL with attachments
            let sql = self.build_sql_with_attachments(&processed_content);
            
            // println!("{sql}"); // Commented out verbose SQL output
            self.execute_with_cleanup_error_handling(&sql)
        }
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
            // Skip attachment entirely, just run the script
            processed_content.to_string()
        } else {
            // Check if the user's script already contains ATTACH statements
            let attach_regex = Regex::new(r"(?i)\bATTACH\s+'[^']+'\s+AS\s+\w+").unwrap();
            
            if attach_regex.is_match(processed_content) {
                // User script has its own ATTACH statements - don't prepend our own to avoid conflicts
                processed_content.to_string()
            } else {
                // No user ATTACH statements, use surveilr's default attachment
                let attach_stmt = if let Some(ref custom_stmt) = self.attach_sql_stmt {
                    custom_stmt.clone()
                } else {
                    // Restore original working behavior
                    format!(
                        "ATTACH '{{}}' AS {} (TYPE SQLITE);\nUSE {};",
                        self.rssd_identifier, self.rssd_identifier
                    )
                };
                
                // Replace '{}' placeholder with actual database path and process escape sequences
                let attach_with_path = attach_stmt
                    .replace("{}", &self.rssd)
                    .replace("\\n", "\n")
                    .replace("\\t", "\t");
                format!("{attach_with_path}\n{processed_content}")
            }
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