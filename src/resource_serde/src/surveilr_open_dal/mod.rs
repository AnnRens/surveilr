use rusqlite::{Connection, Result};
use sqlite_vtable_opendal::backends::{dropbox, gdrive, http, local_fs, postgresql, s3};

// Keep old implementations for backward compatibility if needed
// mod opendal_fs;
// mod opendal_http;
// mod opendal_s3;
// mod opendal_dropbox;
// mod opendal_postgresql;
// mod opendal_gdrive;

pub fn load_opendal_functions(conn: &Connection) -> Result<()> {
    // Register all backend virtual tables using the sqlite-vtable-opendal library

    // Note: For now, we're registering empty/placeholder backends
    // In production, these would be configured with actual credentials/paths

    // Local filesystem - using current directory as default
    local_fs::register(conn, "surveilr_udi_dal_fs", ".")?;

    // HTTP - requires endpoint to be passed via query
    http::register(conn, "surveilr_udi_dal_http", "https://example.com")?;

    // S3 - placeholder, would need actual bucket/region/credentials
    s3::register(
        conn,
        "surveilr_udi_dal_s3",
        "placeholder-bucket",
        "us-east-1",
        "",  // access_key_id - empty for IAM role
        "",  // secret_access_key - empty for IAM role
    )?;

    // Dropbox - placeholder, would need actual token
    dropbox::register(conn, "surveilr_udi_dal_dropbox", "placeholder-token", "/")?;

    // PostgreSQL - placeholder, would need actual connection string
    postgresql::register(
        conn,
        "surveilr_udi_dal_postgresql",
        "postgresql://localhost/placeholder",
        "placeholder_table",
        "key",
        "value",
    )?;

    // Google Drive - placeholder, would need actual token
    gdrive::register(conn, "surveilr_udi_dal_gdrive", "placeholder-token", "/")?;

    Ok(())
}
