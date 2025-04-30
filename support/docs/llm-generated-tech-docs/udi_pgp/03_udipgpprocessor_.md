# Chapter 3: The Central Dispatcher (UdiPgpProcessor)

In the previous chapter, [Startup & Authentication (UdiPgpStartupHandler)](02_startup___authentication__udipgpstartuphandler__.md), we saw how UDI-PGP acts like a security guard, checking credentials before letting a client connect. But what happens *after* you're authenticated and start sending SQL queries? Who takes those queries and decides what to do with them?

Meet the **`UdiPgpProcessor`**.

## The Problem: Where Do Queries Go?

Imagine you successfully connected to UDI-PGP using `psql`. Now you want to run some queries:

1.  Maybe you want to see which tables `osquery` provides: `SELECT * FROM osquery_tables;`
2.  Maybe you need to change a UDI-PGP setting on the fly: `SET udi_pgp_serve_ncl_supplier = '{...}';`
3.  Or perhaps your client tool sends standard PostgreSQL commands like `SET search_path = '"$user", public';`

These are very different kinds of requests! The first one needs to go to the actual backend tool (the "Supplier", like `osquery`). The second one needs to change UDI-PGP's own configuration. The third one is just standard database chatter that UDI-PGP needs to handle gracefully to keep the client happy.

How does UDI-PGP know the difference and send each query to the right place? It needs a central coordinator.

## `UdiPgpProcessor`: The Call Center Operator

Think of the `UdiPgpProcessor` as the main dispatch operator in a busy call center. When a call (an SQL query) comes in *after* the initial security check (authentication), the operator's job is:

1.  **Listen:** Receive the incoming query.
2.  **Understand:** Figure out what the caller (the query) wants. Is it a request for a specific department (Supplier)? Is it a request about the call center itself (Configuration/Introspection)? Or is it a standard procedural question (Driver Simulation)?
3.  **Route:** Connect the call to the correct department or handle it directly if it's a simple procedural matter.

The `UdiPgpProcessor` is this central engine. It takes the SQL query received from the authenticated client, analyzes it, and directs it to the appropriate internal handler.

## Types of Queries Handled

The `UdiPgpProcessor` categorizes incoming queries into four main types:

1.  **Supplier Queries:** These are the "real" queries intended for the backend tool (like `osquery`, `bash`, etc.) that you configured as a Supplier in [Chapter 1: Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md).
    *   *Example:* `SELECT pid, name, cmdline FROM processes WHERE name = 'chrome';` (Assuming you connected to an `osquery` supplier).
    *   *Action:* Routed to the specific [SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md) component for that backend.

2.  **Configuration Queries:** These are special `SET` commands used to modify UDI-PGP's own configuration *while it's running*.
    *   *Example:* `SET udi_pgp_serve_ncl_supplier = '{ my-new-supplier = { ... } }';`
    *   *Action:* Handled internally, often involving communication with the [State Manager](08_state_manager_.md) to update the running configuration.

3.  **Introspection Queries:** These queries ask UDI-PGP about *itself* – its status, logs, or internal state. They usually query special tables starting with `udi_pgp_`.
    *   *Example:* `SELECT * FROM udi_pgp_config_logs;`
    *   *Action:* Routed to the [Introspection Backend](07_introspection_backend_.md), which reads data from UDI-PGP's internal admin database.

4.  **Driver Simulation Queries:** Many PostgreSQL clients and tools send standard setup or informational commands that UDI-PGP needs to respond to, even though they don't directly map to a backend Supplier. UDI-PGP simulates responses for these common commands.
    *   *Example:* `SET search_path = '"$user", public';`, `SHOW TIME ZONE;`, `BEGIN;`, `COMMIT;`
    *   *Action:* Handled directly by the `UdiPgpProcessor` by returning predefined, standard PostgreSQL responses. This keeps the client tool working smoothly.

## How It Works: The Query Lifecycle (After Authentication)

Let's follow a query after you've successfully connected:

1.  **Client Sends Query:** You type `SELECT name FROM users;` into your `psql` client and hit Enter.
2.  **Query Arrives:** UDI-PGP receives the raw SQL string.
3.  **Processor Takes Over:** The `UdiPgpProcessor` gets the query string.
4.  **Parsing:** It uses the [SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md) to analyze the SQL syntax and understand its structure. This parser also determines the likely *type* of the query (Supplier, Config, Introspection, or Driver).
5.  **Type Check & Routing:** The `UdiPgpProcessor` looks at the parsed statement and its determined type:
    *   "Ah, this is a `SELECT` statement that doesn't match any internal UDI-PGP patterns. It must be a **Supplier Query**."
6.  **Dispatch:** It routes the parsed query to the correct handler. In this case, it finds the active [SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md) for the database/supplier you connected to (e.g., `local-osquery`).
7.  **Execution:** The Supplier handler executes the query against the actual backend tool (e.g., runs the `osquery` command).
8.  **Response:** The Supplier handler gets the results back from the tool.
9.  **Encoding:** The `UdiPgpProcessor` (or the handler it called) formats the results into the PostgreSQL wire protocol format that the client understands.
10. **Client Receives Results:** Your `psql` client displays the list of usernames.

If the query had been `SET udi_pgp_serve_ncl_supplier = '...'`, then in step 5, the Processor would identify it as a **Config Query** and route it to its internal configuration handling logic instead of a Supplier.

## Under the Hood: Code Glimpse

Let's peek at how this routing logic looks in the code.

### Initialization (`src/lib.rs`)

When UDI-PGP starts, the main `run` function initializes the `UdiPgpProcessor`. It gives the processor access to the communication channel for the [State Manager](08_state_manager_.md) (to read/update config) and the map of available [SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md) instances.

