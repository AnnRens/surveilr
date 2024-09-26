use duckdb::{Connection, Result};

use super::script::Script;

#[derive(Debug, Clone)]
pub struct DuckdbEngine {
    conn: Arc<Connection>
}

impl DuckdbEngine {
    pub fn start() -> Result<Self> {
        let conn = Arc::new(Connection::open_in_memory()?);
        Ok(Self { conn })
    }

    pub fn process_script(&self, script: &Script) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(&script.content)
    }
}