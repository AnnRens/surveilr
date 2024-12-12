use rusqlite::{functions::FunctionFlags, Connection, Error, Result};
use std::fmt;

use super::fetch_content_from_uri;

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
            let ast = markdown_ast(&text)?;
            Ok(ast)
        },
    )?;

    conn.create_scalar_function(
        "surveilr_markdown_uri_ast",
        -1,
        FunctionFlags::SQLITE_UTF8,
        move |ctx| {
            let text = ctx.get::<String>(0)?;
            let ast = surveilr_html_as_json(&text)?;
            Ok(ast)
        },
    )
}

fn markdown_ast(text: &str) -> Result<String> {
    let node = markdown::to_mdast(text, &markdown::ParseOptions::default())
        .map_err(|err| Error::UserFunctionError(Box::new(MarkdownError(err.to_string()))))?;
    let json_ast = serde_json::to_string_pretty(&node)
        .map_err(|err| Error::UserFunctionError(Box::new(MarkdownError(err.to_string()))))?;
    Ok(json_ast)
}

fn surveilr_html_as_json(url: &str) -> Result<String> {
    let content = fetch_content_from_uri(url)?;
    markdown_ast(&content)
}
