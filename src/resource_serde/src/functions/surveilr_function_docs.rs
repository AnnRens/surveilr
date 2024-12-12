use std::ffi::c_int;

use generate_docs_macro_derive::generate_docs;
use rusqlite::{
    ffi,
    vtab::{self, eponymous_only_module, CreateVTab, IndexInfo, VTab, VTabCursor, VTabKind},
    Connection, Error, Result,
};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct FunctionDoc {
    name: String,
    description: String,
    parameters: Vec<Parameter>,
    return_type: String,
    version: String,
}

#[derive(Deserialize, Serialize)]
struct Parameter {
    name: String,
    data_type: String,
    description: String,
}

#[repr(C)]
struct SurveilrFunctionDocsTable {
    base: ffi::sqlite3_vtab,
}

impl CreateVTab<'_> for SurveilrFunctionDocsTable {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

#[repr(C)]
struct SurveilrFunctionDocsCursor {
    base: ffi::sqlite3_vtab_cursor,
    docs: Vec<FunctionDoc>,
    current_row: usize,
}

const FUNCTION_DOCS_JSON: &str = include_str!("function_docs.json");

unsafe impl<'vtab> VTab<'vtab> for SurveilrFunctionDocsTable {
    type Aux = ();
    type Cursor = SurveilrFunctionDocsCursor;

    fn connect(
        _db: &mut vtab::VTabConnection,
        _aux: Option<&Self::Aux>,
        _args: &[&[u8]],
    ) -> Result<(String, Self)> {
        let schema = "
            CREATE TABLE x(
                name TEXT,
                description TEXT,
                parameters TEXT,
                return_type TEXT,
                version TEXT
            )
        ";
        Ok((
            schema.to_owned(),
            SurveilrFunctionDocsTable {
                base: ffi::sqlite3_vtab::default(),
            },
        ))
    }

    fn best_index(&self, info: &mut IndexInfo) -> Result<()> {
        info.set_estimated_cost(1.0);
        Ok(())
    }

    fn open(&mut self) -> Result<Self::Cursor> {
        let docs: Vec<FunctionDoc> = serde_json::from_str(FUNCTION_DOCS_JSON)
            .map_err(|e| rusqlite::Error::ModuleError(e.to_string()))?;

        Ok(SurveilrFunctionDocsCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            current_row: 0,
            docs,
        })
    }
}

unsafe impl VTabCursor for SurveilrFunctionDocsCursor {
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
            1 => ctx.set_result(&doc.description),
            2 => ctx.set_result(&serde_json::to_string(&doc.parameters).unwrap()),
            3 => ctx.set_result(&doc.return_type),
            4 => ctx.set_result(&doc.version),
            _ => Err(Error::ModuleError("Invalid column index".to_string())),
        };

        Ok(())
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current_row as i64)
    }
}

#[generate_docs]
/// # surveilr_function_docs
/// ## Description
/// A virtual table that provides details about surveilr SQlite Functions.
/// It reads function details from the `surveilr` binary and returns them in a tabular format.
/// - `name`: `TEXT` - The name of the function.
/// - `description`: `TEXT` - A description of the function.
/// - `parameters`: `JSON` - A JSON string detailing the function's parameters.
/// - `return_type`: `TEXT` - The return type of the function.
/// - `version`: `TEXT` - The version in which the function was introduced.
/// ## Parameters
/// ## Returns
/// ## Version
/// 1.5.4
pub fn surveilr_function_docs(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_function_docs",
        eponymous_only_module::<SurveilrFunctionDocsTable>(),
        None,
    )
}
