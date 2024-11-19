use include_dir::{include_dir, Dir};
use rusqlite::{Connection, Error, LoadExtensionGuard, Result};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

static EXTENSIONS_BASE_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/src/functions/extensions");

fn save_extension_to_temp(filename: &str, data: &[u8]) -> Result<PathBuf> {
    let temp_dir = env::temp_dir();
    let temp_file_path = temp_dir.join(filename);

    if let Some(parent_dir) = temp_file_path.parent() {
        fs::create_dir_all(parent_dir).map_err(|err| Error::UserFunctionError(err.into()))?;
    }

    fs::write(&temp_file_path, data).map_err(|err| Error::UserFunctionError(err.into()))?;
    Ok(temp_file_path)
}

pub fn load_all_extensions(conn: &Connection) -> Result<()> {
    let (os_folder, _lib_extension) = if cfg!(target_os = "windows") {
        ("windows", ".dll")
    } else if cfg!(target_os = "macos") {
        ("macos", ".dylib")
    } else {
        ("linux", ".so")
    };

    for dir in EXTENSIONS_BASE_DIR.dirs() {
        let extension_name = dir.path().file_name().unwrap().to_str().unwrap();
        let os_specific_path = Path::new(extension_name).join(os_folder);

        if let Some(dir) = dir.get_dir(os_specific_path.to_str().unwrap()) {
            for file in dir.files() {
                let filename = file.path().file_name().unwrap().to_str().unwrap();
                println!("filename=={filename:#?}");
                let sanitized_filename = filename.trim_end_matches(".so").to_string();
                println!("sanitized_filename=={sanitized_filename:#?}");
                let temp_path = save_extension_to_temp(&sanitized_filename, file.contents())?;
                println!("tem_path=={temp_path:#?}");
                let _guard = unsafe { LoadExtensionGuard::new(conn)? };
                unsafe { conn.load_extension(temp_path.to_str().unwrap(), None)? };
            }
        };
    }

    Ok(())
}
