use std::cell::RefCell;
use std::os::raw::c_int;
use std::rc::Rc;

use rusqlite::{
    ffi, params,
    vtab::{self, eponymous_only_module, VTab, VTabCursor},
    Connection, Error, Result,
};

/// An instance of the Table statistics virtual table
#[repr(C)]
struct PhysicalStatTable {
    /// Base class. Must be first
    base: ffi::sqlite3_vtab,
    conn: Rc<RefCell<Connection>>,
}

/// Register the "console_information_schema_table_physical" module.
pub fn load_module(conn: &Connection) -> Result<()> {
    let aux: Option<()> = None;
    conn.create_module(
        "surveilr_info_schema_table_physical_stat",
        eponymous_only_module::<PhysicalStatTable>(),
        aux,
    )
}

/// A cursor for the Table statistics virtual table
#[repr(C)]
struct PhysicalStatCursor {
    /// Base class. Must be first
    base: ffi::sqlite3_vtab_cursor,
    conn: Rc<RefCell<Connection>>,
    rows: Vec<(
        String,
        i64,
        i64,
        i64,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        f64,
        f64,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
    )>,
    current_row: usize,
}

unsafe impl VTabCursor for PhysicalStatCursor {
    fn filter(
        &mut self,
        _idx_num: c_int,
        _idx_str: Option<&str>,
        _args: &vtab::Values<'_>,
    ) -> Result<()> {
        self.current_row = 0;
        self.populate_rows()
    }

    fn next(&mut self) -> Result<()> {
        self.current_row += 1;
        Ok(())
    }

    fn eof(&self) -> bool {
        self.current_row >= self.rows.len()
    }

    fn column(&self, ctx: &mut vtab::Context, i: c_int) -> Result<()> {
        let row = &self.rows[self.current_row];
        match i {
            0 => ctx.set_result(&row.0),
            1 => ctx.set_result(&row.1),
            2 => ctx.set_result(&row.2),
            3 => ctx.set_result(&row.3),
            4 => ctx.set_result(&row.4),
            5 => ctx.set_result(&row.5),
            6 => ctx.set_result(&row.6),
            7 => ctx.set_result(&row.7),
            8 => ctx.set_result(&row.8),
            9 => ctx.set_result(&row.9),
            10 => ctx.set_result(&row.10),
            11 => ctx.set_result(&row.11),
            12 => ctx.set_result(&row.12),
            13 => ctx.set_result(&row.13),
            14 => ctx.set_result(&row.14),
            15 => ctx.set_result(&row.15),
            16 => ctx.set_result(&row.16),
            17 => ctx.set_result(&row.17),
            18 => ctx.set_result(&row.18),
            19 => ctx.set_result(&row.19),
            20 => ctx.set_result(&row.20),
            21 => ctx.set_result(&row.21),
            22 => ctx.set_result(&row.22),
            23 => ctx.set_result(&row.23),
            _ => Err(Error::ModuleError("Invalid column index".to_string())),
        }
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current_row as i64)
    }
}

