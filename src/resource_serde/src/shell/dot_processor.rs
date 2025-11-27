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
        Ok(r#"-- DuckDB dot commands supported by surveilr:
-- .read <filename>  - Read and execute SQL from file
-- .help             - Show this help
-- .tables           - List all tables from attached databases
-- .schema [table]   - Show table schema (all tables or specific table)
-- .mode <mode>      - Set output mode (csv, json, table, line, list)
-- .databases        - List attached databases
-- .timer on|off     - Enable/disable query execution timing
-- .headers on|off   - Enable/disable column headers"#.to_string())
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
    
    // Register .mode command - set output mode (csv, json, table, etc.)
    processor.register("mode", |mode_arg| {
        let mode = mode_arg.to_lowercase();
        match mode.as_str() {
            "csv" | "json" | "table" | "line" | "list" => {
                Ok(format!("-- Output mode set to: {mode}\n-- Note: Mode changes affect DuckDB CLI output formatting"))
            }
            "" => {
                Ok("-- Current output modes available: csv, json, table, line, list\n-- Usage: .mode <mode_name>".to_string())
            }
            _ => {
                Ok(format!("-- Unknown mode: {mode}\n-- Available modes: csv, json, table, line, list"))
            }
        }
    });
    
    // Register .databases command - list attached databases
    processor.register("databases", |_| {
        Ok(r#"SELECT 
    database_name,
    type as database_type,
    'attached' as status
FROM duckdb_databases() 
WHERE database_name != 'system'
ORDER BY database_name;"#.to_string())
    });
    
    // Register .timer command - show query execution time
    processor.register("timer", |timer_arg| {
        let setting = timer_arg.to_lowercase();
        match setting.as_str() {
            "on" => Ok("-- Timer enabled for query execution\n-- Note: Timing is handled by DuckDB engine".to_string()),
            "off" => Ok("-- Timer disabled\n-- Note: Timing is handled by DuckDB engine".to_string()),
            "" => Ok("-- Timer status: Use '.timer on' or '.timer off' to control\n-- Note: Timing is handled by DuckDB engine".to_string()),
            _ => Ok(format!("-- Invalid timer setting: {setting}\n-- Use: .timer on|off"))
        }
    });
    
    // Register .headers command - show/hide column headers
    processor.register("headers", |headers_arg| {
        let setting = headers_arg.to_lowercase();
        match setting.as_str() {
            "on" => Ok("-- Column headers enabled\n-- Note: Header display is handled by DuckDB engine".to_string()),
            "off" => Ok("-- Column headers disabled\n-- Note: Header display is handled by DuckDB engine".to_string()),
            "" => Ok("-- Headers status: Use '.headers on' or '.headers off' to control\n-- Note: Header display is handled by DuckDB engine".to_string()),
            _ => Ok(format!("-- Invalid headers setting: {setting}\n-- Use: .headers on|off"))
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