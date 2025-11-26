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
        let conn = &self.conn;
        
        // Step 1: Process dot commands using DotProcessor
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
        
        println!("{sql}");
        conn.execute_batch(&sql)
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
