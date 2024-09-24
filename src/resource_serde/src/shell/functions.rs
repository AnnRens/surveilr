use anyhow::{anyhow, Context};
use rand::Rng;
use rusqlite::{
    functions::{ConnectionRef, FunctionFlags},
    params,
    types::ValueRef,
    Transaction,
};
use serde_json::json;
use sha1::{Digest, Sha1};

use crate::shell::execution_statements::{
    INS_ORCHESTRATION_SESSION_EXEC_SQL, INS_ORCHESTRATION_SESSION_LOG_SQL,
};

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

pub fn declare_functions(
    tx: &Transaction,
    device_id: String,
    session_id: Option<String>,
) -> anyhow::Result<()> {
    tx.create_scalar_function(
        "surveilr_device_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
            Ok(device_id.to_string())
        },
    )?;

    tx.create_scalar_function(
        "surveilr_version",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
            let version = env!("CARGO_PKG_VERSION");
            Ok(version.to_string())
        },
    )?;

    tx.create_scalar_function(
        "surveilr_orchestration_context_session_id",
        0,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            assert_eq!(ctx.len(), 0, "called with unexpected number of arguments");
            Ok(session_id.clone())
        },
    )?;

    tx.create_scalar_function(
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

    tx.create_scalar_function(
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

    tx.create_scalar_function(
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

    tx.create_scalar_function(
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

    tx.create_scalar_function(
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

    tx.create_scalar_function(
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

    tx.create_scalar_function(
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

    tx.create_scalar_function("anonymize_name", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let pseudonym: String = rand::thread_rng()
            .sample_iter(&rand::distributions::Alphanumeric)
            .take(10)
            .map(char::from)
            .collect();
        Ok(pseudonym)
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register anonymize_name function")?;

    tx.create_scalar_function("mask", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };
        Ok(String::from("*********"))
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register mask function")?;

    tx.create_scalar_function("generalize_age", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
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
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register generalize_age function")?;

    tx.create_scalar_function("anonymize_email", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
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
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register anonymize_email function")?;

    tx.create_scalar_function("mask_financial", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let masked = format!("**** **** **** {}", &input[input.len() - 4..]);
        Ok(masked)
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register mask_financial function")?;

    tx.create_scalar_function("anonymize_date", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let parts: Vec<&str> = input.split('-').collect();
        let day: i32 = parts[2].parse().unwrap_or(1) + rand::thread_rng().gen_range(-5..=5);
        let day = day.clamp(1, 28); // Keep day in range 1-28 to avoid invalid dates
        Ok(format!("{}-{}-{:02}", parts[0], parts[1], day))
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register anonymize_date function")?;

    tx.create_scalar_function("mask_phone", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let masked = format!("{}-***-****", &input[..3]);
        Ok(masked)
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register mask_phone function")?;

    tx.create_scalar_function("mask_dob", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let year: String = input.split('-').next().unwrap_or("").to_string();
        Ok(format!("{}-**-**", year))
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register mask_dob function")?;

    tx.create_scalar_function("mask_address", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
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
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register mask_address function")?;

    tx.create_scalar_function("hash", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        if let ValueRef::Null = ctx.get_raw(0) {
            return Ok(String::from("NULL"));
        };

        let input = ctx.get::<String>(0)?;
        let mut hasher = Sha1::new();
        hasher.update(input);
        let result = hasher.finalize();
        Ok(hex::encode(result))
    })
    .map_err(|err| anyhow!("{err}"))
    .with_context(|| "[deidentification]: failed to register hash function")?;

    Ok(())
}
