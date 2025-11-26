use std::collections::HashMap;
use std::path::Path;
use anyhow::Result;

type Callback = Box<dyn Fn(&str) -> Result<String>>;

/// A processor for DuckDB CLI-style dot commands
/// Provides an extensible way to handle custom dot commands like .read, .help, etc.
pub struct DotProcessor {
    commands: HashMap<String, Callback>,
}

impl std::fmt::Debug for DotProcessor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DotProcessor")
            .field("commands", &format!("{} registered commands", self.commands.len()))
            .finish()
    }
}

impl DotProcessor {
    pub fn new() -> Self {
        Self { 
            commands: HashMap::new() 
        }
    }

    /// Register a new dot command handler
    pub fn register<F>(&mut self, name: &str, f: F)
    where
        F: Fn(&str) -> Result<String> + 'static,
    {
        self.commands.insert(name.to_string(), Box::new(f));
    }

    /// Process input text, executing any dot commands found
    /// Returns the processed SQL with dot commands replaced by their output
    pub fn process(&self, input: &str) -> Result<String> {
        let mut output = String::new();
        
        for line in input.lines() {
            if let Some(stripped) = line.strip_prefix('.') {
                // Parse `.cmd rest of line`
                let mut parts = stripped.splitn(2, ' ');
                let cmd = parts.next().unwrap_or("").trim();
                let arg = parts.next().unwrap_or("").trim();
                
                if let Some(callback) = self.commands.get(cmd) {
                    // Execute the dot command and include its output
                    let result = callback(arg)?;
                    if !result.trim().is_empty() {
                        output.push_str(&result);
                        if !result.ends_with('\n') {
                            output.push('\n');
                        }
                    }
                    continue;
                }
                
                // If command not found, leave the line as-is (will likely cause SQL error)
                output.push_str(line);
                output.push('\n');
            } else {
                // Regular SQL line
                output.push_str(line);
                output.push('\n');
            }
        }
        
        Ok(output)
    }
}

impl Default for DotProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a DotProcessor with standard DuckDB-compatible commands
pub fn create_duckdb_dot_processor() -> Result<DotProcessor> {
    let mut processor = DotProcessor::new();
    
    // Register .read command - reads and returns file content
    processor.register("read", |path_arg| {
        let current_dir = std::env::current_dir()
            .unwrap_or_else(|_| Path::new(".").to_path_buf());
        
        let resolved_path = if Path::new(path_arg).is_absolute() {
            path_arg.to_string()
        } else {
            current_dir.join(path_arg).to_string_lossy().to_string()
        };
        
        std::fs::read_to_string(&resolved_path)
            .map_err(|e| anyhow::anyhow!("Cannot read file '{}': {}", resolved_path, e))
    });
    
    // Register .help command - returns help text
    processor.register("help", |_| {
        Ok("-- DuckDB dot commands supported by surveilr:\n-- .read <filename>  - Read and execute SQL from file\n-- .help             - Show this help".to_string())
    });
    
    // Register .tables command - lists all tables from attached databases
    processor.register("tables", |_| {
        Ok(r#"SELECT table_name 
FROM duckdb_tables() 
WHERE database_name != 'system' 
ORDER BY database_name, table_name;"#.to_string())
    });
    
    // Register .schema command - shows table schema information
    processor.register("schema", |table_name| {
        if table_name.is_empty() {
            // Show all table schemas
            Ok(r#"SELECT 
    database_name || '.' || table_name as table_name,
    sql 
FROM duckdb_tables() 
WHERE database_name != 'system' AND sql IS NOT NULL
ORDER BY database_name, table_name;"#.to_string())
        } else {
            // Show specific table schema
            Ok(format!(r#"SELECT 
    column_name,
    data_type,
    column_default,
    'YES' as is_nullable
FROM duckdb_columns() 
WHERE database_name != 'system' 
    AND table_name = '{table_name}'
ORDER BY column_index;"#))
        }
    });
    
    Ok(processor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dot_processor_basic() {
        let mut processor = DotProcessor::new();
        processor.register("upper", |text| Ok(text.to_uppercase()));
        
        let input = "SELECT 1;\n.upper hello world\nSELECT 2;";
        let output = processor.process(input).unwrap();
        
        assert!(output.contains("HELLO WORLD"));
        assert!(output.contains("SELECT 1;"));
        assert!(output.contains("SELECT 2;"));
    }

    #[test]
    fn test_duckdb_dot_processor() {
        let processor = create_duckdb_dot_processor().unwrap();
        
        let input = "SELECT 1;\n.help\nSELECT 2;";
        let output = processor.process(input).unwrap();
        
        assert!(output.contains("SELECT 1;"));
        assert!(output.contains("DuckDB dot commands"));
        assert!(output.contains("SELECT 2;"));
    }
}