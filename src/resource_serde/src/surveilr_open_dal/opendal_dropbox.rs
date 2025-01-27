use std::{os::raw::c_int, path::Path};
use futures_util::TryStreamExt;
use generate_docs_macro_derive::generate_docs;
use opendal::{services::Dropbox, Operator, Result as OpenDalResult};
use opendal::{EntryMode, Metakey};
use rusqlite::{
    ffi,
    vtab::{
        self, eponymous_only_module, CreateVTab, IndexConstraintOp, IndexInfo, VTab, VTabCursor,
        VTabKind,
    },
    Connection, Error, Result,
};
use std::env;
use tokio::task;

use super::FileMetadata;

#[repr(C)]
struct SurveilrDropboxTable {
    base: ffi::sqlite3_vtab,
}

#[repr(C)]
struct SurveilrDropboxCursor {
    base: ffi::sqlite3_vtab_cursor,
    files: Vec<FileMetadata>,
    current_row: usize,
}

impl SurveilrDropboxCursor {
    fn new() -> Self {
        SurveilrDropboxCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            files: Vec::new(),
            current_row: 0,
        }
    }
}

unsafe impl VTabCursor for SurveilrDropboxCursor {
    fn filter(
        &mut self,
        _idx_num: c_int,
        _idx_str: Option<&str>,
        args: &vtab::Values<'_>,
    ) -> Result<()> {
        let access_token = if !args.is_empty() {
            args.get::<String>(0)?
        } else {
            env::var("DROPBOX_ACCESS_TOKEN").map_err(|_| {
                Error::ModuleError("DROPBOX_ACCESS_TOKEN environment variable not set".to_string())
            })?
        };

        let base_path = if args.len() > 1 {
            args.get::<String>(1)?
        } else {
            String::from("/")
        };

        let data = task::block_in_place(|| {
            let dropbox_builder = Dropbox::default()
                .access_token(&access_token)
                .root(&base_path);

            let operator = Operator::new(dropbox_builder)
                .map_err(|err| Error::ModuleError(err.to_string()))?
                .finish();

            tokio::runtime::Handle::current()
                .block_on(list_dropbox_objects(&operator, &base_path))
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

async fn list_dropbox_objects(operator: &Operator, path: &str) -> OpenDalResult<Vec<FileMetadata>> {
    let mut results = Vec::new();

    let mut lister = operator
        .lister_with(path)
        .metakey(
            Metakey::ContentLength
                | Metakey::ContentMd5
                | Metakey::ContentType
                | Metakey::Mode
                | Metakey::LastModified,
        )
        .await?;

    while let Some(entry) = lister.try_next().await? {
        match entry.metadata().mode() {
            EntryMode::FILE => {
                let name = Path::new(entry.path())
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let full_path = entry.path().to_string();
                let metadata = operator.stat(&full_path).await?;
                let content = operator.read(&full_path).await.ok();
                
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
                    content: content.map(|c| c.to_vec()),
                    size,
                    content_type,
                    digest,
                });
            }
            EntryMode::DIR => {
                let mut sub_lister = operator
                    .lister_with(entry.path())
                    .metakey(
                        Metakey::ContentLength
                            | Metakey::ContentMd5
                            | Metakey::ContentType
                            | Metakey::Mode
                            | Metakey::LastModified,
                    )
                    .await?;

                while let Some(sub_entry) = sub_lister.try_next().await? {
                    if sub_entry.metadata().mode() == EntryMode::FILE {
                        let name = Path::new(sub_entry.path())
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_string();
                        let full_path = sub_entry.path().to_string();
                        let metadata = operator.stat(&full_path).await?;
                        let content = operator.read(&full_path).await.ok();
                        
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
                            content: content.map(|c| c.to_vec()),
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

impl CreateVTab<'_> for SurveilrDropboxTable {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

unsafe impl VTab<'_> for SurveilrDropboxTable {
    type Aux = ();
    type Cursor = SurveilrDropboxCursor;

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
                access_token HIDDEN,
                path_filter HIDDEN
            )
        ";
        Ok((
            schema.to_owned(),
            SurveilrDropboxTable {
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
        Ok(SurveilrDropboxCursor::new())
    }
}


#[generate_docs]
/// # surveilr_udi_dal_dropbox
/// ## Description
/// Registers a virtual table module `surveilr_udi_dal_dropbox` that interacts with files from Dropbox.
/// This virtual table allows structured querying of file metadata, such as name, path, size, content, and other details,
/// for files within a specified directory.
/// The virtual table exposes the following columns:
/// - `name`: `TEXT` - The name of the file.
/// - `path`: `TEXT` - The full path of the file.
/// - `last_modified`: `TEXT` - The last modified timestamp of the file in ISO 8601 format.
/// - `content`: `BLOB` - The binary content of the file (optional).
/// - `size`: `INTEGER` - The size of the file in bytes.
/// - `content_type`: `TEXT` - The file extension.
/// - `digest`: `TEXT` - The MD5 hash of the file content (optional).
/// - `access_token`: `HIDDEN TEXT` - The Dropbox access token
/// - `path_filter`: `HIDDEN TEXT` - The path to filter results
/// ## Returns
/// `A table`
pub fn surveilr_udi_dal_dropbox(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_udi_dal_dropbox",
        eponymous_only_module::<SurveilrDropboxTable>(),
        None,
    )
}