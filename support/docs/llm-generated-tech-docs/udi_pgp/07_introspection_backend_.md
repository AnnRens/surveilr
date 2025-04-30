# Chapter 7: Introspection Backend

In [Chapter 6: SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md), we learned how UDI-PGP takes a raw SQL query string and translates it into a structured format (`UdiPgpStatment`), understanding which tables, columns, and query *type* (Supplier, Config, Introspection, Driver) are involved.

This is great for sending queries to backend tools (Suppliers) or changing UDI-PGP's settings (Config). But what if you just want to ask UDI-PGP about *itself*? For example:
*   "What suppliers are currently configured and running?"
*   "What address is UDI-PGP listening on right now?"
*   "Can I see a log of the queries that have been executed recently?"

You need a way to peek inside UDI-PGP's current operational state.

## The Problem: Asking UDI-PGP About Itself

Imagine UDI-PGP is like a busy mail sorting facility (the [UdiPgpProcessor](03_udipgpprocessor_.md)) routing packages (SQL queries) to different delivery trucks (the [SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md)). You, as the supervisor, might want to ask the facility manager:
*   "Which delivery routes (suppliers) are active today?"
*   "What's the facility's main address (listening address)?"
*   "Where's the logbook of packages processed (query history)?"

You're not sending a package *through* the system; you're asking about the system's *status*. UDI-PGP needs a mechanism to answer these internal questions.

## Meet the Status Report Department: The Introspection Backend

UDI-PGP has a special internal component designed specifically for answering questions about its own state: the **Introspection Backend**.

Think of it as the facility's **"Status Report Department"** or **"Internal Affairs Desk"**. When a query comes in that isn't meant for an external supplier but is asking about UDI-PGP's configuration or operational logs, the [UdiPgpProcessor](03_udipgpprocessor_.md) directs it here.

This department doesn't talk to external tools like `osquery`. Instead, it consults UDI-PGP's internal records – specifically, an **internal SQLite database** file (remember the `admin-state-fs-path` setting from [Chapter 1: Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md)? That's the file!).

## How to Use It: Querying Special Tables

The beauty of the Introspection Backend is that you interact with it using the same tool you use for everything else: **SQL queries**!

The Introspection Backend exposes UDI-PGP's internal state through special "tables" that you can query using standard `SELECT` statements. These tables usually have names starting with `udi_pgp_`.

Here are some key introspection tables:

1.  **`udi_pgp_supplier`**: Shows information about the suppliers currently configured and managed by UDI-PGP.
2.  **`udi_pgp_config`**: Displays core configuration settings UDI-PGP is currently using, like listening address, monitoring ports, etc.
3.  **`udi_pgp_observe_query_exec`**: Provides a log of executed queries, including start/end times, status, and any error messages (useful for debugging!).

Let's try querying them (assuming you're connected via `psql` or another SQL client):

**Example 1: List all configured suppliers**

```sql
SELECT * FROM udi_pgp_supplier;
```

*   **What happens:** The [SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md) identifies this query targets a table starting with `udi_pgp_` and marks it as `Introspection` type. The [UdiPgpProcessor](03_udipgpprocessor_.md) routes it to the Introspection Backend. The backend runs this *exact SQL query* against its internal SQLite database and returns the results.
*   **Output (Example):** You might see rows describing suppliers like `local-osquery` or `webserver-osquery` that you defined in your configuration, showing their type (`osquery`), mode (`local`/`remote`), etc.

**Example 2: Check the current configuration**

```sql
SELECT * FROM udi_pgp_config;
```

*   **What happens:** Similar to above, this goes to the Introspection Backend, which queries the SQLite database.
*   **Output (Example):** You'll see rows showing the main listening address (`addr`), the `metrics` and `health` ports (if configured), the path to the admin database itself, and the UDI-PGP version.

**Example 3: View recent query logs**

```sql
SELECT query_id, query_text, exec_status, exec_start_at
FROM udi_pgp_observe_query_exec
ORDER BY exec_start_at DESC
LIMIT 10;
```

