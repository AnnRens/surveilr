mod eval;
use eval::register_eval_function;
use rusqlite::{Connection, Result as RusqliteResult};

pub fn declare_sqlean_functions(conn: &Connection) -> RusqliteResult<()> {
    register_eval_function(conn)?;
    Ok(())
}
