use futures_util::TryStreamExt;
use opendal::{services::S3, Metakey, Operator, Result as OpenDalResult};
use rusqlite::vtab::{
    self, eponymous_only_module, CreateVTab, IndexInfo, VTab, VTabCursor, VTabKind,
};
use rusqlite::{ffi, Connection, Error, Result};
use tokio::task;
use std::env;

use super::FileMetadata;

#[repr(C)]
struct SurveilrS3Table {
    base: ffi::sqlite3_vtab,
}

impl CreateVTab<'_> for SurveilrS3Table {
    const KIND: VTabKind = VTabKind::EponymousOnly;
}

#[repr(C)]
struct SurveilrS3Cursor {
    base: ffi::sqlite3_vtab_cursor,
    current_row: usize,
    data: Vec<FileMetadata>,
}


unsafe impl VTabCursor for SurveilrS3Cursor {
    fn filter(
        &mut self,
        _idx_num: std::os::raw::c_int,
        _idx_str: Option<&str>,
        args: &vtab::Values<'_>,
    ) -> Result<()> {
        let bucket = if !args.is_empty() {
            args.get::<String>(0)?
        } else {
            env::var("S3_BUCKET")
                .map_err(|_| Error::ModuleError("S3_BUCKET environment variable not set".to_string()))?
        };

        let endpoint = if args.len() > 1 {
            args.get::<String>(1)?
        } else {
            env::var("S3_ENDPOINT")
                .map_err(|_| Error::ModuleError("S3_ENDPOINT environment variable not set".to_string()))?
        };

        let region = if args.len() > 2 {
            args.get::<String>(2)?
        } else {
            env::var("S3_REGION")
                .map_err(|_| Error::ModuleError("S3_REGION environment variable not set".to_string()))?
        };

        let access_key_id = if args.len() > 3 {
            args.get::<String>(3)?
        } else {
            env::var("AWS_ACCESS_KEY_ID")
                .map_err(|_| Error::ModuleError("AWS_ACCESS_KEY_ID environment variable not set".to_string()))?
        };

        let secret_access_key = if args.len() > 4 {
            args.get::<String>(4)?
        } else {
            env::var("AWS_SECRET_ACCESS_KEY")
                .map_err(|_| Error::ModuleError("AWS_SECRET_ACCESS_KEY environment variable not set".to_string()))?
        };

        let data = task::block_in_place(|| {
            let s3_builder = S3::default()
                .bucket(&bucket)
                .endpoint(&endpoint)
                .region(&region)
                .access_key_id(&access_key_id)
                .secret_access_key(&secret_access_key);

            let operator = Operator::new(s3_builder)
                .map_err(|err| Error::ModuleError(err.to_string()))?
                .finish();

            tokio::runtime::Handle::current()
                .block_on(list_s3_objects(&operator))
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

async fn list_s3_objects(operator: &Operator) -> OpenDalResult<Vec<FileMetadata>> {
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

unsafe impl<'vtab> VTab<'vtab> for SurveilrS3Table {
    type Aux = ();
    type Cursor = SurveilrS3Cursor;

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
                bucket HIDDEN,
                endpoint HIDDEN,
                region HIDDEN,
                access_key_id HIDDEN,
                secret_access_key HIDDEN
            )
        ";
        Ok((
            schema.to_owned(),
            SurveilrS3Table {
                base: ffi::sqlite3_vtab::default(),
            },
        ))
    }

    fn best_index(&self, info: &mut IndexInfo) -> Result<()> {
        let relevant_constraints: Vec<(usize, i32)> = info
            .constraints()
            .enumerate()
            .filter_map(|(i, constraint)| {
                if (7..12).contains(&constraint.column()) && constraint.is_usable() {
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
        Ok(SurveilrS3Cursor {
            base: ffi::sqlite3_vtab_cursor::default(),
            data: Vec::new(),
            current_row: 0,
        })
    }
}

pub fn load_surveilr_udi_dal_s3(conn: &Connection) -> Result<()> {
    conn.create_module(
        "surveilr_udi_dal_s3",
        eponymous_only_module::<SurveilrS3Table>(),
        None,
    )
}
