use std::{fs::canonicalize, rc::Rc};

use duckdb::{Connection, Result};

use super::script::Script;

#[derive(Debug, Clone)]
pub struct DuckdbEngine {
    conn: Rc<Connection>,
    rssd: String,
}

impl DuckdbEngine {
    pub fn start(rssd: &str) -> Result<Self> {
        let conn = Rc::new(Connection::open_in_memory()?);
        let rssd_path = canonicalize(rssd).unwrap();
        Ok(Self {
            conn,
            rssd: rssd_path.to_str().unwrap().to_string(),
        })
    }

    pub fn process_script(&self, script: &Script) -> Result<()> {
        let conn = &self.conn;
        let sql = format!(
            "ATTACH '{}' AS rssd (TYPE SQLITE);\nUSE rssd;\n{}",
            self.rssd, script.content
        );
        println!("{}", sql);
        conn.execute_batch(&sql)
    }
}
