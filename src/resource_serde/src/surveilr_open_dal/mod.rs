use rusqlite::{Connection, Result};

mod opendal_fs;
mod opendal_http;

pub fn load_opendal_functions(conn: &Connection) -> Result<()> {
    opendal_fs::load_surveilr_udi_dal_fs(conn)?;
    opendal_http::load_surveilr_udi_dal_http(conn)
}