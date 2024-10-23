use include_dir::{include_dir, Dir};
use rusqlite::{Connection, Error, LoadExtensionGuard, Result};
use std::env;
use std::fs;
use std::path::PathBuf;

static SQLEAN_EXTENSIONS_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/src/functions/extensions/sqlean");

fn save_extension_to_temp(filename: &str, data: &[u8]) -> Result<PathBuf> {
    let temp_dir = env::temp_dir();
    let temp_file_path = temp_dir.join(filename);

    if let Some(parent_dir) = temp_file_path.parent() {
        fs::create_dir_all(parent_dir).map_err(|err| Error::UserFunctionError(err.into()))?;
    }

    fs::write(&temp_file_path, data).map_err(|err| Error::UserFunctionError(err.into()))?;
    Ok(temp_file_path)
}

pub fn load_sqlean_extensions(conn: &Connection) -> Result<()> {
    let (folder_name, lib_extension) = if cfg!(target_os = "windows") {
        ("windows", ".dll")
    } else if cfg!(target_os = "macos") {
        ("macos", ".dylib")
    } else {
        ("linux", ".so")
    };

    let extensions = vec![
        "crypto", "define", "fileio", "fuzzy", "math", "regexp", "stats", "text", "unicode",
        "uuid", "vsv",
    ];

    for extension in extensions {
        let filename = format!("{}/{}{}", folder_name, extension, lib_extension);
        if let Some(file) = SQLEAN_EXTENSIONS_DIR.get_file(&filename) {
            let path = save_extension_to_temp(&filename, file.contents())?;
            println!("Saved extension to: {:?}", path);
            let _guard = unsafe { LoadExtensionGuard::new(conn)? };
            unsafe { conn.load_extension(path.to_str().unwrap(), None)? };
        }
    }

    Ok(())
}
