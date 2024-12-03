use ast::register_ast_functions;
use common::internal_dependencies_versions;
use generate_docs_macro_derive::generate_docs;
use std::fmt;
use rand::Rng;
use rusqlite::{
    functions::{ConnectionRef, Context, FunctionFlags},
    params,
    types::ValueRef,
    Connection, Error, Result as RusqliteResult,
};
use serde_json::json;
use sha1::{Digest, Sha1};

mod ast;
mod extensions;
pub use extensions::load_dynamic_extensions;

use crate::{
    ingest::INS_UR_INGEST_SESSION_SQL,
    persist::upserted_device,
    shell::{INS_ORCHESTRATION_SESSION_EXEC_SQL, INS_ORCHESTRATION_SESSION_LOG_SQL},
};

fn fetch_content_from_uri(url: &str) -> RusqliteResult<String> {
    let response = ureq::get(url)
        .call()
        .map_err(|err| Error::UserFunctionError(Box::new(err)))?;

    let content = response
        .into_string()
        .map_err(|err| Error::UserFunctionError(Box::new(err)))?;

    Ok(content)
}

#[generate_docs]
/// Generates a unique device ID for the system.
/// # Returns
/// - A unique device ID as a `String`.
fn surveilr_device_id(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
    let conn = unsafe { ctx.get_connection()? };
    let (device_id, _) = upserted_device(&conn, &common::DEVICE)?;
    Ok(device_id)
}

