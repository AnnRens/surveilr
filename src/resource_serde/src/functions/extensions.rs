use rusqlite::{Connection, LoadExtensionGuard, Result};
use std::path::Path;
use surveilr_extensions_docs_macro::generate_extension_docs;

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
            conn.load_extension(extn.as_str(), None::<&str>)?;
        }
    }

    Ok(())
}

#[generate_extension_docs]
/// url: https://github.com/asg017/sqlite-url/tree/main
/// doc: https://raw.githubusercontent.com/asg017/sqlite-url/refs/heads/main/docs.md
/// version: 0.1.0
/// A SQLite extension for parsing and generating URLs and query strings. Based on libcurl's URL API.
pub fn sqlite_url_extensions(conn: &Connection) -> Result<()> {
    surveilr_extensions::register_sqlite_url_functions(conn)
}

#[generate_extension_docs]
/// url: https://github.com/nalgeon/sqlean/tree/main
/// doc: https://raw.githubusercontent.com/nalgeon/sqlean/refs/heads/main/README.md
/// version: 0.27.0
/// There are a lot of SQLite extensions out there, but they are incomplete, inconsistent and scattered across the internet. Sqlean brings them together, neatly packaged into domain modules, documented, tested, and built for Linux, Windows and macOS.
pub fn sqlean_extensions() {
    surveilr_extensions::initialize_sqlean_extensions();
}

#[cfg(not(windows))]
#[generate_extension_docs]
/// url: https://github.com/asg017/sqlite-lines
/// doc: https://raw.githubusercontent.com/asg017/sqlite-lines/refs/heads/main/docs.md
/// version: 0.2.2
/// sqlite-lines is a SQLite extension for reading lines from a file or blob.
pub fn sqlite_lines_extensions() {
    surveilr_extensions::initialize_sqite_lines_extensions();
}
