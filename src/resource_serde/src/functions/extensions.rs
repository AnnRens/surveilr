use rusqlite::{Connection, LoadExtensionGuard, Result};
use std::path::Path;

pub fn load_dynamic_extensions(conn: &Connection, extns: Vec<String>) -> Result<()> {
    for extn in extns {
        if Path::new(&extn)
            .file_name()
            .map(|f| f == "html0.dll" || f == "http0.dll")
            .unwrap_or(false)
        {
            continue;
        }

        let _guard = unsafe { LoadExtensionGuard::new(conn)? };
        unsafe {
            conn.load_extension(extn.as_str(), None)?;
        }
    }

    Ok(())
}