pub fn declare_functions(conn: &Connection) -> RusqliteResult<()> {
    register_ast_functions(conn)?;

    sqlite_hashes::register_hash_functions(conn)?;

    conn.create_scalar_function(
        "surveilr_device_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        surveilr_device_id
    )?;

    conn.create_scalar_function(
        "surveilr_version",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
            let surveilr_version = env!("CARGO_PKG_VERSION");
            let (mut version_str, mut version_json) = internal_dependencies_versions();
            version_json["surveilr"] = json!(surveilr_version);
            version_str.push_str(&format!("\nsurveilr: {}", surveilr_version));

            Ok(serde_json::to_string_pretty(&version_json).unwrap())
        },
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_context_session_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
            Ok(None::<String>)
        },
    )?;

    conn.create_scalar_function(
        "surveilr_ingest_session_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");

            let session_agent = json!({
                "agent": "surveilr",
                "version": env!("CARGO_PKG_VERSION")
            });

            let conn = unsafe { ctx.get_connection()? };
            let device_id: String =
                conn.query_row("SELECT surveilr_device_id()", params![], |row| row.get(0))?;

            let existing_session_id: Option<String> = conn
                .query_row(
                    "
                SELECT ur_ingest_session_id
                FROM ur_ingest_session
                WHERE device_id = ?1
                  AND session_agent = ?2
                ORDER BY ingest_started_at DESC
                LIMIT 1
                ",
                    params![device_id, session_agent.to_string()],
                    |row| row.get(0),
                )
                .ok();

            if let Some(session_id) = existing_session_id {
                return Ok(session_id);
            }

            let mut stmt = conn.prepare(INS_UR_INGEST_SESSION_SQL)?;
            let new_session_id: String = stmt.query_row(
                params![
                    device_id,
                    None::<String>,
                    None::<String>,
                    session_agent.to_string()
                ],
                |row| row.get(0),
            )?;

            Ok(new_session_id)
        },
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_nature_id",
        1,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 1, "called with unexpected number of arguments");
            let orchestration_nature: String = ctx.get(0)?;
            let conn = unsafe {
                ctx.get_connection()?
            };

            let mut stmt = conn.prepare(
                "SELECT orchestration_nature_id FROM orchestration_nature WHERE orchestration_nature_id = ?",
            )?;

            let result = stmt.query_row(params![&orchestration_nature], |row| {
                row.get::<_, String>(0)
            });

            match result {
                Ok(value) => Ok(Some(value)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )?;

    conn.create_scalar_function(
        "surveilr_ensure_orchestration_nature",
        3,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 3, "called with unexpected number of arguments");
            let id: String = ctx.get(0)?;
            let nature: String = ctx.get(1)?;

            if let Ok(precomputed_id) = ctx.get::<String>(2) {
                return Ok(Some(precomputed_id));
            }
            let conn = unsafe { ctx.get_connection()? };

            let mut stmt = conn.prepare(
                "INSERT OR IGNORE INTO orchestration_nature (orchestration_nature_id, nature) VALUES (?, ?) RETURNING orchestration_nature_id;"
            )?;
            let result = stmt.query_row(params![&id, &nature], |row| row.get::<_, String>(0));

            match result {
                Ok(value) => Ok(Some(value)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(e),
            }
        },
    )?;

    conn.create_scalar_function(
        "surveilr_get_orchestration_session_info",
        1,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 1, "called with unexpected number of arguments");
            let orchestration_session_id: String = ctx.get(0)?;

            let conn = unsafe { ctx.get_connection()? };

            let mut stmt = conn.prepare(
                "SELECT 
                    orchestration_session_id, 
                    (SELECT orchestration_session_entry_id 
                     FROM orchestration_session_entry 
                     WHERE session_id = ? 
                     LIMIT 1) AS orchestration_session_entry_id 
                 FROM orchestration_session 
                 LIMIT 1",
            )?;

            let result = stmt.query_row([&orchestration_session_id], |row| {
                let session_id: String = row.get(0)?;
                let session_entry_id: Option<String> = row.get(1)?;

                let json_result = json!({
                    "orchestration_session_id": session_id,
                    "orchestration_session_entry_id": session_entry_id.unwrap_or_default(),
                });

                Ok(json_result.to_string())
            })?;

            Ok(result)
        },
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_session_append_exec",
        5,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 7, "called with unexpected number of arguments");
            let orchestration_session_id: String = ctx.get(0)?;
            let exec_nature: String = ctx.get(1)?;
            let exec_code: u64 = ctx.get(2)?;
            let exec_status: String = ctx.get(3)?;
            let input_text: Option<String> = ctx.get(4)?;

            let conn = unsafe { ctx.get_connection()? };

            let mut stmt = conn.prepare(
                "SELECT 
                    orchestration_session_id, 
                    (SELECT orchestration_session_entry_id 
                     FROM orchestration_session_entry 
                     WHERE session_id = ? 
                     LIMIT 1) AS orchestration_session_entry_id 
                 FROM orchestration_session 
                 LIMIT 1",
            )?;

            let session_entry_id = stmt.query_row([&orchestration_session_id], |row| {
                let session_entry_id: Option<String> = row.get(1)?;
                Ok(session_entry_id)
            })?;

            let mut stmt = conn.prepare(INS_ORCHESTRATION_SESSION_EXEC_SQL)?;
            let exec_id: String = stmt.query_row(
                params![
                    exec_nature,
                    orchestration_session_id,
                    session_entry_id,
                    exec_code,
                    None::<String>,
                    None::<String>,
                    exec_code,
                    exec_status,
                    input_text,
                    None::<String>,
                    None::<String>,
                    None::<String>,
                    None::<String>,
                    &None::<String>
                ],
                |row| row.get(0),
            )?;

            Ok(exec_id)
        },
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_session_append_log",
        2,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 2, "called with unexpected number of arguments");

            let category: String = ctx.get(0)?;
            let content: String = ctx.get(1)?;

            let conn = unsafe { ctx.get_connection()? };

            let mut stmt = conn.prepare(INS_ORCHESTRATION_SESSION_LOG_SQL)?;
            let log_id: String = stmt.query_row(
                params![
                    category,
                    None::<String>,
                    content,
                    None::<String>,
                    None::<String>
                ],
                |row| row.get(0),
            )?;

            Ok(log_id)
        },
    )?;

    conn.create_scalar_function(
        "surveilr_assert_tabular_object",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            let name = ctx.get::<String>(0)?;

            let conn = unsafe { ctx.get_connection()? };
            let exists = surveilr_assert_tabular_object(&conn, &name)?;
            if exists {
                Ok(true)
            } else {
                println!("Table or view '{}' does not exist", name);
                Ok(false)
            }
        },
    )?;

    conn.create_scalar_function(
        "surveilr_assert_tabular_column",
        2,
        rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            let name = ctx.get::<String>(0)?;
            let columns: Vec<String> = ctx.get::<String>(1)?.split(',').map(String::from).collect();
            let conn = unsafe { ctx.get_connection()? };
            let exists = surveilr_assert_tabular_column(&conn, &name, &columns)?;
            if exists {
                Ok(true)
            } else {
                println!(
                    "Table or view '{}' does not have all the specified columns",
                    name
                );
                Ok(false)
            }
        },
    )?;

    conn.create_scalar_function("anonymize_name", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let pseudonym: String = rand::thread_rng()
            .sample_iter(&rand::distributions::Alphanumeric)
            .take(10)
            .map(char::from)
            .collect();
        Ok(pseudonym)
    })?;

    conn.create_scalar_function("mask", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };
        Ok(String::from("*********"))
    })?;

    conn.create_scalar_function("generalize_age", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<i32>(0)?;
        let generalized = match input {
            0..=18 => "0-18".to_string(),
            19..=35 => "19-35".to_string(),
            36..=50 => "36-50".to_string(),
            _ => "51+".to_string(),
        };
        Ok(generalized)
    })?;

    conn.create_scalar_function("anonymize_email", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let parts: Vec<&str> = input.split('@').collect();
        let pseudonym: String = rand::thread_rng()
            .sample_iter(&rand::distributions::Alphanumeric)
            .take(5)
            .map(char::from)
            .collect();
        Ok(format!("{}@{}", pseudonym, parts[1]))
    })?;

    conn.create_scalar_function("mask_financial", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let masked = format!("**** **** **** {}", &input[input.len() - 4..]);
        Ok(masked)
    })?;

    conn.create_scalar_function("anonymize_date", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let parts: Vec<&str> = input.split('-').collect();
        let day: i32 = parts[2].parse().unwrap_or(1) + rand::thread_rng().gen_range(-5..=5);
        let day = day.clamp(1, 28); // Keep day in range 1-28 to avoid invalid dates
        Ok(format!("{}-{}-{:02}", parts[0], parts[1], day))
    })?;

    conn.create_scalar_function("mask_phone", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let masked = format!("{}-***-****", &input[..3]);
        Ok(masked)
    })?;

    conn.create_scalar_function("mask_dob", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let year: String = input.split('-').next().unwrap_or("").to_string();
        Ok(format!("{}-**-**", year))
    })?;

    conn.create_scalar_function("mask_address", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let masked = format!(
            "{}***, {}***",
            &input[..3],
            &input.split_whitespace().last().unwrap_or("")
        );
        Ok(masked)
    })?;

    conn.create_scalar_function("hash", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let mut hasher = Sha1::new();
        hasher.update(input);
        let result = hasher.finalize();
        Ok(hex::encode(result))
    })?;

    conn.create_scalar_function(
        "surveilr_ensure_function",
        -1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_ensure_function,
    )?;

    conn.create_scalar_function(
        "surveilr_ensure_extension",
        -1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_ensure_extension,
    )?;

    Ok(())
}