*   **What happens:** Again, routed to the Introspection Backend and executed against the SQLite database.
*   **Output (Example):** You'll get a list of the last 10 queries processed by UDI-PGP, showing their unique ID, the SQL text, whether they succeeded or failed, and when they started.

It's just like querying a regular database, but the data comes from UDI-PGP's internal operational records!

## Under the Hood: How Introspection Queries are Handled

Let's trace the path of an introspection query like `SELECT * FROM udi_pgp_config;`:

1.  **Client Sends Query:** Your `psql` client sends the SQL string to UDI-PGP.
2.  **Processor Receives:** The [UdiPgpProcessor](03_udipgpprocessor_.md) gets the query.
3.  **Parser Analyzes:** The processor asks the [SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md) to analyze the query.
4.  **Parser Identifies Type:** The parser sees the table name `udi_pgp_config`. It recognizes this special prefix and sets the `stmt_type` in the resulting `UdiPgpStatment` to `Introspection`.
5.  **Processor Routes:** The processor receives the `UdiPgpStatment`, checks the `stmt_type`, and sees it's `Introspection`. It knows *not* to send this to a backend supplier. Instead, it calls its internal `handle_introspection` function.
6.  **Introspection Backend Takes Over:** The `handle_introspection` function uses an instance of the `IntrospectionBackend`.
7.  **Query Internal DB:** The `IntrospectionBackend` takes the *original SQL query string* (`SELECT * FROM udi_pgp_config;`) and executes it directly against the connection to the internal SQLite database (`admin-state-fs-path`).
8.  **Get Results:** The SQLite database returns the rows matching the query.
9.  **Format Results:** The `IntrospectionBackend` formats these rows into the PostgreSQL wire protocol format.
10. **Return to Client:** The formatted results are sent back to your `psql` client.

### Visualizing the Flow

Here's a simplified sequence diagram:

```mermaid
sequenceDiagram
    participant Client
    participant Processor as UdiPgpProcessor
    participant Parser as UdiPgpQueryParser
    participant Introspection as IntrospectionBackend
    participant SQLiteDB as Internal SQLite DB

    Client->>Processor: SELECT * FROM udi_pgp_config;
    Processor->>Parser: parse("SELECT * FROM udi_pgp_config;")
    Parser-->>Processor: Parsed Statement (Type: Introspection)
    Processor->>Introspection: handle_introspection(Statement)
    Note over Introspection, SQLiteDB: IntrospectionBackend uses connection to SQLite DB defined in config
    Introspection->>SQLiteDB: Execute("SELECT * FROM udi_pgp_config;")
    SQLiteDB-->>Introspection: Return Rows (Config Data)
    Introspection->>Introspection: Format Rows for PostgreSQL
    Introspection-->>Processor: Formatted Results
    Processor-->>Client: Send Results
```

## Code Dive: A Peek Inside

Let's look at the key code pieces involved.

**1. Routing in the Processor (`src/processor/query_handler/mod.rs`)**

When the processor handles a query (`do_query`), it checks the statement type determined by the parser. If it's `Introspection`, it calls `handle_introspection`.

```rust
// Simplified from UdiPgpProcessor's query handling logic
// found in src/processor/query_handler/simple.rs

impl UdiPgpProcessor {
    async fn do_query<'a, C>(/* ... */) -> PgWireResult<Vec<Response<'a>>> {
        // ... other setup ...

        // 1. Parse the query (gets stmt_type)
        let mut statement = UdiPgpQueryParser::parse(query, false)?;

        // 2. Check the type and Route!
        let response = match statement.stmt_type {
            StmtType::Config => { /* ... handle config ... */ }
            StmtType::Driver => { /* ... handle driver ... */ }
            StmtType::Supplier => { /* ... handle supplier ... */ }

            // --> Here's the Introspection case! <--
            StmtType::Introspection => {
                // Call the specific handler for introspection queries
                self.handle_introspection(&statement, &query_id).await?
            }
        };

        Ok(vec![response])
        // ... error handling ...
    }

    // This function actually calls the IntrospectionBackend
    async fn handle_introspection<'a>(
        &self,
        stmt: &UdiPgpStatment,
        _session_id: &Uuid,
    ) -> PgWireResult<Response<'a>> {
        // Get the path to the admin DB from the current config
        let config = self.read_config().await?;
        // Create an IntrospectionBackend instance connected to that DB
        let introspection =
            IntrospectionBackend::new(&config.admin_state_fs_path)
                .map_err(|err| /* ... error handling ... */)?;
        // Ask the backend to execute the query
        introspection.do_query(stmt)
    }
}
```