```rust
// Simplified from src/lib.rs
use crate::processor::UdiPgpProcessor;
use crate::state::StateManager;
use crate::sql_supplier::{SqlSupplierMap, admin::UdiPgpSupplierFactory};
use tokio::sync::mpsc; // For communication channels
use pgwire::api::MakeHandler; // Trait for creating handlers per connection

// ... other imports ...

pub async fn run(config: &UdiPgpConfig, suppliers: SqlSupplierMap) -> anyhow::Result<()> {
    // Channel to talk to the State Manager
    let (tx, rx) = mpsc::channel(32);
    // ... start StateManager ...

    // ... setup authentication handler (UdiPgpStartupHandler) ...

    // Get the factory for creating suppliers (needed for admin tasks)
    let factory = FACTORY().lock().await;

    // Create the Processor!
    let processor = UdiPgpProcessor::init(
        tx.clone(),       // Give it the channel to the State Manager
        factory.clone(),  // Give it the supplier factory
        suppliers         // Give it the initial map of suppliers
    ).await?;

    // ... start TCP listener ...

    loop {
        // ... accept connections ...
        let (connection, _) = listener.accept().await?;
        let authenticator_ref = authenticator.clone();
        // Create a processor instance for *this* connection
        let processor_ref = processor.make();
        tokio::spawn(async move {
            // process_socket uses authenticator first, then the processor
            process_socket(
                connection,
                None,
                authenticator_ref, // For startup/auth
                processor_ref.clone(), // For handling queries!
                processor_ref, // For connection cleanup
            )
            .await
        });
        // ...
    }
}
```

This code sets up the main `UdiPgpProcessor` instance, which holds the necessary tools (config access, supplier map). The `processor.make()` part creates a lightweight copy or reference for each new client connection, ensuring requests are handled correctly.

### Query Handling Entry Point (`src/processor/query_handler/simple.rs`)

When a simple query (like one sent directly from `psql`) arrives after authentication, a method like `do_query` in the `SimpleQueryHandler` implementation for `UdiPgpProcessor` is called.

```rust
// Simplified from src/processor/query_handler/simple.rs
use crate::{
    parser::{stmt::StmtType, UdiPgpQueryParser}, // Parser and Statement Type
    processor::UdiPgpProcessor,
};
use async_trait::async_trait;
use pgwire::{
    api::{query::SimpleQueryHandler, results::Response, ClientInfo}, // PGWire traits
    error::PgWireResult,
};
use uuid::Uuid; // For generating unique IDs for logging

#[async_trait]
impl SimpleQueryHandler for UdiPgpProcessor {
    async fn do_query<'a, C>(
        &self,
        client: &mut C, // Info about the connected client
        query: &'a str, // The raw SQL query string
    ) -> PgWireResult<Vec<Response<'a>>>
    where
        C: ClientInfo + Unpin + Send + Sync,
    {
        let query_id = Uuid::new_v4(); // Generate a unique ID for this query
        // ... logging setup ...

        // 1. Parse the query
        let mut statement = UdiPgpQueryParser::parse(query, false)?;
        // The parser also determines the StmtType

        // 2. Check the type and Route!
        let response = match statement.stmt_type {
            StmtType::Config => {
                // Call internal handler for configuration changes
                self.handle_config(&statement, &query_id).await?
            }
            StmtType::Driver => {
                // Call internal handler for simulated driver commands
                self.handle_driver(query.to_string())?
            }
            StmtType::Supplier => {
                // Call internal handler for backend supplier queries
                self.handle_supplier(client, &mut statement, &query_id).await?
            }
            StmtType::Introspection => {
                // Call internal handler for UDI-PGP internal queries
                self.handle_introspection(&statement, &query_id).await?
            }
        };

        // 3. Return the response (or responses)
        Ok(vec![response])
        // ... error handling ...
    }
}
```

This code clearly shows the core logic:
1.  Parse the query using the [SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md). The parser conveniently tags the resulting `UdiPgpStatment` with a `StmtType`.
2.  Use a `match` statement on the `statement.stmt_type`.
3.  Call the appropriate internal `handle_...` function based on the type. Each of these functions contains the specific logic for that query category (updating config, simulating responses, querying the backend supplier, or querying internal state).

### Visualizing the Flow

Here's a simplified sequence diagram showing the `UdiPgpProcessor` routing a query:

```mermaid
sequenceDiagram
    participant Client
    participant UDI_PGP as UDI-PGP (Listener)
    participant Processor as UdiPgpProcessor
    participant Parser as UdiPgpQueryParser
    participant Handler as Appropriate Handler (e.g., Supplier)

    Client->>UDI_PGP: SQL Query (e.g., "SELECT * FROM users")
    UDI_PGP->>Processor: Handle Query("SELECT * FROM users")
    Processor->>Parser: Parse("SELECT * FROM users")
    Parser-->>Processor: Parsed Statement (Type: Supplier)
    Processor->>Processor: Check Statement Type (It's Supplier)
    Processor->>Handler: handle_supplier(Parsed Statement)
    Handler-->>Processor: Results (Rows/Data)
    Processor->>UDI_PGP: Encode Results
    UDI_PGP-->>Client: Formatted Results
```

## Conclusion

The `UdiPgpProcessor` is the heart of UDI-PGP's request handling after authentication. It acts as the central dispatcher, receiving SQL queries, using the [SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md) to understand their intent (Config, Driver, Introspection, or Supplier), and routing them to the correct internal component. This ensures that queries meant for backend tools reach them, configuration changes are applied correctly, internal status can be queried, and standard client commands are handled gracefully.

Now that we understand how queries are routed, let's dive deeper into how UDI-PGP manages and interacts with the actual backend tools – the Suppliers.

Next up: [Chapter 4: SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)