use std::{os::raw::c_int, path::Path};
use generate_docs_macro_derive::generate_docs;
use opendal::{services::Postgresql, Operator, Result as OpenDalResult};
use tokio_postgres::NoTls;
use rusqlite::{
    ffi,
    vtab::{
        self, eponymous_only_module, CreateVTab, IndexConstraintOp, IndexInfo, VTab, VTabCursor,
        VTabKind,
    },
    Connection, Error, Result,
};
use tokio::task;

use super::FileMetadata;

#[repr(C)]
struct SurveilrPostgresTable {
    base: ffi::sqlite3_vtab,
}

#[repr(C)]
struct SurveilrPostgresCursor {
    base: ffi::sqlite3_vtab_cursor,
    files: Vec<FileMetadata>,
    current_row: usize,
}

impl SurveilrPostgresCursor {
    fn new() -> Self {
        SurveilrPostgresCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            files: Vec::new(),
            current_row: 0,
        }
    }
}

unsafe impl VTabCursor for SurveilrPostgresCursor {
    fn filter(
        &mut self,
        _idx_num: c_int,
        _idx_str: Option<&str>,
        args: &vtab::Values<'_>,
    ) -> Result<()> {
        // Get connection string from args
        let conn_string = if !args.is_empty() {
            args.get::<String>(0)?
        } else {
            return Err(Error::ModuleError("Connection string required".to_string()));
        };
    
        // Get table name from args
        let table = if args.len() > 1 {
            args.get::<String>(1)?
        } else {
            return Err(Error::ModuleError("Table name required".to_string()));
        };

    
        // Set the key field name - you can make this configurable via args too if needed
        let key_field = "key";  // or whatever your column name is
    
        let data = task::block_in_place(|| {
            let builder = Postgresql::default()
                .connection_string(&conn_string)
                .table(&table)
                .key_field(key_field)
                .value_field("value");
    
            let operator = Operator::new(builder)
                .map_err(|err| Error::ModuleError(err.to_string()))?
                .finish();
    
            tokio::runtime::Handle::current()
                .block_on(list_postgres_objects(&operator, &conn_string, &table, key_field))
                .map_err(|err| Error::ModuleError(err.to_string()))
        })?;
    
        self.files = data;
        self.current_row = 0;
        Ok(())
    }

    fn next(&mut self) -> Result<()> {
        self.current_row += 1;
        Ok(())
    }

    fn eof(&self) -> bool {
        self.current_row >= self.files.len()
    }

    fn column(&self, ctx: &mut vtab::Context, i: c_int) -> Result<()> {
        let row = &self.files[self.current_row];
        match i {
            0 => ctx.set_result(&row.name),
            1 => ctx.set_result(&row.path),
            2 => ctx.set_result(&row.last_modified),
            3 => ctx.set_result(&row.content),
            4 => ctx.set_result(&(row.size as i64)),
            5 => ctx.set_result(&row.content_type),
            6 => ctx.set_result(&row.digest),
            _ => Err(Error::ModuleError("Invalid column index".to_string())),
        }
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current_row as i64)
    }
}

async fn list_postgres_objects(operator: &Operator, conn_string: &str, table_name: &str, key_field: &str) -> OpenDalResult<Vec<FileMetadata>> {
    let mut results = Vec::new();
    
    let (client, connection) = tokio_postgres::connect(conn_string, NoTls)
        .await
        .map_err(|e| opendal::Error::new(opendal::ErrorKind::Unexpected, e.to_string()))?;
    
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("connection error: {}", e);
        }
    });
    
    // Get all records with ID converted to string
    let rows = client
        .query(&format!("SELECT {key_field}::text FROM {table_name}"), &[])
        .await
        .map_err(|e| opendal::Error::new(opendal::ErrorKind::Unexpected, e.to_string()))?;

    for row in rows {
        let key: String = row.get(0);
        if let Ok(metadata) = operator.stat(&key).await {
            let name = Path::new(&key)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            results.push(FileMetadata {
                name,
                path: key,
                last_modified: None,
                content: None,
                size: metadata.content_length(),
                content_type: None,
                digest: None,
            });
        }
    }

    Ok(results)
}

impl CreateVTab<'_> for SurveilrPostgresTable {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

unsafe impl VTab<'_> for SurveilrPostgresTable {
    type Aux = ();
    type Cursor = SurveilrPostgresCursor;

    fn connect(
        _db: &mut vtab::VTabConnection,
        _aux: Option<&Self::Aux>,
        _args: &[&[u8]],
    ) -> Result<(String, Self)> {
        let schema = "
            CREATE TABLE x(
                name TEXT,
                path TEXT,
                last_modified TEXT,
                content BLOB,
                size INTEGER,
                content_type TEXT,
                digest TEXT,
                connection_string HIDDEN,
                table_name HIDDEN
            )
        ";
        Ok((
            schema.to_owned(),
            SurveilrPostgresTable {
                base: ffi::sqlite3_vtab::default(),
            },
        ))
    }

    fn best_index(&self, info: &mut IndexInfo) -> Result<()> {
        let relevant_constraints: Vec<(usize, i32)> = info
            .constraints()
            .enumerate()
            .filter_map(|(i, constraint)| {
                if (constraint.column() == 7 || constraint.column() == 8)
                    && constraint.is_usable()
                    && constraint.operator() == IndexConstraintOp::SQLITE_INDEX_CONSTRAINT_EQ
                {
                    Some((i, if constraint.column() == 7 { 1 } else { 2 }))
                } else {
                    None
                }
            })
            .collect();

        for (index, argv_index) in relevant_constraints {
            let mut usage = info.constraint_usage(index);
            usage.set_argv_index(argv_index);
            usage.set_omit(true);
        }

        info.set_estimated_cost(1.0);
        Ok(())
    }

    fn open(&mut self) -> Result<Self::Cursor> {
        Ok(SurveilrPostgresCursor::new())
    }
}

#[generate_docs]
/// # surveilr_udi_dal_postgresql
/// ## Description
/// Registers a virtual table module `surveilr_udi_dal_postgresql` that interacts with files stored in PostgreSQL.
/// This virtual table allows structured querying of file metadata and content stored in a PostgreSQL table.
/// The virtual table exposes the following columns:
/// - `name`: `TEXT` - The name of the file
/// - `path`: `TEXT` - The full path/key of the file
/// - `last_modified`: `TEXT` - The last modified timestamp
/// - `content`: `BLOB` - The binary content of the file
/// - `size`: `INTEGER` - The size in bytes
/// - `content_type`: `TEXT` - The file extension/type
/// - `digest`: `TEXT` - The MD5 hash of the content
/// - `connection_string`: `HIDDEN TEXT` - PostgreSQL connection string
/// - `table_name`: `HIDDEN TEXT` - Table name to read from
/// ## Returns
/// `A table`
pub fn surveilr_udi_dal_postgresql(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_udi_dal_postgres",
        eponymous_only_module::<SurveilrPostgresTable>(),
        None,
    )
}