This code shows how the processor identifies an `Introspection` query and passes it off to the `IntrospectionBackend`.

**2. The Introspection Backend (`src/introspection/mod.rs`)**

This struct holds the connection to the internal SQLite database.

```rust
// Simplified from src/introspection/mod.rs

use std::{path::PathBuf, sync::{Arc, Mutex}};
use rusqlite::Connection; // For SQLite interaction
use crate::parser::stmt::UdiPgpStatment;
use pgwire::api::results::Response;
use pgwire::error::PgWireResult;

pub struct IntrospectionBackend {
    // Holds a thread-safe connection to the SQLite database
    conn: Arc<Mutex<Connection>>,
}

impl IntrospectionBackend {
    // Creates a new backend instance connected to the specified DB file
    pub fn new(path: &PathBuf) -> Result<Self, rusqlite::Error> {
        // Open a connection to the SQLite file
        let conn = Connection::open(path)?;
        Ok(IntrospectionBackend {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    // Executes the introspection query against the SQLite DB
    pub fn do_query<'a>(&self, stmt: &UdiPgpStatment) -> PgWireResult<Response<'a>> {
        // Lock the connection for safe access
        let conn = self.conn.lock().unwrap();

        // Prepare the *original* SQL query string against the SQLite DB
        let mut sqlite_stmt = conn
            .prepare(&stmt.query) // Uses the raw query!
            .map_err(|e| /* ... error handling ... */)?;

        // Get column information (schema) from the SQLite statement
        let schema = Arc::new(self.row_desc_from_stmt(&sqlite_stmt, /* format */)?);

        // Execute the query against SQLite
        sqlite_stmt.query(())
            .map(|sqlite_rows| {
                // Encode the SQLite results into PostgreSQL format
                let pg_row_stream = self.encode_row_data(sqlite_rows, schema.clone());
                // Package into a response for the client
                Response::Query(QueryResponse::new(schema, pg_row_stream))
            })
            .map_err(|e| /* ... error handling ... */)
    }

    // Helper function to get schema from SQLite results (Simplified explanation)
    fn row_desc_from_stmt(/* ... */) -> PgWireResult<Vec<FieldInfo>> {
        // Looks at the SQLite result columns and figures out their names/types
        // Returns PostgreSQL-compatible FieldInfo descriptions
        todo!() // Simplified
    }

    // Helper function to encode SQLite rows into PostgreSQL format (Simplified explanation)
    fn encode_row_data(/* ... */) -> impl Stream<Item = PgWireResult<DataRow>> {
        // Takes rows from SQLite and converts each value
        // into the binary format PostgreSQL clients expect
        todo!() // Simplified
    }
}
```

This code highlights the core logic: the `IntrospectionBackend` is initialized with the database path, and its `do_query` method simply executes the provided SQL statement directly against that internal SQLite database, formatting the results afterward.

## Conclusion

You've learned about the **Introspection Backend**, UDI-PGP's internal "Status Report Department." It allows you to query the proxy's current state – its configuration, active suppliers, and query history – using standard SQL commands against special tables like `udi_pgp_config`, `udi_pgp_supplier`, and `udi_pgp_observe_query_exec`.

These queries are identified by the parser, routed by the processor, and executed by the `IntrospectionBackend` against an internal SQLite database defined in your configuration. This provides a powerful and convenient way to understand how UDI-PGP is operating without needing separate monitoring tools for basic status checks.

The Introspection Backend *reads* the state from the internal database. But how does that state get *updated*? How does UDI-PGP manage changes to configuration or log new query entries safely, especially when multiple things might be happening at once?

Next up: [Chapter 8: State Manager](08_state_manager_.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)