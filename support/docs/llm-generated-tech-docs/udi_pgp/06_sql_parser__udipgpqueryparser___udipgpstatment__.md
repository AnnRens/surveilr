# Chapter 6: SQL Parser (UdiPgpQueryParser & UdiPgpStatment)

In [Chapter 5: Remote Access](05_remote_access_.md), we saw how UDI-PGP can reach out and run queries on servers across the network using SSH. Whether the query is running locally or remotely, UDI-PGP receives the SQL command as just a plain string of text, like `"SELECT name, pid FROM processes WHERE state = 'running';"`.

But how does UDI-PGP actually *understand* what this string means? How does it know you want the `name` and `pid` columns from the `processes` table, and only for those where `state` is `running`? It needs to analyze the structure and meaning of the SQL.

## The Problem: Understanding the Request

Imagine calling a customer service hotline. You might say, "Hi, I'd like to check the balance on my account, number 12345, and also ask about the interest rate."

The agent on the other end doesn't just hear a jumble of words. They mentally break down your request:
*   **Action 1:** Check balance.
*   **Target 1:** Account 12345.
*   **Action 2:** Ask about interest rate.
*   **Target 2:** (Implied) Account 12345.

UDI-PGP needs to do something similar with the SQL queries it receives. It gets a raw string, but it needs to understand the *intent* and the *details* within that string to act correctly. Is it asking for data (`SELECT`)? Is it changing configuration (`SET`)? Which tables and columns are involved?

## Meet the Translator and Analyst: `UdiPgpQueryParser` & `UdiPgpStatment`

This is where the **`UdiPgpQueryParser`** comes in. Think of it as a combination of a translator and an analyst working inside UDI-PGP.

*   **The Translator (`UdiPgpQueryParser`):** Its job is to take the "spoken language" (the raw SQL query string) and translate it into a structured, standardized format that UDI-PGP's internal components can easily understand.
*   **The Standardized Form (`UdiPgpStatment`):** This is the output of the parser. It's like the agent's notes after listening to your request. It clearly lists the actions, targets, and details extracted from the original SQL.

So, the flow is:
**Raw SQL String** -> **`UdiPgpQueryParser`** -> **`UdiPgpStatment`** (structured information)

## What Information Does the Parser Extract?

The `UdiPgpQueryParser` analyzes the raw SQL and puts the following key pieces of information into the `UdiPgpStatment`:

1.  **Tables:** Which tables is the query trying to access? (e.g., `processes`, `users`).
2.  **Columns:** Which columns are being requested or used? (e.g., `name`, `pid`, `state`). It also notes if you gave columns an alias (e.g., `SELECT name AS process_name ...`).
3.  **Statement Type (`StmtType`):** What *kind* of query is this? This is crucial for the [UdiPgpProcessor](03_udipgpprocessor_.md) to route the query correctly. The types include:
    *   `Supplier`: A regular query intended for a backend tool like `osquery`.
    *   `Config`: A special `SET` command to change UDI-PGP's configuration (e.g., `SET udi_pgp_serve_ncl_supplier = '...'`).
    *   `Introspection`: A query asking UDI-PGP about itself (e.g., `SELECT * FROM udi_pgp_config_logs`).
    *   `Driver`: A standard command often sent by SQL clients that UDI-PGP needs to simulate a response for (e.g., `SHOW TIME ZONE;`).
4.  **Original Query:** The raw SQL string is kept for logging and reference.
5.  **Parsed Statement (`Statement`):** The actual grammatical structure (Abstract Syntax Tree or AST) produced by the underlying SQL parsing library. This detailed structure is used internally for deeper analysis if needed.
6.  **Special Instructions (Optional):** It can also parse special comments in the SQL for advanced features like `RSSD` (Raw SQL Storage Decorator), though we won't focus on that here.

By extracting this information into the `UdiPgpStatment`, the parser makes it much easier for the rest of UDI-PGP (especially the [UdiPgpProcessor](03_udipgpprocessor_.md)) to decide what to do next.

## How It Works: From String to Structure

Let's follow the journey of a simple query: `SELECT name, pid FROM processes;`

1.  **Receive Raw SQL:** The `UdiPgpProcessor` gets the string `"SELECT name, pid FROM processes;"`.
2.  **Call Parser:** The processor passes this string to `UdiPgpQueryParser.parse()`.
3.  **Clean Up:** The parser might first remove standard SQL comments (like `-- this is a comment`) to simplify parsing. It also looks for special UDI-PGP comments.
4.  **Use SQL Library:** UDI-PGP uses an external Rust library called `sqlparser`. It feeds the cleaned-up query string to this library.
5.  **Generate AST:** The `sqlparser` library analyzes the SQL grammar (like identifying keywords `SELECT`, `FROM`, identifiers `name`, `pid`, `processes`) and builds an Abstract Syntax Tree (AST). This AST is a tree-like data structure representing the query's grammatical components.
6.  **Analyze AST:** The `UdiPgpQueryParser` then examines this AST:
    *   It finds the `FROM` clause and identifies the table `processes`.
    *   It finds the items after `SELECT` and identifies the columns `name` and `pid`.
