use rusqlite::{functions::FunctionFlags, Connection, Error, Result};
use std::fmt;

#[derive(Debug)]
struct MarkdownError(String);

impl fmt::Display for MarkdownError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Markdown error: {}", self.0)
    }
}

impl std::error::Error for MarkdownError {}

pub fn register_ast_functions(conn: &Connection) -> Result<()> {
    conn.create_scalar_function(
        "surveilr_markdown_ast",
        -1,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            let text = ctx.get::<String>(0)?;
            let ast = convert_md_to_json_ast(&text)?;
            Ok(ast)
        },
    )
}

fn convert_md_to_json_ast(text: &str) -> Result<String> {
    let node = markdown::to_mdast(text, &markdown::ParseOptions::default())
        .map_err(|err| Error::UserFunctionError(Box::new(MarkdownError(err.to_string()))))?;
    let json_ast = serde_json::to_string_pretty(&node)
        .map_err(|err| Error::UserFunctionError(Box::new(MarkdownError(err.to_string()))))?;
    Ok(json_ast)
}
