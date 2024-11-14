use std::rc::Rc;
use std::{os::raw::c_int, path::Path};

use opendal::{services::Fs, BlockingOperator, Operator, Result as OpenDalResult};
use opendal::{EntryMode, Metakey};
use rusqlite::{
    ffi,
    vtab::{
        self, eponymous_only_module, CreateVTab, IndexConstraintOp, IndexInfo, VTab, VTabCursor,
        VTabKind,
    },
    Connection, Error, Result,
};

#[repr(C)]
struct SurveilrDalFsTable {
    base: ffi::sqlite3_vtab,
    operator: Rc<Operator>,
}

#[repr(C)]
struct SurveilrDalFsCursor {
    base: ffi::sqlite3_vtab_cursor,
    files: Vec<FileMetadata>,
    current_row: usize,
    operator: Rc<Operator>,
}

#[derive(Debug)]
struct FileMetadata {
    name: String,
    path: String,
    last_modified: Option<String>,
    content: Option<Vec<u8>>,
    size: u64,
    content_type: Option<String>,
    digest: Option<String>,
}

unsafe impl VTabCursor for SurveilrDalFsCursor {
    fn filter(
        &mut self,
        _idx_num: c_int,
        _idx_str: Option<&str>,
        args: &vtab::Values<'_>,
    ) -> Result<()> {
        if args.is_empty() {
            return Err(Error::ModuleError(
                "Missing required path argument.".to_string(),
            ));
        }

        let base_path: String = args.get::<String>(0)?.to_string();
        let operator = self.files_operator()?;
        self.files =
            list_files(&operator, &base_path).map_err(|err| Error::ModuleError(err.to_string()))?;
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
            4 => ctx.set_result(&row.size),
            5 => ctx.set_result(&row.content_type),
            6 => ctx.set_result(&row.digest),
            _ => Err(Error::ModuleError("Invalid column index".to_string())),
        }
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current_row as i64)
    }
}

impl SurveilrDalFsCursor {
    fn new(operator: Rc<Operator>) -> Self {
        SurveilrDalFsCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            files: Vec::new(),
            current_row: 0,
            operator,
        }
    }

    fn files_operator(&self) -> Result<Rc<BlockingOperator>> {
        Ok(Rc::new(self.operator.blocking()))
    }
}

/// List all files under the given path, recursively for directories.
/// Returns a vector of tuples containing file details:
/// (name, path, last_modified, content (optional), size)
fn list_files(operator: &BlockingOperator, path: &str) -> OpenDalResult<Vec<FileMetadata>> {
    let mut results = Vec::new();

    let lister = operator
        .lister_with(path)
        .metakey(
            Metakey::ContentLength
                | Metakey::ContentMd5
                | Metakey::ContentType
                | Metakey::Mode
                | Metakey::LastModified,
        )
        .call()?;

    for entry in lister {
        let entry = entry?;
        match entry.metadata().mode() {
            EntryMode::FILE => {
                let name = Path::new(entry.path())
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let full_path = entry.path().to_string();
                let content = operator.read(&full_path).ok().map(|c| c.to_vec());

                let metadata = operator.stat(entry.path())?;
                let size = metadata.content_length();
                let last_modified = metadata.last_modified().map(|dt| dt.to_string());
                let content_type = Path::new(&full_path)
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.to_string());
                let digest = metadata.content_md5().map(|md5| md5.to_string());

                results.push(FileMetadata {
                    name,
                    path: full_path,
                    last_modified,
                    content,
                    size,
                    content_type,
                    digest,
                });
            }
            EntryMode::DIR => {
                let sub_path = entry.path();
                let sub_lister = operator
                    .lister_with(sub_path)
                    .metakey(
                        Metakey::ContentLength
                            | Metakey::ContentMd5
                            | Metakey::ContentType
                            | Metakey::Mode
                            | Metakey::LastModified,
                    )
                    .call()?;

                for sub_entry in sub_lister {
                    let sub_entry = sub_entry?;
                    if sub_entry.metadata().mode() == EntryMode::FILE {
                        let name = Path::new(sub_entry.path())
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();
                        let full_path = sub_entry.path().to_string();
                        let content = operator.read(&full_path).ok().map(|c| c.to_vec());

                        let metadata = operator.stat_with(sub_entry.path()).call()?;
                        let size = metadata.content_length();
                        let last_modified = metadata.last_modified().map(|dt| dt.to_string());
                        let content_type = Path::new(&full_path)
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .map(|ext| ext.to_string());
                        let digest = metadata.content_md5().map(|md5| md5.to_string());

                        results.push(FileMetadata {
                            name,
                            path: full_path,
                            last_modified,
                            content,
                            size,
                            content_type,
                            digest,
                        });
                    }
                }
            }
            EntryMode::Unknown => {
                continue;
            }
        }
    }

    Ok(results)
}

impl CreateVTab<'_> for SurveilrDalFsTable {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

unsafe impl<'vtab> VTab<'vtab> for SurveilrDalFsTable {
    type Aux = ();
    type Cursor = SurveilrDalFsCursor;

    fn connect(
        _db: &mut vtab::VTabConnection,
        _aux: Option<&Self::Aux>,
        _args: &[&[u8]],
    ) -> Result<(String, Self)> {
        let fs_builder = Fs::default().root("/");
        let operator = Operator::new(fs_builder)
            .map_err(|err| Error::UserFunctionError(Box::new(err)))?
            .finish();

        // the hidden field is what is used to denote the arg that will be passed to filter coupled with best_index
        let schema = "
            CREATE TABLE x(
                name TEXT, 
                path TEXT, 
                last_modified TEXT, 
                content BLOB, 
                size INTEGER, 
                content_type TEXT, 
                digest TEXT, 
                arg_path HIDDEN
            )
        ";
        Ok((
            schema.to_owned(),
            SurveilrDalFsTable {
                base: ffi::sqlite3_vtab::default(),
                operator: Rc::new(operator),
            },
        ))
    }

    fn best_index(&self, info: &mut IndexInfo) -> Result<()> {
        let relevant_constraints: Vec<(usize, i32)> = info
            .constraints()
            .enumerate()
            .filter_map(|(i, constraint)| {
                if constraint.column() == 7
                    && constraint.is_usable()
                    && constraint.operator() == IndexConstraintOp::SQLITE_INDEX_CONSTRAINT_EQ
                {
                    Some((i, 1))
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
        Ok(SurveilrDalFsCursor::new(Rc::clone(&self.operator)))
    }
}

pub fn load_surveilr_udi_dal_fs(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_udi_dal_fs",
        eponymous_only_module::<SurveilrDalFsTable>(),
        None,
    )
}
