use ast::register_ast_functions;
use common::internal_dependencies_versions;
use generate_docs_macro_derive::generate_docs;
use rand::Rng;
use rusqlite::{
    functions::{ConnectionRef, FunctionFlags},
    params,
    types::ValueRef,
    Connection, Error, Result as RusqliteResult,
};
use serde_json::json;
use sha1::{Digest, Sha1};
use std::fmt;

mod ast;
mod extensions;
mod surveilr_extension_docs;
mod surveilr_function_docs;
#[cfg(not(windows))]
pub use extensions::sqlite_lines_extensions;
pub use extensions::{load_dynamic_extensions, sqlean_extensions, sqlite_url_extensions};

use crate::{
    behaviour::{Behaviour, OsqueryMsBehavior},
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
/// # surveilr_device_id
/// ## Description
/// Generates a unique device ID for the system.
/// ## Parameters
/// ## Returns
/// `String` - A unique device ID.
/// ## Version
/// 1.0.0
fn surveilr_device_id(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
    let conn = unsafe { ctx.get_connection()? };
    let (device_id, _) = upserted_device(&conn, &common::DEVICE)?;
    Ok(device_id)
}

#[generate_docs]
/// # surveilr_osquery_ms_create_behaviour
/// ## Description
/// Create a behaviour configuration using either a notebook name or a JSON or both for surveilr osquery-ms
/// ## Parameters
/// - `behavior_name`: The name to give the behavior
/// - `notebook_name`: The name of the notebook to use from the code_notebook_cell table
/// - `json`: The JSON configuration to create.
/// ## Returns
/// `String` - The behavior ID.
/// ## Version
/// 1.7.5
fn surveilr_osquery_ms_create_behaviour(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<String> {
    assert_eq!(ctx.len(), 3, "called with unexpected number of arguments");
    let behavior_name: String = ctx.get(0)?;
    let code_notebook_name: Option<String> = ctx.get(1)?;
    let json: Option<String> = ctx.get(2)?;

    let conn = unsafe { ctx.get_connection()? };

    let (device_id, _) = upserted_device(&conn, &common::DEVICE)?;

    let behaviour = Behaviour {
        osquery_ms: OsqueryMsBehavior {
            code_notebook_name,
            query: json.map(|q| serde_json::to_value(q).unwrap()),
            result_filters_notebook_name: Some(String::from(
                "osQuery Management Server Default Filters (Prime)",
            )),
            policy_notebook_name: Some(String::from("osQuery Management Server (Policy)")),
        },
        ..Default::default()
    };

    let name = behaviour
        .save(&conn, &device_id, &behavior_name)
        .map_err(|err| rusqlite::Error::UserFunctionError(err.into()))?;
    Ok(name)
}

#[generate_docs]
/// # surveilr_osquery_ms_retrieve_behavior_id
/// ## Description
/// Use the node_key to fetch the corresponding behavior_id associated with the node.
/// ## Parameters
/// - `node_key`: A unique key assigned to the node upon enrollment
/// ## Returns
/// `String` - A behavior ID.
/// ## Version
/// 1.7.0
fn surveilr_osquery_ms_retrieve_behavior_id(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<Option<String>> {
    assert_eq!(ctx.len(), 1, "called with unexpected number of arguments");
    let node_key: String = ctx.get(0)?;
    let conn = unsafe { ctx.get_connection()? };

    let mut stmt =
        conn.prepare("SELECT behavior_id FROM surveilr_osquery_ms_node WHERE node_key = ?")?;

    let result = stmt.query_row(params![&node_key], |row| row.get::<_, String>(0));

    match result {
        Ok(value) => Ok(Some(value)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e),
    }
}

#[generate_docs]
/// # surveilr_osquery_ms_update_behavior
/// ## Description
/// Assign a new configuration to a node
/// ## Parameters
/// - `node_key`: A unique key assigned to the node upon enrollment
/// - `behavior_id`: The new behavior ID
/// ## Returns
/// ## Version
/// 1.7.0
fn surveilr_osquery_ms_update_behavior(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<String> {
    assert_eq!(ctx.len(), 2, "called with unexpected number of arguments");
    let node_key: String = ctx.get(0)?;
    let behavior_id: String = ctx.get(1)?;

    let conn = unsafe { ctx.get_connection()? };

    let mut stmt =
        conn.prepare("UPDATE surveilr_osquery_ms_node SET behavior_id = ?1 WHERE node_key = ?2")?;

    let result = stmt.execute(params![&behavior_id, node_key]);

    match result {
        Ok(_) => Ok(String::from("")),
        Err(e) => Err(e),
    }
}

#[generate_docs]
/// # surveilr_version
/// ## Description
/// Returns the current version of the system and its dependencies.
/// ## Parameters
/// ## Returns
/// `String` - A JSON-formatted string containing the system version and dependencies.
/// ## Version
/// 1.0.0
fn surveilr_version(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
    let surveilr_version = env!("CARGO_PKG_VERSION");
    let (mut version_str, mut version_json) = internal_dependencies_versions();
    version_json["surveilr"] = json!(surveilr_version);
    version_str.push_str(&format!("\nsurveilr: {surveilr_version}"));
    Ok(serde_json::to_string_pretty(&version_json).unwrap())
}

#[generate_docs]
/// # surveilr_ensure_function
/// ## Description
/// Ensures that specific SQLite functions are registered and returns error messages if not found.
/// ## Parameters
/// - `func1`: `String` - The name of the first function to check.
/// - `msg1`: `String` - The error message if `func1` is not found.
/// - `func2`: `String` (optional) - The name of the second function to check.
/// - `msg2`: `String` (optional) - The error message if `func2` is not found.
/// ## Returns
/// `bool` - Returns `true` if all functions are present, otherwise throws an error.
/// ## Version
/// 1.5.3
fn surveilr_ensure_function(ctx: &rusqlite::functions::Context) -> RusqliteResult<bool> {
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

#[generate_docs]
/// # surveilr_ensure_extension
/// ## Description
/// Ensures that specific SQLite extensions are loaded into the current connection.
/// Dynamically loads extensions if they are not already available.
/// ## Parameters
/// - `ext1`: `String` - The name or path of the first extension to load.
/// - `ext2`: `String` (optional) - The name or path of the second extension to load.
/// ## Returns
/// `bool` - Returns `true` if all extensions are successfully loaded.
/// ## Version
/// 1.5.3
fn surveilr_ensure_extension(ctx: &rusqlite::functions::Context) -> RusqliteResult<bool> {
    assert!(
        !ctx.is_empty(),
        "Expected at least 1 argument, got {}",
        ctx.len()
    );
    let conn = unsafe { ctx.get_connection()? };

    fn is_extension_loaded(conn: &Connection, extension_name: &str) -> bool {
        conn.query_row(
            "SELECT COUNT(*) FROM pragma_compile_options WHERE compile_options LIKE ?1",
            [format!("%{extension_name}%")],
            |row| row.get::<_, i32>(0),
        )
        .unwrap_or(0)
            > 0
    }

    fn load_extension(conn: &Connection, extension_path: &str) -> RusqliteResult<()> {
        unsafe { conn.load_extension(extension_path, None::<&str>) }
    }

    for i in 0..ctx.len() {
        let extension_path = ctx.get::<String>(i)?;
        if !is_extension_loaded(&conn, &extension_path) {
            load_extension(&conn, &extension_path)?;
        }
    }

    Ok(true)
}

#[generate_docs]
/// # surveilr_orchestration_context_session_id
/// ## Description
/// Returns the current orchestration session ID for the context.
/// ## Parameters
/// ## Returns
/// `Option<String>` - The orchestration session ID or `None` if unavailable.
/// ## Version
/// 1.0.0
fn surveilr_orchestration_context_session_id(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<Option<String>> {
    assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
    Ok(None)
}

#[generate_docs]
/// # surveilr_ingest_session_id
/// ## Description
/// Generates or retrieves the current ingestion session ID.
/// ## Parameters
/// ## Returns
/// `String` - The ingestion session ID.
/// ## Version
/// 1.0.0
fn surveilr_ingest_session_id(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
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
}

#[generate_docs]
/// # surveilr_orchestration_nature_id
/// ## Description
/// Retrieves the ID for a given orchestration nature.
/// ## Parameters
/// - `orchestration_nature`: `String` - The nature of orchestration.
/// ## Returns
/// `Option<String>` - The orchestration nature ID or `None` if unavailable.
/// ## Version
/// 1.0.0
fn surveilr_orchestration_nature_id(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<Option<String>> {
    assert_eq!(ctx.len(), 1, "called with unexpected number of arguments");
    let orchestration_nature: String = ctx.get(0)?;
    let conn = unsafe { ctx.get_connection()? };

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
}

#[generate_docs]
/// # surveilr_ensure_orchestration_nature
/// ## Description
/// Ensures that an orchestration nature exists, creating it if necessary.
/// ## Parameters
/// - `id`: `String` - The ID of the orchestration nature.
/// - `nature`: `String` - The description of the orchestration nature.
/// - `precomputed_id`: `String` (optional) - A precomputed ID to use.
/// ## Returns
/// `Option<String>` - The orchestration nature ID or `None` if unavailable.
/// ## Version
/// 1.0.0
fn surveilr_ensure_orchestration_nature(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<Option<String>> {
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
}

#[generate_docs]
/// # surveilr_get_orchestration_session_info
/// ## Description
/// Retrieves information about an orchestration session, including session ID and entry ID.
/// ## Parameters
/// - `orchestration_session_id`: `String` - The ID of the orchestration session.
/// ## Returns
/// `String` - A JSON string containing the session and entry information.
/// ## Version
/// 1.0.0
fn surveilr_get_orchestration_session_info(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<String> {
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
}

#[generate_docs]
/// # surveilr_orchestration_session_append_exec
/// ## Description
/// Appends an execution log entry to an orchestration session.
/// ## Parameters
/// - `orchestration_session_id`: `String` - The ID of the orchestration session.
/// - `exec_nature`: `String` - The nature of the execution.
/// - `exec_code`: `u64` - The code associated with the execution.
/// - `exec_status`: `String` - The status of the execution.
/// - `input_text`: `Option<String>` - Optional text input associated with the execution.
/// ## Returns
/// `String` - The ID of the appended execution log entry.
/// ## Version
/// 1.0.0
fn surveilr_orchestration_session_append_exec(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<String> {
    assert_eq!(ctx.len(), 5, "called with unexpected number of arguments");
    let orchestration_session_id: String = ctx.get(0)?;
    let exec_nature: String = ctx.get(1)?;
    let exec_code: u64 = ctx.get::<i64>(2)? as u64;
    let exec_status: String = ctx.get(3)?;
    let input_text: Option<String> = ctx.get(4)?;

    let conn = unsafe { ctx.get_connection()? };

    let mut stmt = conn.prepare(INS_ORCHESTRATION_SESSION_EXEC_SQL)?;
    let exec_id: String = stmt.query_row(
        params![
            exec_nature,
            orchestration_session_id,
            None::<String>,
            exec_code as i64,
            None::<String>,
            None::<String>,
            exec_code as i64,
            exec_status,
            input_text,
            None::<String>,
            None::<String>,
            None::<String>,
            None::<String>,
            None::<String>
        ],
        |row| row.get(0),
    )?;

    Ok(exec_id)
}

#[generate_docs]
/// # surveilr_orchestration_session_append_log
/// ## Description
/// Appends a log entry to an orchestration session.
/// ## Parameters
/// - `category`: `String` - The category of the log entry.
/// - `content`: `String` - The content of the log entry.
/// ## Returns
/// `String` - The ID of the appended log entry.
/// ## Version
/// 1.0.0
fn surveilr_orchestration_session_append_log(
    ctx: &rusqlite::functions::Context,
) -> RusqliteResult<String> {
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
}

#[generate_docs]
/// # surveilr_assert_tabular_object
/// ## Description
/// Verifies whether a table or view with the given name exists in the database.
/// ## Parameters
/// - `name`: `String` - The name of the table or view to check.
/// ## Returns
/// `bool` - `true` if the table or view exists, `false` otherwise.
/// ## Version
/// 1.0.0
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

#[generate_docs]
/// # surveilr_notebook_cell_exec
/// ## Description
/// Executes a stored query in a code notebook cell
/// ## Parameters
/// - `notebook_name`: `String` - The name of the notebook.
/// - `cell_name`: `String` - The name of the cell.
/// ## Returns
/// `bool` - `true` if the execution succeeds, `false` otherwise.
/// ## Version
/// 1.8.0
fn surveilr_notebook_cell_exec(ctx: &rusqlite::functions::Context) -> rusqlite::Result<bool> {
    assert_eq!(ctx.len(), 2, "called with unexpected number of arguments");
    let notebook_name: String = ctx.get(0)?;
    let cell_name: String = ctx.get(1)?;

    let conn = unsafe { ctx.get_connection()? };

    let mut stmt = conn.prepare(
        "SELECT interpretable_code FROM code_notebook_cell WHERE notebook_name =?1 AND cell_name = ?2",
    )?;

    let query: String = stmt.query_row(params![notebook_name, cell_name], |row| row.get(0))?;
    conn.execute_batch(&query)?;
    Ok(true)
}

#[generate_docs]
/// # surveilr_assert_tabular_column
/// ## Description
/// Verifies whether a table or view contains all the specified columns.
/// ## Parameters
/// - `name`: `String` - The name of the table or view to check.
/// - `columns`: `Vec<String>` - A list of column names to verify.
/// ## Returns
/// `bool` - `true` if all columns exist, `false` otherwise.
/// ## Version
/// 1.0.0
fn surveilr_assert_tabular_column(
    conn: &ConnectionRef,
    name: &str,
    columns: &Vec<String>,
) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({name})"))?;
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

#[generate_docs]
/// # surveilr_anonymize_name
/// ## Description
/// Generates a pseudonym for a given name.
/// ## Parameters
/// - `name`: `Option<String>` - The name to anonymize.
/// ## Returns
/// `String` - The anonymized name or "NULL" if no input is provided.
/// ## Version
/// 1.0.0
fn surveilr_anonymize_name(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    if let ValueRef::Null = ctx.get_raw(0) {
        return Ok(String::from("NULL"));
    }

    let pseudonym: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(10)
        .map(char::from)
        .collect();
    Ok(pseudonym)
}

#[generate_docs]
/// # surveilr_mask
/// ## Description
/// Masks the input value with asterisks.
/// ## Parameters
/// - `value`: `Option<String>` - The value to mask.
/// ## Returns
/// `String` - A masked string or "NULL" if no input is provided.
/// ## Version
/// 1.0.0
fn surveilr_mask(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    if let ValueRef::Null = ctx.get_raw(0) {
        return Ok(String::from("NULL"));
    };
    Ok(String::from("*********"))
}

#[generate_docs]
/// # surveilr_generalize_age
/// ## Description
/// Generalizes an age into predefined age ranges.
/// ## Parameters
/// - `age`: `i32` - The age to generalize.
/// ## Returns
/// `String` - The generalized age range (e.g., "0-18", "19-35").
/// ## Version
/// 1.0.0
fn surveilr_generalize_age(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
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
}

#[generate_docs]
/// # surveilr_anonymize_email
/// ## Description
/// Anonymizes an email address by replacing the local part with a pseudonym.
/// ## Parameters
/// - `email`: `String` - The email address to anonymize.
/// ## Returns
/// `String` - The anonymized email address.
/// ## Version
/// 1.0.0
fn surveilr_anonymize_email(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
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
}

#[generate_docs]
/// # surveilr_mask_financial
/// ## Description
/// Masks a financial number, such as a credit card or bank account number, with asterisks except for the last four digits.
/// ## Parameters
/// - `value`: `String` - The financial number to mask.
/// ## Returns
/// `String` - The masked financial number.
/// ## Version
/// 1.0.0
fn surveilr_mask_financial(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    if let ValueRef::Null = ctx.get_raw(0) {
        return Ok(String::from("NULL"));
    };

    let input = ctx.get::<String>(0)?;
    let masked = format!("**** **** **** {}", &input[input.len() - 4..]);
    Ok(masked)
}

#[generate_docs]
/// # surveilr_anonymize_date
/// ## Description
/// Anonymizes a date by randomizing the day within a safe range.
/// ## Parameters
/// - `date`: `String` - The date to anonymize in `YYYY-MM-DD` format.
/// ## Returns
/// `String` - The anonymized date.
/// ## Version
/// 1.0.0
fn surveilr_anonymize_date(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    if let ValueRef::Null = ctx.get_raw(0) {
        return Ok(String::from("NULL"));
    };

    let input = ctx.get::<String>(0)?;
    let parts: Vec<&str> = input.split('-').collect();
    let day: i32 = parts[2].parse().unwrap_or(1) + rand::thread_rng().gen_range(-5..=5);
    let day = day.clamp(1, 28); // Keep day in range 1-28 to avoid invalid dates
    Ok(format!("{}-{}-{:02}", parts[0], parts[1], day))
}

#[generate_docs]
/// # surveilr_mask_phone
/// ## Description
/// Masks a phone number by replacing the middle digits with asterisks.
/// ## Parameters
/// - `phone`: `String` - The phone number to mask.
/// ## Returns
/// `String` - The masked phone number.
/// ## Version
/// 1.0.0
fn surveilr_mask_phone(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    if let ValueRef::Null = ctx.get_raw(0) {
        return Ok(String::from("NULL"));
    };

    let input = ctx.get::<String>(0)?;
    let masked = format!("{}-***-****", &input[..3]);
    Ok(masked)
}

#[generate_docs]
/// # surveilr_mask_dob
/// ## Description
/// Masks a date of birth (DOB) by preserving only the year and replacing other fields with asterisks.
/// ## Parameters
/// - `dob`: `String` - The date of birth to mask in `YYYY-MM-DD` format.
/// ## Returns
/// `String` - The masked date of birth.
/// ## Version
/// 1.0.0
fn surveilr_mask_dob(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    if let ValueRef::Null = ctx.get_raw(0) {
        return Ok(String::from("NULL"));
    };

    let input = ctx.get::<String>(0)?;
    let year: String = input.split('-').next().unwrap_or("").to_string();
    Ok(format!("{year}-**-**"))
}

#[generate_docs]
/// # surveilr_mask_address
/// ## Description
/// Masks an address by obscuring parts of the street and city with asterisks.
/// ## Parameters
/// - `address`: `String` - The address to mask.
/// ## Returns
/// `String` - The masked address.
/// ## Version
/// 1.0.0
fn surveilr_mask_address(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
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
}

#[generate_docs]
/// # surveilr_hash
/// ## Description
/// Generates a SHA1 hash for a given input string.
/// ## Parameters
/// - `value`: `String` - The string to hash.
/// ## Returns
/// `String` - The hexadecimal representation of the hash.
/// ## Version
/// 1.0.0
fn surveilr_hash(ctx: &rusqlite::functions::Context) -> RusqliteResult<String> {
    if let ValueRef::Null = ctx.get_raw(0) {
        return Ok(String::from("NULL"));
    };

    let input = ctx.get::<String>(0)?;
    let mut hasher = Sha1::new();
    hasher.update(input);
    let result = hasher.finalize();
    Ok(hex::encode(result))
}

pub fn declare_functions(conn: &Connection) -> RusqliteResult<()> {
    register_ast_functions(conn)?;

    sqlite_hashes::register_hash_functions(conn)?;

    surveilr_function_docs::surveilr_function_docs(conn)?;
    surveilr_extension_docs::surveilr_extension_docs(conn)?;

    conn.create_scalar_function(
        "surveilr_device_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        surveilr_device_id,
    )?;

    conn.create_scalar_function(
        "surveilr_version",
        0,
        FunctionFlags::SQLITE_UTF8,
        surveilr_version,
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_context_session_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        surveilr_orchestration_context_session_id,
    )?;

    conn.create_scalar_function(
        "surveilr_ingest_session_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        surveilr_ingest_session_id,
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_nature_id",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_orchestration_nature_id,
    )?;

    conn.create_scalar_function(
        "surveilr_ensure_orchestration_nature",
        3,
        FunctionFlags::SQLITE_UTF8,
        surveilr_ensure_orchestration_nature,
    )?;

    conn.create_scalar_function(
        "surveilr_get_orchestration_session_info",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_get_orchestration_session_info,
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_session_append_exec",
        5,
        FunctionFlags::SQLITE_UTF8,
        surveilr_orchestration_session_append_exec,
    )?;

    conn.create_scalar_function(
        "surveilr_orchestration_session_append_log",
        2,
        FunctionFlags::SQLITE_UTF8,
        surveilr_orchestration_session_append_log,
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
                println!("Table or view '{name}' does not exist");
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
                    "Table or view '{name}' does not have all the specified columns"
                );
                Ok(false)
            }
        },
    )?;

    conn.create_scalar_function(
        "surveilr_anonymize_name",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_anonymize_name,
    )?;

    conn.create_scalar_function(
        "surveilr_mask",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_mask,
    )?;

    conn.create_scalar_function(
        "surveilr_generalize_age",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_generalize_age,
    )?;

    conn.create_scalar_function(
        "surveilr_anonymize_email",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_anonymize_email,
    )?;

    conn.create_scalar_function(
        "surveilr_mask_financial",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_mask_financial,
    )?;

    conn.create_scalar_function(
        "surveilr_anonymize_date",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_anonymize_date,
    )?;

    conn.create_scalar_function(
        "surveilr_mask_phone",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_mask_phone,
    )?;

    conn.create_scalar_function(
        "surveilr_mask_dob",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_mask_dob,
    )?;

    conn.create_scalar_function(
        "surveilr_mask_address",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_mask_address,
    )?;

    conn.create_scalar_function(
        "surveilr_hash",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_hash,
    )?;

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

    conn.create_scalar_function(
        "surveilr_osquery_ms_retrieve_behavior_id",
        1,
        FunctionFlags::SQLITE_UTF8,
        surveilr_osquery_ms_retrieve_behavior_id,
    )?;

    conn.create_scalar_function(
        "surveilr_osquery_ms_update_behavior",
        2,
        FunctionFlags::SQLITE_UTF8,
        surveilr_osquery_ms_update_behavior,
    )?;

    conn.create_scalar_function(
        "surveilr_osquery_ms_create_behaviour",
        2,
        FunctionFlags::SQLITE_UTF8,
        surveilr_osquery_ms_create_behaviour,
    )?;

    conn.create_scalar_function(
        "surveilr_notebook_cell_exec",
        2,
        FunctionFlags::SQLITE_UTF8,
        surveilr_notebook_cell_exec,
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
