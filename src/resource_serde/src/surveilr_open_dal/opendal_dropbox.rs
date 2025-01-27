use futures_util::TryStreamExt;
use generate_docs_macro_derive::generate_docs;
use opendal::{services::Dropbox, Metakey, Operator, Result as OpenDalResult};
use rusqlite::vtab::{
    self, eponymous_only_module, CreateVTab, IndexInfo, VTab, VTabCursor, VTabKind,
};
use rusqlite::{ffi, Connection, Error, Result};
use std::env;
use tokio::task;

use super::FileMetadata;

#[repr(C)]
struct SurveilrDropboxTable {
    base: ffi::sqlite3_vtab,
}

impl CreateVTab<'_> for SurveilrDropboxTable {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

#[repr(C)]
struct SurveilrDropboxCursor {
    base: ffi::sqlite3_vtab_cursor,
    current_row: usize,
    data: Vec<FileMetadata>,
}

unsafe impl VTabCursor for SurveilrDropboxCursor {
    fn filter(
        &mut self,
        _idx_num: std::os::raw::c_int,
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

        let root = if args.len() > 1 {
            args.get::<String>(1)?
        } else {
            String::from("/") // Default to root directory
        };

        let data = task::block_in_place(|| {
            let dropbox_builder = Dropbox::default()
                .access_token(&access_token)
                .root(&root);

            let operator = Operator::new(dropbox_builder)
                .map_err(|err| Error::ModuleError(err.to_string()))?
                .finish();

            tokio::runtime::Handle::current()
                .block_on(list_dropbox_objects(&operator))
                .map_err(|err| Error::ModuleError(err.to_string()))
        })?;

        self.data = data;
        self.current_row = 0;
        Ok(())
    }

    fn next(&mut self) -> Result<()> {
        self.current_row += 1;
        Ok(())
    }

    fn eof(&self) -> bool {
        self.current_row >= self.data.len()
    }

    fn column(&self, ctx: &mut vtab::Context, i: std::os::raw::c_int) -> Result<()> {
        let row = &self.data[self.current_row];
        match i {
            0 => ctx.set_result(&row.name),
            1 => ctx.set_result(&row.path),
            2 => ctx.set_result(&(row.size as i64)),
            3 => ctx.set_result(&row.last_modified),
            4 => ctx.set_result(&row.content),
            5 => ctx.set_result(&row.content_type),
            6 => ctx.set_result(&row.digest),
            _ => Err(Error::ModuleError("Invalid column index".to_string())),
        }
    }

    fn rowid(&self) -> Result<i64> {
        Ok(self.current_row as i64)
    }
}

async fn list_dropbox_objects(operator: &Operator) -> OpenDalResult<Vec<FileMetadata>> {
    let mut results = Vec::new();

    let mut lister = operator
        .lister_with("")
        .metakey(
            Metakey::ContentLength | Metakey::LastModified | Metakey::Mode | Metakey::ContentMd5,
        )
        .await?;

    while let Some(entry) = lister.try_next().await? {
        let metadata = operator.stat(entry.path()).await?;
        let name = entry.path().to_string();
        let size = metadata.content_length();
        let last_modified = metadata.last_modified().map(|dt| dt.to_string());
        let content = operator.read(entry.path()).await.ok().map(|c| c.to_vec());
        let content_type = entry.path().split('.').last().map(|ext| ext.to_string());
        let digest = metadata.content_md5().map(hex::encode);

        results.push(FileMetadata {
            name: name.clone(),
            path: name,
            last_modified,
            content,
            size,
            content_type,
            digest,
        });
    }

    Ok(results)
}

unsafe impl<'vtab> VTab<'vtab> for SurveilrDropboxTable {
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
                size INTEGER,
                last_modified TEXT,
                content BLOB,
                content_type TEXT,
                digest TEXT,
                access_token HIDDEN,
                root HIDDEN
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
                if (7..9).contains(&constraint.column()) && constraint.is_usable() {
                    Some((i, (constraint.column() - 6)))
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
        Ok(SurveilrDropboxCursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            data: Vec::new(),
            current_row: 0,
        })
    }
}

#[generate_docs]
/// # surveilr_udi_dal_dropbox
/// ## Description
/// Registers a virtual table module `surveilr_udi_dal_dropbox` that interacts with files from Dropbox.
/// This virtual table allows structured querying of file metadata, such as name, path, size, content, and other details.
/// The virtual table exposes the following columns:
/// - `name`: `TEXT` - The name of the file
/// - `path`: `TEXT` - The full path of the file
/// - `size`: `INTEGER` - The size of the file in bytes
/// - `last_modified`: `TEXT` - The last modified timestamp
/// - `content`: `BLOB` - The binary content of the file
/// - `content_type`: `TEXT` - The file extension
/// - `digest`: `TEXT` - The MD5 hash of the file content
/// ## Parameters
/// - `access_token`: `String` (optional) - Dropbox access token or set env variable `DROPBOX_ACCESS_TOKEN`
/// - `root`: `String` (optional) - Root directory to list (defaults to "/")
/// ## Returns
/// `A table`
/// 
pub fn surveilr_udi_dal_dropbox(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_udi_dal_dropbox",
        eponymous_only_module::<SurveilrDropboxTable>(),
        None,
    )
}