use regex::Regex;
use rusqlite::{functions::{Context, FunctionFlags}, Connection, Result};

fn regexp_like(ctx: &Context) -> Result<i64> {
    let source = ctx.get::<String>(0)?;
    let pattern = ctx.get::<String>(1)?;

    let re = Regex::new(&pattern).map_err(|_| rusqlite::Error::UserFunctionError("Invalid regex".into()))?;
    Ok(if re.is_match(&source) { 1 } else { 0 })
}

fn regexp_substr(ctx: &Context) -> Result<Option<String>> {
    let source = ctx.get::<String>(0)?;
    let pattern = ctx.get::<String>(1)?;

    let re = Regex::new(&pattern).map_err(|_| rusqlite::Error::UserFunctionError("Invalid regex".into()))?;
    if let Some(mat) = re.find(&source) {
        Ok(Some(mat.as_str().to_string()))
    } else {
        Ok(None)
    }
}

fn regexp_capture(ctx: &Context) -> Result<Option<String>> {
    let source = ctx.get::<String>(0)?;
    let pattern = ctx.get::<String>(1)?;
    let group = ctx.get::<Option<i64>>(2)?.unwrap_or(0) as usize;

    let re = Regex::new(&pattern).map_err(|_| rusqlite::Error::UserFunctionError("Invalid regex".into()))?;
    if let Some(captures) = re.captures(&source) {
        if let Some(mat) = captures.get(group) {
            Ok(Some(mat.as_str().to_string()))
        } else {
            Ok(None)
        }
    } else {
        Ok(None)
    }
}

fn regexp_replace(ctx: &Context) -> Result<String> {
    let source = ctx.get::<String>(0)?;
    let pattern = ctx.get::<String>(1)?;
    let replacement = ctx.get::<String>(2)?;

    let re = Regex::new(&pattern).map_err(|_| rusqlite::Error::UserFunctionError("Invalid regex".into()))?;
    let result = re.replace_all(&source, replacement.as_str()).to_string();

    Ok(result)
}

fn regexp(ctx: &Context) -> Result<i64> {
    let source = ctx.get::<String>(0)?;
    let pattern = ctx.get::<String>(1)?;

    let re = Regex::new(&pattern).map_err(|_| rusqlite::Error::UserFunctionError("Invalid regex".into()))?;
    Ok(if re.is_match(&source) { 1 } else { 0 })
}


pub fn register_regexp_functions(conn: &Connection) -> Result<()> {
    conn.create_scalar_function(
        "regexp",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        regexp,
    )?;

    conn.create_scalar_function(
        "regexp_like",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        regexp_like,
    )?;

    conn.create_scalar_function(
        "regexp_substr",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        regexp_substr,
    )?;

    conn.create_scalar_function(
        "regexp_capture",
        -1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        regexp_capture,
    )?;

    conn.create_scalar_function(
        "regexp_replace",
        3,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        regexp_replace,
    )?;

    Ok(())
}