#[derive(Debug)]
struct UserFunctionError(String);

impl fmt::Display for UserFunctionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for UserFunctionError {}

/// Checks if specific SQLite functions are registered and returns error messages if not found.
/// # Parameters
/// - `func`: Name of the first function to check.
/// - `msg`: Message to return if the first function is not found.
/// - `func2`: (Optional) Name of the second function to check.
/// - `msg2`: (Optional) Message to return if the second function is not found.
/// # Returns
/// - `Ok(true)` if all functions are present.
/// - `Err` if any function is missing with the provided message.
fn surveilr_ensure_function(ctx: &Context) -> RusqliteResult<bool> {
    assert!(
        ctx.len() == 2 || ctx.len() == 4,
        "Expected 2 or 4 arguments, got {}",
        ctx.len()
    );

    let conn = unsafe { ctx.get_connection()? };

    fn check_function(conn: &ConnectionRef, func_name: &str) -> bool {
        let query = "SELECT COUNT(*) FROM pragma_function_list WHERE name = ?1";
        conn.query_row(query, [func_name], |row| row.get::<_, i32>(0))
            .unwrap_or(0)
            > 0
    }

    let func1 = ctx.get::<String>(0)?;
    let msg1 = ctx.get::<String>(1)?;
    if !check_function(&conn, &func1) {
        return Err(Error::UserFunctionError(Box::new(UserFunctionError(msg1))));
    }

    if ctx.len() == 4 {
        let func2 = ctx.get::<String>(2)?;
        let msg2 = ctx.get::<String>(3)?;
        if !check_function(&conn, &func2) {
            return Err(Error::UserFunctionError(Box::new(UserFunctionError(msg2))));
        }
    }

    Ok(true)
}

/// Ensures that specified SQLite extensions are loaded into the current connection.
/// Dynamically loads extensions if not already available.
/// # Parameters
/// - `ext1`: The name or path of the first extension.
/// - `ext2` (optional): The name or path of the second extension.
/// # Returns
/// - `true` if all extensions are loaded successfully.
/// - Returns an error if loading any extension fails.
fn surveilr_ensure_extension(ctx: &Context) -> RusqliteResult<bool> {
    assert!(
        ctx.len() >= 1,
        "Expected at least 1 argument, got {}",
        ctx.len()
    );

    let conn = unsafe { ctx.get_connection()? };

    // Helper function to check if an extension is already loaded
    fn is_extension_loaded(conn: &Connection, extension_name: &str) -> bool {
        conn.query_row(
            "SELECT COUNT(*) FROM pragma_compile_options WHERE compile_options LIKE ?1",
            [format!("%{}%", extension_name)],
            |row| row.get::<_, i32>(0),
        )
        .unwrap_or(0)
            > 0
    }

    // Attempt to load an extension if it is not already loaded
    fn load_extension(conn: &Connection, extension_path: &str) -> RusqliteResult<()> {
        unsafe { conn.load_extension(extension_path, None) }
    }

    // Iterate through each provided extension argument
    for i in 0..ctx.len() {
        let extension_path = ctx.get::<String>(i)?;
        if !is_extension_loaded(&conn, &extension_path) {
            load_extension(&conn, &extension_path)?;
        }
    }

    Ok(true)
}

fn surveilr_assert_tabular_object(conn: &ConnectionRef, name: &str) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(
        "SELECT COUNT(*) FROM sqlite_master WHERE type IN ('table', 'view') AND name = ?1",
    )?;
    let mut rows = stmt.query([name])?;

    if let Some(row) = rows.next()? {
        let count: i32 = row.get(0)?;
        return Ok(count > 0);
    }

    Ok(false)
}

fn surveilr_assert_tabular_column(
    conn: &ConnectionRef,
    name: &str,
    columns: &Vec<String>,
) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", name))?;
    let column_names: Vec<String> = stmt
        .query_map(params![], |row| row.get(1))?
        .filter_map(Result::ok)
        .collect();

    for column in columns {
        if !column_names.contains(&column.to_string()) {
            return Ok(false);
        }
    }

    Ok(true)
}