impl PhysicalStatCursor {
    fn new(conn: Rc<RefCell<Connection>>) -> Result<Self> {
        Ok(PhysicalStatCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            conn,
            rows: Vec::new(),
            current_row: 0,
        })
    }

    fn populate_rows(&mut self) -> Result<()> {
        let conn = self.conn.borrow();
        let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type='table';")?;
        let tables = stmt.query_map(params![], |row| row.get(0))?;
        let mut rows = Vec::new();

        for table in tables {
            let table_name: String = table?;

            let total_rows: i64 =
                conn.query_row(&format!("SELECT COUNT(*) FROM {}", table_name), [], |row| {
                    row.get(0)
                })?;

            let page_count: i32 = conn.query_row("PRAGMA page_count", [], |row| row.get(0))?;

            let page_size: i64 = conn.query_row("PRAGMA page_size", [], |row| row.get(0))?;

            let size_bytes = page_count as i64 * page_size;

            let total_columns: i64 = conn.query_row(
                &format!("SELECT COUNT(*) FROM pragma_table_info('{}')", table_name),
                [],
                |row| row.get(0),
            )?;

            let freelist_count: i32 =
                conn.query_row("PRAGMA freelist_count", [], |row| row.get(0))?;

            let used_pages = page_count - freelist_count;

            let payload_bytes: i32 = conn.query_row(
                &format!(
                    "SELECT SUM(pgsize) FROM dbstat WHERE name = '{}'",
                    table_name
                ),
                [],
                |row| row.get(0),
            )?;

            let metadata_bytes: i32 = size_bytes as i32 - payload_bytes;

            let unused_bytes: i32 = conn.query_row(
                &format!(
                    "SELECT SUM(unused) FROM dbstat WHERE name = '{}'",
                    table_name
                ),
                [],
                |row| row.get(0),
            )?;

            // TODO: get actual depth
            let btree_depth: i32 = 1;

            let avg_payload_per_entry: f64 = if total_rows > 0 {
                payload_bytes as f64 / total_rows as f64
            } else {
                0.0
            };

            let avg_unused_bytes_per_entry: f64 = if total_rows > 0 {
                unused_bytes as f64 / total_rows as f64
            } else {
                0.0
            };

            let non_sequential_pages: i32 = conn.query_row(
                &format!("SELECT COUNT(*) FROM (SELECT DISTINCT pageno FROM dbstat WHERE name = '{}' ORDER BY pageno)", table_name),
                [],
                |row| row.get::<_, i32>(0),
            )? - page_count;

            let autovacuum_pages: i32 =
                conn.query_row("PRAGMA auto_vacuum", [], |row| row.get(0))?;

            let num_indices: i32 = conn.query_row(
                &format!(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND tbl_name='{}';",
                    table_name
                ),
                [],
                |row| row.get(0),
            )?;

            let num_defined_indices: i32 = conn.query_row(
                &format!("SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND tbl_name='{}' AND sql NOT LIKE '%AUTOINDEX%';", table_name),
                [],
                |row| row.get(0),
            )?;

            let num_implied_indices = num_indices - num_defined_indices;

            let overflow_entries: i32 = conn.query_row(
                &format!(
                    "SELECT COUNT(*) FROM dbstat WHERE name = '{}' AND pgsize > ?1",
                    table_name
                ),
                rusqlite::params![page_size],
                |row| row.get(0),
            )?;

            let primary_pages_used: i32 = conn.query_row(
                &format!(
                    "SELECT COUNT(*) FROM dbstat WHERE name = '{}' AND pagetype = 'table'",
                    table_name
                ),
                [],
                |row| row.get(0),
            )?;

            let overflow_pages_used: i32 = conn.query_row(
                &format!(
                    "SELECT COUNT(*) FROM dbstat WHERE name = '{}' AND pagetype = 'overflow'",
                    table_name
                ),
                [],
                |row| row.get(0),
            )?;

            let unused_bytes_index_pages: i32 = conn.query_row(
                &format!("SELECT COALESCE(SUM(unused), 0) FROM dbstat WHERE name = '{}' AND pagetype = 'index leaf'", table_name),
                [],
                |row| row.get(0),
            )?;

            let unused_bytes_primary_pages: i32 = conn.query_row(
                &format!("SELECT COALESCE(SUM(unused), 0) FROM dbstat WHERE name = '{}' AND pagetype = 'table leaf'", table_name),
                [],
                |row| row.get(0),
            )?;

            let unused_bytes_overflow_pages: i32 = conn.query_row(
                &format!("SELECT COALESCE(SUM(unused), 0) FROM dbstat WHERE name = '{}' AND pagetype = 'overflow'", table_name),
                [],
                |row| row.get(0),
            )?;

            rows.push((
                table_name,
                size_bytes,
                total_rows,
                total_columns,
                page_count,
                used_pages,
                freelist_count,
                payload_bytes,
                metadata_bytes,
                unused_bytes,
                btree_depth,
                avg_payload_per_entry,
                avg_unused_bytes_per_entry,
                non_sequential_pages,
                autovacuum_pages,
                num_indices,
                num_defined_indices,
                num_implied_indices,
                overflow_entries,
                primary_pages_used,
                overflow_pages_used,
                unused_bytes_index_pages,
                unused_bytes_primary_pages,
                unused_bytes_overflow_pages,
            ));
        }

        self.rows = rows;
        Ok(())
    }
}

unsafe impl<'vtab> VTab<'vtab> for PhysicalStatTable {
    type Aux = ();
    type Cursor = PhysicalStatCursor;

    fn connect(
        db: &mut vtab::VTabConnection,
        _aux: Option<&Self::Aux>,
        _args: &[&[u8]],
    ) -> Result<(String, Self)> {
        let schema = "CREATE TABLE x(
            table_name TEXT,
            size_bytes INTEGER,
            total_rows INTEGER,
            total_columns INTEGER,
            page_count INT,
            used_pages INT,
            freelist_pages INT,
            payload_bytes INT,
            metadata_bytes INT,
            unused_bytes INT,
            btree_depth INT,
            avg_payload_per_entry REAL,
            avg_unused_bytes_per_entry REAL,
            non_sequential_pages INT,
            autovacuum_pages INT,
            num_indices INT,
            num_defined_indices INT,
            num_implied_indices INT,
            overflow_entries INT,
            primary_pages_used INT,
            overflow_pages_used INT,
            unused_bytes_index_pages INT,
            unused_bytes_primary_pages INT,
            unused_bytes_overflow_pages INT
        )";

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
        PhysicalStatCursor::new(self.conn.clone())
    }
}
