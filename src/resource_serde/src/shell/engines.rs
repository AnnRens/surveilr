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
        
        // Preprocess the script content to handle CLI commands and relative paths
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
        let script_dir = if script_url.starts_with("file://") {
            // Remove file:// prefix if present
            let path_str = &script_url[7..];
            Path::new(path_str).parent().unwrap_or(Path::new("."))
        } else {
            Path::new(script_url).parent().unwrap_or(Path::new("."))
        };

        // Get current working directory for consistent path resolution
        let current_dir = std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf());

        // Process .read commands by replacing them with file contents
        let read_regex = Regex::new(r"(?m)^\s*\.read\s+([^\s]+)\s*$").unwrap();
        let mut processed_content = content.to_string();
        
        // Find all .read commands and replace them with file contents
        while let Some(captures) = read_regex.captures(&processed_content) {
            let full_match = captures.get(0).unwrap();
            let file_path = captures.get(1).unwrap().as_str();
            
            // For .read commands, prioritize current working directory (where COPY TO creates files)
            // but fall back to script directory for backward compatibility
            let resolved_path = if Path::new(file_path).is_absolute() {
                file_path.to_string()
            } else {
                let cwd_path = current_dir.join(file_path);
                if cwd_path.exists() {
                    cwd_path.to_string_lossy().to_string()
                } else {
                    script_dir.join(file_path).to_string_lossy().to_string()
                }
            };
            
            // Read the file content
            match std::fs::read_to_string(&resolved_path) {
                Ok(file_content) => {
                    // Replace the .read command with the file content
                    processed_content = processed_content.replace(
                        full_match.as_str(),
                        &format!("-- Content from: {resolved_path}\n{file_content}")
                    );
                }
                Err(err) => {
                    // Return an error for file read failures
                    return Err(format!("Cannot read file '{resolved_path}': {err}").into());
                }
            }
        }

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
