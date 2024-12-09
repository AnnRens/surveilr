use std::ffi::c_int;

use generate_docs_macro_derive::generate_docs;
use rusqlite::{
    ffi,
    vtab::{self, eponymous_only_module, CreateVTab, IndexInfo, VTab, VTabCursor, VTabKind},
    Connection, Error, Result,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct ExtensionDoc {
    name: String,
    description: String,
    url: String,
}

#[repr(C)]
struct SurveilrExtensionDocsTable {
    base: ffi::sqlite3_vtab,
}

impl CreateVTab<'_> for SurveilrExtensionDocsTable {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

#[repr(C)]
struct SurveilrExtensionDocsCursor {
    base: ffi::sqlite3_vtab_cursor,
    docs: Vec<ExtensionDoc>,
    current_row: usize,
}

const EXTENSION_DOCS_JSON: &str = include_str!("extension_docs.json");

unsafe impl<'vtab> VTab<'vtab> for SurveilrExtensionDocsTable {
    type Aux = ();
    type Cursor = SurveilrExtensionDocsCursor;

    fn connect(
        _db: &mut vtab::VTabConnection,
        _aux: Option<&Self::Aux>,
        _args: &[&[u8]],
    ) -> Result<(String, Self)> {
        let schema = "
            CREATE TABLE x(
                name TEXT,
                description TEXT,
                url TEXT
            )
        ";
        Ok((
            schema.to_owned(),
            SurveilrExtensionDocsTable {
                base: ffi::sqlite3_vtab::default(),
            },
        ))
    }

    fn best_index(&self, info: &mut IndexInfo) -> Result<()> {
        info.set_estimated_cost(1.0);
        Ok(())
    }

    fn open(&mut self) -> Result<Self::Cursor> {
        let docs: Vec<ExtensionDoc> = serde_json::from_str(EXTENSION_DOCS_JSON)
            .map_err(|e| rusqlite::Error::ModuleError(e.to_string()))?;

        Ok(SurveilrExtensionDocsCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            current_row: 0,
            docs,
        })
    }
}

unsafe impl VTabCursor for SurveilrExtensionDocsCursor {
    fn filter(
        &mut self,
        _idx_num: c_int,
        _idx_str: Option<&str>,
        _args: &vtab::Values<'_>,
    ) -> Result<()> {
        self.current_row = 0;
        Ok(())
    }

    fn next(&mut self) -> Result<()> {
        self.current_row += 1;
        Ok(())
    }

    fn eof(&self) -> bool {
        self.current_row >= self.docs.len()
    }

    fn column(&self, ctx: &mut vtab::Context, i: c_int) -> Result<()> {
        let doc = &self.docs[self.current_row];
        let _ = match i {
            0 => ctx.set_result(&doc.name),
            1 => ctx.set_result(&doc.url),
            2 => ctx.set_result(&doc.description),
            _ => Err(Error::ModuleError("Invalid column index".to_string())),
        };

        Ok(())
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current_row as i64)
    }
}

#[generate_docs]
/// # surveilr_extension_docs
/// ## Description
/// A virtual table that provides details about surveilr SQlite Functions.
/// It reads extension details from the binary and returns them in a tabular format.
/// - `name`: `TEXT` - The name of the function.
/// - `description`: `TEXT` - A description of the function.
/// - `parameters`: `JSON` - A JSON string detailing the function's parameters.
/// - `return_type`: `TEXT` - The return type of the function.
/// - `version`: `TEXT` - The version in which the function was introduced.
/// ## Parameters
/// ## Returns
/// ## Version
/// `1.5.4`
pub fn surveilr_extension_docs(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_extension_docs",
        eponymous_only_module::<SurveilrExtensionDocsTable>(),
        None,
    )
}