7.  **Determine Type:** The parser looks at the query structure. It doesn't match patterns for `Config` (like `SET udi_pgp_...`) or `Introspection` (like `FROM udi_pgp_...`) or common `Driver` commands. It concludes this is a `Supplier` type query.
8.  **Create `UdiPgpStatment`:** The parser gathers all this information:
    *   `tables`: `["processes"]`
    *   `columns`: `[ColumnMetadata { name: "name", ... }, ColumnMetadata { name: "pid", ... }]`
    *   `query`: `"SELECT name, pid FROM processes;"`
    *   `stmt`: The AST generated by `sqlparser`.
    *   `stmt_type`: `StmtType::Supplier`
9.  **Return Structured Data:** The `UdiPgpQueryParser` returns the fully populated `UdiPgpStatment` object to the `UdiPgpProcessor`.

Now, the processor has a neat package (`UdiPgpStatment`) telling it exactly what the query is asking for, making it easy to route it to the correct `osquery` supplier handler.

## Under the Hood: A Peek at the Code

Let's see how this looks conceptually in the code.

### Sequence Diagram: Parsing a Query

This diagram shows the interaction when the Processor needs to parse a query:

```mermaid
sequenceDiagram
    participant Processor as UdiPgpProcessor
    participant Parser as UdiPgpQueryParser
    participant SqlParserLib as sqlparser Library
    participant Statement as UdiPgpStatment

    Processor->>Parser: parse("SELECT name FROM users")
    Parser->>Parser: Clean comments (if any)
    Parser->>SqlParserLib: Parse SQL string
    SqlParserLib-->>Parser: Return Abstract Syntax Tree (AST)
    Parser->>Parser: Analyze AST (find tables, columns)
    Parser->>Parser: Determine Statement Type (e.g., Supplier)
    Parser->>Statement: Create UdiPgpStatment(tables, columns, type, ...)
    Statement-->>Parser: Return populated UdiPgpStatment object
    Parser-->>Processor: Return UdiPgpStatment object
```

### The Parser's Main Job (`src/parser/mod.rs`)

The `parse` method in `UdiPgpQueryParser` orchestrates the process.

```rust
// Simplified from src/parser/mod.rs

use sqlparser::{ast::Statement, dialect::PostgreSqlDialect, parser::Parser};
use pgwire::error::PgWireResult; // For error handling

// ... other imports ...
use crate::parser::stmt::{UdiPgpStatment, StmtType, ColumnMetadata};
use crate::parser::{tables, columns}; // Modules for finding tables/columns

#[derive(Debug, Default, Clone)]
pub struct UdiPgpQueryParser;

impl UdiPgpQueryParser {
    pub fn parse(query: &str, schema: bool) -> PgWireResult<UdiPgpStatment> {
        // 1. Parse special comments (e.g., for RSSD) if any
        // let rssd_storage_config = Self::parse_comments_to_rssd_storage_config(query)?;

        // 2. Clean standard comments
        let cleaned_query = Self::remove_sql_comments(query)?;

        // 3. Use sqlparser library to get the AST
        let ast = Self::parse_query_to_ast(&cleaned_query)?;

        // 4. Check if it's a UDI-PGP configuration query
        let is_config_query = Self::query_is_udi_configuration(&ast);

        // 5. Extract Tables and Columns by analyzing the AST
        // (Uses helper functions from tables.rs and columns.rs)
        let (tables, columns) = Self::determine_tables_and_columns(
            schema, // (Usually false for normal queries)
            is_config_query,
            &ast,
            &cleaned_query
        )?;

        // 6. Check if it's an introspection query (based on table names)
        let is_introspection_query = Self::is_introspection_query(&tables);

        // 7. Determine the overall statement type
        let stmt_type = Self::determine_statement_type(
            &cleaned_query,
            is_config_query,
            is_introspection_query
        );

        // 8. Create and return the structured UdiPgpStatment
        Ok(UdiPgpStatment {
            tables,
            columns,
            query: query.to_string(), // Store original query
            stmt: ast,                // Store the parsed AST
            stmt_type,
            rssd_storage_config: None, // Simplified for this example
        })
    }

    // Helper to use the sqlparser library
    fn parse_query_to_ast(query: &str) -> PgWireResult<Statement> {
        let dialect = PostgreSqlDialect {};
        // Use the library to parse
        let statements = Parser::parse_sql(&dialect, query)?;
        // Return the first statement (UDI-PGP usually handles one at a time)
        Ok(statements.into_iter().next().unwrap_or(/* handle empty case */))
    }

    // ... other helper functions like remove_sql_comments,
    // query_is_udi_configuration, determine_tables_and_columns,
    // is_introspection_query, determine_statement_type ...
}
```

