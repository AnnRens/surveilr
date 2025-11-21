use std::{fs::canonicalize, path::Path, rc::Rc};

use duckdb::{Connection, Result};
use regex::Regex;

use crate::script::Script;

#[derive(Debug, Clone)]
pub struct DuckdbEngine {
    conn: Rc<Connection>,
    rssd: String,
    rssd_identifier: String,
    attach_sql_stmt: Option<String>,
    no_attach: bool,
}

impl DuckdbEngine {
    pub fn start(rssd: &str) -> Result<Self> {
        let conn = Rc::new(Connection::open_in_memory()?);
        let rssd_path = canonicalize(rssd).unwrap();
        Ok(Self {
            conn,
            rssd: rssd_path.to_str().unwrap().to_string(),
            rssd_identifier: "rssd".to_string(),
            attach_sql_stmt: None,
            no_attach: false,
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
        Ok(Self {
            conn,
            rssd: rssd_path.to_str().unwrap().to_string(),
            rssd_identifier,
            attach_sql_stmt,
            no_attach,
        })
    }

    pub fn process_script(&self, script: &Script) -> Result<()> {
        let conn = &self.conn;
        
        // Check if script contains .read commands that need special handling
        let read_regex = Regex::new(r"(?m)^\s*\.read\s+([^\s]+)\s*$").unwrap();
        
        if read_regex.is_match(&script.content) {
            // Handle scripts with .read commands using multi-pass execution
            self.process_script_with_reads(script)
        } else {
            // Normal preprocessing for scripts without .read commands
            let processed_content = match self.preprocess_script_content(&script.content, &script.url) {
                Ok(content) => content,
                Err(e) => {
                    eprintln!("Script preprocessing error: {e}");
                    return Err(duckdb::Error::InvalidQuery);
                }
            };
            
            let sql = self.build_sql_with_attachments(&processed_content);
            
            println!("{sql}");
            conn.execute_batch(&sql)
        }
    }
    
    
    fn process_script_with_reads(&self, script: &Script) -> Result<()> {
        let conn = &self.conn;
        let current_dir = std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf());
        
        // Split the script at .read commands and execute in segments
        let read_regex = Regex::new(r"(?m)^\s*\.read\s+([^\s]+)\s*$").unwrap();
        let mut remaining_content = script.content.clone();
        
        loop {
            if let Some(read_match) = read_regex.find(&remaining_content) {
                // Execute content before the .read command
                let before_read = &remaining_content[..read_match.start()];
                if !before_read.trim().is_empty() {
                    let processed_before = self.preprocess_script_content(before_read, &script.url)
                        .map_err(|_| duckdb::Error::InvalidQuery)?;
                    let sql_before = self.build_sql_with_attachments(&processed_before);
                    conn.execute_batch(&sql_before)?;
                }
                
                // Process the .read command
                let read_captures = read_regex.captures(&remaining_content[read_match.start()..])
                    .ok_or(duckdb::Error::InvalidQuery)?;
                let file_path = read_captures.get(1).unwrap().as_str();
                
                // Resolve the file path (prioritize current working directory)
                let resolved_path = if Path::new(file_path).is_absolute() {
                    file_path.to_string()
                } else {
                    current_dir.join(file_path).to_string_lossy().to_string()
                };
                
                // Read and execute the file content
                match std::fs::read_to_string(&resolved_path) {
                    Ok(file_content) => {
                        let processed_file = self.preprocess_script_content(&file_content, &resolved_path)
                            .map_err(|_| duckdb::Error::InvalidQuery)?;
                        let sql_file = self.build_sql_with_attachments(&processed_file);
                        conn.execute_batch(&sql_file)?;
                    }
                    Err(err) => {
                        eprintln!("Cannot read file '{resolved_path}': {err}");
                        return Err(duckdb::Error::InvalidQuery);
                    }
                }
                
                // Continue with remaining content after the .read command
                remaining_content = remaining_content[read_match.end()..].to_string();
            } else {
                // No more .read commands, execute remaining content
                if !remaining_content.trim().is_empty() {
                    let processed_remaining = self.preprocess_script_content(&remaining_content, &script.url)
                        .map_err(|_| duckdb::Error::InvalidQuery)?;
                    let sql_remaining = self.build_sql_with_attachments(&processed_remaining);
                    conn.execute_batch(&sql_remaining)?;
                }
                break;
            }
        }
        
        Ok(())
    }

    fn build_sql_with_attachments(&self, processed_content: &str) -> String {
        if self.no_attach {
            // Skip attachment entirely, just run the script
            processed_content.to_string()
        } else {
            // Use custom attach statement if provided, otherwise use default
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
            let resolved_path = if Path::new(db_path).is_absolute() {
                db_path.to_string()
            } else {
                script_dir.join(db_path).to_string_lossy().to_string()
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

        Ok(processed_content)
    }
}
