use std::{fs::canonicalize, rc::Rc};

use duckdb::{Connection, Result};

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
        
        let sql = if self.no_attach {
            // Skip attachment entirely, just run the script
            script.content.clone()
        } else {
            // Use custom attach statement if provided, otherwise use default
            let attach_stmt = if let Some(ref custom_stmt) = self.attach_sql_stmt {
                custom_stmt.clone()
            } else {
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
            format!("{}\n{}", attach_with_path, script.content)
        };
        
        println!("{sql}");
        conn.execute_batch(&sql)
    }
}
