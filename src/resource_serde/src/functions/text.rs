use rusqlite::{functions::{FunctionFlags, Context}, Connection, Result};

// text_substring(str, start [,length])
fn text_substring(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let start = ctx.get::<i64>(1)? as usize;
    let len = if ctx.len() == 3 {
        Some(ctx.get::<i64>(2)? as usize)
    } else {
        None
    };

    let substr = if let Some(len) = len {
        input.chars().skip(start - 1).take(len).collect::<String>()
    } else {
        input.chars().skip(start - 1).collect::<String>()
    };

    Ok(substr)
}

// text_slice(str, start [,end])
fn text_slice(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let start = ctx.get::<i64>(1)? as isize;
    let end = if ctx.len() == 3 {
        Some(ctx.get::<i64>(2)? as isize)
    } else {
        None
    };

    let len = input.chars().count() as isize;
    let start_idx = if start < 0 { len + start } else { start - 1 };
    let end_idx = end.map(|e| if e < 0 { len + e } else { e }).unwrap_or(len);

    let result: String = input.chars().skip(start_idx as usize).take((end_idx - start_idx) as usize).collect();
    Ok(result)
}

// text_left(str, length)
fn text_left(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let length = ctx.get::<i64>(1)? as isize;

    let result = if length >= 0 {
        input.chars().take(length as usize).collect()
    } else {
        input.chars().take(input.len() - length.abs() as usize).collect()
    };

    Ok(result)
}

// text_right(str, length)
fn text_right(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let length = ctx.get::<i64>(1)? as isize;

    let result = if length >= 0 {
        input.chars().rev().take(length as usize).collect::<String>().chars().rev().collect()
    } else {
        input.chars().skip(length.abs() as usize).collect()
    };

    Ok(result)
}

// text_index(str, other)
fn text_index(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    let other = ctx.get::<String>(1)?;

    let result = input.find(&other).map(|i| i as i64 + 1).unwrap_or(0);
    Ok(result)
}

// text_last_index(str, other)
fn text_last_index(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    let other = ctx.get::<String>(1)?;

    let result = input.rfind(&other).map(|i| i as i64 + 1).unwrap_or(0);
    Ok(result)
}

// text_contains(str, other)
fn text_contains(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    let other = ctx.get::<String>(1)?;

    Ok(if input.contains(&other) { 1 } else { 0 })
}

// text_has_prefix(str, other)
fn text_has_prefix(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    let other = ctx.get::<String>(1)?;

    Ok(if input.starts_with(&other) { 1 } else { 0 })
}

// text_has_suffix(str, other)
fn text_has_suffix(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    let other = ctx.get::<String>(1)?;

    Ok(if input.ends_with(&other) { 1 } else { 0 })
}

// text_count(str, other)
fn text_count(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    let other = ctx.get::<String>(1)?;

    let count = input.matches(&other).count() as i64;
    Ok(count)
}

// text_like(pattern, str)
fn text_like(ctx: &Context) -> Result<i64> {
    let pattern = ctx.get::<String>(0)?;
    let input = ctx.get::<String>(1)?;

    let result = input.to_lowercase() == pattern.to_lowercase(); // Basic case-insensitive match
    Ok(if result { 1 } else { 0 })
}

// text_split(str, sep, n)
fn text_split(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let sep = ctx.get::<String>(1)?;
    let n = ctx.get::<i64>(2)? as isize;

    let parts: Vec<&str> = input.split(&sep).collect();
    let len = parts.len() as isize;

    let result = if n < 0 {
        parts.get((len + n) as usize).unwrap_or(&"").to_string()
    } else {
        parts.get((n - 1) as usize).unwrap_or(&"").to_string()
    };

    Ok(result)
}

// text_concat(str, ...)
fn text_concat(ctx: &Context) -> Result<String> {
    let mut result = String::new();
    for i in 0..ctx.len() {
        if let Ok(part) = ctx.get::<String>(i) {
            result.push_str(&part);
        }
    }
    Ok(result)
}

// text_join(sep, str, ...)
fn text_join(ctx: &Context) -> Result<String> {
    let sep = ctx.get::<String>(0)?;
    let mut result = Vec::new();

    for i in 1..ctx.len() {
        if let Ok(part) = ctx.get::<String>(i) {
            result.push(part);
        }
    }

    Ok(result.join(&sep))
}

// text_repeat(str, count)
fn text_repeat(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let count = ctx.get::<i64>(1)?;

    Ok(input.repeat(count as usize))
}

// text_ltrim(str [,chars])
fn text_ltrim(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let chars = ctx.get::<Option<String>>(1)?.unwrap_or_else(|| " ".to_string());

    Ok(input.trim_start_matches(&chars[..]).to_string())
}

// text_rtrim(str [,chars])
fn text_rtrim(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let chars = ctx.get::<Option<String>>(1)?.unwrap_or_else(|| " ".to_string());

    Ok(input.trim_end_matches(&chars[..]).to_string())
}

