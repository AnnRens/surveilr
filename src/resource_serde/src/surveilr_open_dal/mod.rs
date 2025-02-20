use rusqlite::{Connection, Result};

mod opendal_fs;
mod opendal_http;
mod opendal_s3;
mod opendal_dropbox;
mod opendal_postgresql;
mod opendal_gdrive;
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

pub fn load_opendal_functions(conn: &Connection) -> Result<()> {
    opendal_fs::surveilr_udi_dal_fs(conn)?;
    opendal_http::load_surveilr_udi_dal_http(conn)?;
    opendal_s3::surveilr_udi_dal_s3(conn)?;
    opendal_dropbox::surveilr_udi_dal_dropbox(conn)?;
    opendal_postgresql::surveilr_udi_dal_postgresql(conn)?;
    opendal_gdrive::surveilr_udi_dal_gdrive(conn)
}
