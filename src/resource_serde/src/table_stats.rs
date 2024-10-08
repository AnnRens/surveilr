use std::cell::RefCell;
use std::os::raw::c_int;
use std::rc::Rc;

use rusqlite::{
    ffi,
    types::Value,
    vtab::{self, eponymous_only_module, VTab, VTabCursor},
    Connection, Error, Result,
};

/// An instance of the Table statistics virtual table
#[repr(C)]
struct TableStatsTab {
    /// Base class. Must be first
    base: ffi::sqlite3_vtab,
    conn: Rc<RefCell<Connection>>,
}

/// Register the "console_information_schema_table_physical" module.
pub fn load_module(conn: &Connection) -> Result<()> {
    let aux: Option<()> = None;
    conn.create_module(
        "console_information_schema_table_physical",
        eponymous_only_module::<TableStatsTab>(),
        aux,
    )
}

/// A cursor for the Table statistics virtual table
#[repr(C)]
struct TableStatsTabCursor {
    /// Base class. Must be first
    base: ffi::sqlite3_vtab_cursor,
    conn: Rc<RefCell<Connection>>,
    table_names: Vec<String>,
    current: usize,
    table_stats: Option<(String, i64, i64, i64)>,
}

unsafe impl VTabCursor for TableStatsTabCursor {
    fn filter(
        &mut self,
        _idx_num: c_int,
        _idx_str: Option<&str>,
        _args: &vtab::Values<'_>,
    ) -> Result<()> {
        {
            let conn = self.conn.borrow();
            self.table_names = conn
                .prepare("SELECT name FROM sqlite_master WHERE type='table';")?
                .query_map([], |row| row.get(0))?
                .collect::<Result<Vec<String>, rusqlite::Error>>()?;
        }

        self.current = 0;
        self.next()
    }

    fn next(&mut self) -> Result<()> {
        let conn = self.conn.borrow();
        if self.current < self.table_names.len() {
            let table_name = &self.table_names[self.current];
            let total_rows: i64 =
                conn.query_row(&format!("SELECT COUNT(*) FROM {}", table_name), [], |row| {
                    row.get(0)
                })?;

            let page_count: i64 =
                conn.query_row(&format!("PRAGMA page_count('{}')", table_name), [], |row| {
                    row.get(0)
                })?;
            let page_size: i64 = conn.query_row("PRAGMA page_size", [], |row| row.get(0))?;
            let size_bytes = page_count * page_size;

            let total_columns: i64 = conn.query_row(
                &format!("SELECT COUNT(*) FROM pragma_table_info('{}')", table_name),
                [],
                |row| row.get(0),
            )?;

            self.table_stats = Some((table_name.clone(), size_bytes, total_rows, total_columns));
            self.current += 1;
        } else {
            self.table_stats = None;
        }
        Ok(())
    }

    fn eof(&self) -> bool {
        self.table_stats.is_none()
    }

    fn column(&self, ctx: &mut vtab::Context, i: c_int) -> Result<()> {
        if i < 0 || i as usize >= 4 {
            return Err(Error::ModuleError(format!(
                "column index out of bounds: {i}"
            )));
        }
        if self.table_stats.is_none() {
            return ctx.set_result(&Value::Null);
        }

        match (i, &self.table_stats) {
            (0, Some((name, _, _, _))) => ctx.set_result(&Value::Text(name.clone())),
            (1, Some((_, size_bytes, _, _))) => ctx.set_result(&Value::Integer(*size_bytes)),
            (2, Some((_, _, total_rows, _))) => ctx.set_result(&Value::Integer(*total_rows)),
            (3, Some((_, _, _, total_columns))) => ctx.set_result(&Value::Integer(*total_columns)),
            _ => Err(rusqlite::Error::InvalidQuery),
        }
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current as i64)
    }
}

unsafe impl<'vtab> VTab<'vtab> for TableStatsTab {
    type Aux = ();
    type Cursor = TableStatsTabCursor;

    fn connect(
        db: &mut vtab::VTabConnection,
        _aux: Option<&Self::Aux>,
        _args: &[&[u8]],
    ) -> Result<(String, Self)> {
        let schema = "CREATE TABLE x(name TEXT, size_bytes INTEGER, total_rows INTEGER, total_columns INTEGER)";
        let conn = unsafe { Connection::from_handle(db.handle()) }?;
        Ok((
            schema.to_owned(),
            Self {
                base: ffi::sqlite3_vtab::default(),
                conn: Rc::new(RefCell::new(conn)),
            },
        ))
    }

    fn best_index(&self, info: &mut vtab::IndexInfo) -> Result<()> {
        info.set_estimated_cost(1_000_000.);
        Ok(())
    }

    fn open(&mut self) -> Result<Self::Cursor> {
        Ok(TableStatsTabCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            conn: self.conn.clone(),
            table_names: Vec::new(),
            current: 0,
            table_stats: None,
        })
    }
}