// text_trim(str [,chars])
fn text_trim(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let chars = ctx.get::<Option<String>>(1)?.unwrap_or_else(|| " ".to_string());

    let chars_vec: Vec<char> = chars.chars().collect();
    Ok(input.trim_matches(&chars_vec[..]).to_string())
}


// text_lpad(str, length [,fill])
fn text_lpad(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let length = ctx.get::<i64>(1)? as usize;
    let fill = ctx.get::<Option<String>>(2)?.unwrap_or_else(|| " ".to_string());

    if input.len() >= length {
        return Ok(input);
    }

    let padding = fill.repeat((length - input.len()) / fill.len());
    Ok(padding + &input)
}

// text_rpad(str, length [,fill])
fn text_rpad(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let length = ctx.get::<i64>(1)? as usize;
    let fill = ctx.get::<Option<String>>(2)?.unwrap_or_else(|| " ".to_string());

    if input.len() >= length {
        return Ok(input);
    }

    let padding = fill.repeat((length - input.len()) / fill.len());
    Ok(input + &padding)
}

// text_upper(str)
fn text_upper(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    Ok(input.to_uppercase())
}

// text_lower(str)
fn text_lower(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    Ok(input.to_lowercase())
}

// text_title(str)
fn text_title(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let title_case = input.split_whitespace().map(|w| {
        let mut chars = w.chars();
        chars.next().map(|f| f.to_uppercase().collect::<String>()).unwrap_or_default() + chars.as_str()
    }).collect::<Vec<_>>().join(" ");

    Ok(title_case)
}

// text_replace(str, old, new [,count])
fn text_replace(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let old = ctx.get::<String>(1)?;
    let new = ctx.get::<String>(2)?;
    let count = ctx.get::<Option<i64>>(3)?.unwrap_or(0);

    let result = if count == 0 {
        input.replace(&old, &new)
    } else {
        let mut replaced = input.clone();
        for _ in 0..count {
            if let Some(pos) = replaced.find(&old) {
                replaced.replace_range(pos..pos + old.len(), &new);
            }
        }
        replaced
    };

    Ok(result)
}

// text_translate(str, from, to)
fn text_translate(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    let from = ctx.get::<String>(1)?;
    let to = ctx.get::<String>(2)?;

    let map: Vec<_> = from.chars().zip(to.chars()).collect();
    let mut result = input.clone();

    for (f, t) in map {
        result = result.replace(f, &t.to_string());
    }

    Ok(result)
}

// text_reverse(str)
fn text_reverse(ctx: &Context) -> Result<String> {
    let input = ctx.get::<String>(0)?;
    Ok(input.chars().rev().collect())
}

// text_length(str)
fn text_length(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    Ok(input.chars().count() as i64)
}

// text_size(str)
fn text_size(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    Ok(input.len() as i64)
}

// text_bitsize(str)
fn text_bitsize(ctx: &Context) -> Result<i64> {
    let input = ctx.get::<String>(0)?;
    Ok((input.len() * 8) as i64)
}

pub fn register_text_functions(conn: &Connection) -> Result<()> {
    conn.create_scalar_function("text_substring", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_substring)?;
    conn.create_scalar_function("text_slice", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_slice)?;
    conn.create_scalar_function("text_left", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_left)?;
    conn.create_scalar_function("text_right", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_right)?;
    conn.create_scalar_function("text_index", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_index)?;
    conn.create_scalar_function("text_last_index", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_last_index)?;
    conn.create_scalar_function("text_contains", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_contains)?;
    conn.create_scalar_function("text_has_prefix", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_has_prefix)?;
    conn.create_scalar_function("text_has_suffix", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_has_suffix)?;
    conn.create_scalar_function("text_count", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_count)?;
    conn.create_scalar_function("text_like", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_like)?;
    conn.create_scalar_function("text_split", 3, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_split)?;
    conn.create_scalar_function("text_concat", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_concat)?;
    conn.create_scalar_function("text_join", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_join)?;
    conn.create_scalar_function("text_repeat", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_repeat)?;
    conn.create_scalar_function("text_ltrim", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_ltrim)?;
    conn.create_scalar_function("text_rtrim", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_rtrim)?;
    conn.create_scalar_function("text_trim", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_trim)?;
    conn.create_scalar_function("text_lpad", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_lpad)?;
    conn.create_scalar_function("text_rpad", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_rpad)?;
    conn.create_scalar_function("text_upper", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_upper)?;
    conn.create_scalar_function("text_lower", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_lower)?;
    conn.create_scalar_function("text_title", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_title)?;
    conn.create_scalar_function("text_replace", -1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_replace)?;
    conn.create_scalar_function("text_translate", 3, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_translate)?;
    conn.create_scalar_function("text_reverse", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_reverse)?;
    conn.create_scalar_function("text_length", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_length)?;
    conn.create_scalar_function("text_size", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_size)?;
    conn.create_scalar_function("text_bitsize", 1, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, text_bitsize)?;
    Ok(())
}