This shows the sequence of steps: clean, parse using `sqlparser`, analyze the resulting AST to find tables/columns, determine the type, and package everything into a `UdiPgpStatment`.

### The Standardized Form (`src/parser/stmt.rs`)

The `UdiPgpStatment` structure holds the results of the parsing.

```rust
// Simplified from src/parser/stmt.rs

use sqlparser::ast::Statement; // The AST type from the sqlparser library
// ... other imports ...
use crate::parser::stmt::{ColumnMetadata, ExpressionType, StmtType};

/// Represents the metadata of a parsed SQL query.
#[derive(Debug, Clone, PartialEq)]
pub struct UdiPgpStatment {
    /// Names of the tables involved (e.g., ["users", "orders"]).
    pub tables: Vec<String>,
    /// Metadata about the columns involved.
    pub columns: Vec<ColumnMetadata>,
    /// The original, raw SQL query string.
    pub query: String,
    /// The parsed Abstract Syntax Tree (AST) from sqlparser.
    pub stmt: Statement,
    /// The determined type of the statement (Supplier, Config, etc.).
    pub stmt_type: StmtType,
    /// Optional: Advanced configuration parsed from comments.
    pub rssd_storage_config: Option</* RSSDStorageConfig type */>,
}

/// Contains metadata about a specific column.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnMetadata {
    /// Name of the column (e.g., "user_id").
    pub name: String,
    /// How the column was derived (e.g., Standard, Function).
    pub expr_type: ExpressionType,
    /// Optional alias (e.g., "uid" in "SELECT user_id AS uid ...").
    pub alias: Option<String>,
    /// Inferred or declared data type (simplified here).
    pub r#type: pgwire::api::Type,
}

/// Enum representing types of query UDI-PGP will receive.
#[derive(Debug, Clone, PartialEq)]
pub enum StmtType {
    Driver,        // Simulated command
    Config,        // UDI-PGP configuration change
    Introspection, // Querying UDI-PGP internal state
    Supplier,      // Query for a backend tool
}
// ... other related enums like ExpressionType ...
```

This structure clearly defines the fields where the parser stores the extracted information like table names, column details, the original query, the detailed AST, and the crucial `stmt_type`.

### Extracting Tables and Columns (`src/parser/tables.rs`, `src/parser/columns.rs`)

These files contain helper functions that specifically traverse the AST (the `Statement` structure from `sqlparser`) to find all the table names mentioned in `FROM` or `JOIN` clauses and all the column names mentioned in `SELECT` lists, `WHERE` clauses, etc. They handle complexities like aliases, subqueries, and different expression types. We won't dive deep into their code here, but they are essential for populating the `tables` and `columns` fields of the `UdiPgpStatment`.

### Determining Statement Type (`src/parser/mod.rs`)

A key part of the parser's job is figuring out the `StmtType`. The logic looks something like this (simplified):

```rust
// Simplified logic from determine_statement_type in src/parser/mod.rs

fn determine_statement_type(
    query: &str,
    is_config_query: bool, // Already checked if it's SET udi_pgp_...
    is_introspection_query: bool, // Already checked if FROM udi_pgp_...
) -> StmtType {
    if check_if_query_is_from_driver(query) {
        // Does it look like a common command from psql, DBeaver, etc.?
        // (e.g., "SHOW TIME ZONE;", "SET search_path = ...")
        StmtType::Driver
    } else if is_config_query {
        // Is it a specific `SET udi_pgp_...` command?
        StmtType::Config
    } else if is_introspection_query {
        // Is it querying tables starting with "udi_pgp_"?
        StmtType::Introspection
    } else {
        // If none of the above, assume it's for a backend supplier
        StmtType::Supplier
    }
}

// Helper function to check for common driver commands
fn check_if_query_is_from_driver(query: &str) -> bool {
    // Uses a list of common keywords/patterns found in driver queries
    // e.g., "standard_conforming_strings", "pg_catalog.pg_type", "commit", "start transaction"
    // Returns true if the query matches these patterns
    // ... implementation details ...
    false // Placeholder
}
```
This tiered checking allows UDI-PGP to correctly categorize the query's purpose.

## Conclusion

The SQL Parser (`UdiPgpQueryParser`) is a critical component in UDI-PGP. It acts like a translator and analyst, taking raw SQL query strings and converting them into a structured `UdiPgpStatment`. This statement contains vital information like the tables, columns, and the overall type of the query (Supplier, Config, Introspection, or Driver). This structured information is essential for the [UdiPgpProcessor](03_udipgpprocessor_.md) to understand the query's intent and route it correctly. Without the parser, UDI-PGP wouldn't be able to make sense of the SQL commands sent by the client.

Now that we've seen how UDI-PGP understands queries asking for *external* data (Supplier queries) or *internal* configuration (Config queries), let's explore how it handles queries asking about *itself* – the Introspection queries.

Next up: [Chapter 7: Introspection Backend](07_introspection_backend_.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)