use rusqlite::{functions::FunctionFlags, Connection, Result};

struct EvalResult {
    result: String,
    separator: String,
    first: bool,
}

impl EvalResult {
    fn new(separator: &str) -> Self {
        EvalResult {
            result: String::new(),
            separator: separator.to_string(),
            first: true,
        }
    }

    fn append(&mut self, value: &str) {
        if !self.first {
            self.result.push_str(&self.separator);
        } else {
            self.first = false;
        }
        self.result.push_str(value);
    }
}

fn eval_query(conn: &Connection, sql: &str, separator: &str) -> Result<String> {
    let mut eval_result = EvalResult::new(separator);
    let mut stmt = conn.prepare(sql)?;
    let column_count = stmt.column_count();
    let mut rows = stmt.query([])?;

    while let Some(row) = rows.next()? {
        for i in 0..column_count {
            let value: String = row.get(i)?;
            eval_result.append(&value);
        }
    }

    Ok(eval_result.result)
}

pub fn register_eval_function(conn: &Connection) -> Result<()> {
    conn.create_scalar_function("eval", -1, FunctionFlags::SQLITE_UTF8, move |ctx| {
        let sql = ctx.get::<String>(0)?;
        let separator = if ctx.len() > 1 {
            ctx.get::<String>(1)?
        } else {
            " ".to_string()
        };

        let result = {
            let conn = unsafe { ctx.get_connection()? };
            eval_query(&conn, &sql, &separator)?
        };

        Ok(result)
    })
}
