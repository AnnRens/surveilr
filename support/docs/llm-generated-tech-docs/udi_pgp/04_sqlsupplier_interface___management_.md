# Chapter 4: SqlSupplier Interface & Management

In [Chapter 3: UdiPgpProcessor](03_udipgpprocessor_.md), we saw how the `UdiPgpProcessor` acts like a central dispatcher, figuring out what kind of SQL query you sent (Configuration, Introspection, Driver Simulation, or Supplier Query) and routing it accordingly.

But what happens when it's a "Supplier Query"? How does the processor actually talk to the backend tool like `osquery` or maybe even a `bash` script? And how can UDI-PGP support different *types* of backend tools without getting messy?

That's where the **`SqlSupplier` Interface & Management** system comes in.

## The Problem: Talking to Different Tools

Imagine UDI-PGP is like a project manager building a house. The manager knows *what* needs to be done (install plumbing, wire electricity, paint walls), but they don't do the work themselves. They hire specialist contractors: a plumber, an electrician, a painter.

Similarly, UDI-PGP knows it needs to execute SQL queries, but the *actual execution* is done by external tools (like `osquery`). What if you want UDI-PGP to talk not just to `osquery`, but also to a custom script, or maybe another tool in the future? UDI-PGP needs a standard way to communicate with any of these "specialist contractors" without needing to know the specific, intricate details of how each one works internally.

## The Solution: A Standard Contract (`SqlSupplier` Trait)

To solve this, UDI-PGP uses a concept called a **Trait** (which is like an "Interface" or a "Contract" in other programming languages). It defines a standard set of rules or capabilities that any backend tool must follow if it wants to work with UDI-PGP. This contract is called the `SqlSupplier` trait.

Think of the `SqlSupplier` trait as a **standard job description** for any specialist contractor (backend tool) UDI-PGP might hire.

### The Job Description (`SqlSupplier` Trait)

This "job description" specifies what tasks any supplier *must* be able to perform. Here's a simplified look at the `SqlSupplier` trait definition in Rust:

```rust
// Simplified from src/sql_supplier/mod.rs

use async_trait::async_trait;
use pgwire::api::results::FieldInfo; // Used for describing column names/types
use crate::{error::UdiPgpResult, parser::stmt::UdiPgpStatment, Row}; // Our custom types
use crate::config::{Supplier, SupplierType}; // Config types

// This trait defines the "contract" for all SQL Suppliers
#[async_trait]
pub trait SqlSupplier {
    // Task 1: Tell us your name (e.g., "osquery-local-instance-1")
    fn name(&self) -> &str;

    // Task 2: Tell us your type (e.g., Osquery, Bash)
    fn supplier_type(&self) -> SupplierType;

    // Task 3: Get ready to potentially update your settings later
    fn update(&mut self, supplier: Supplier) -> UdiPgpResult<()>;

    // Task 4: Know how to create a new instance of yourself (like a template)
    fn generate_new(&self, supplier: Supplier) -> UdiPgpResult<SqlSupplierType>;

    // Task 5: Provide schema information (column names and types) for a query
    async fn schema(&mut self, stmt: &mut UdiPgpStatment) -> UdiPgpResult<Vec<FieldInfo>>;

    // Task 6: Execute the actual SQL query and return the results
    async fn execute(&mut self, stmt: &UdiPgpStatment) -> UdiPgpResult<Vec<Vec<Row>>>;

    // ... other helper methods might exist ...
}

// A helper type to represent any kind of SqlSupplier
pub type SqlSupplierType = Box<dyn SqlSupplier + Send + Sync>;
```

Let's break down the key tasks (methods) in this job description:

*   `name()`: Each specific supplier instance needs a unique name (like `my-local-osquery`).
*   `supplier_type()`: What kind of tool is this? (`Osquery`, `Bash`, etc.).
*   `update()`: Allows changing the supplier's settings while UDI-PGP is running.
*   `generate_new()`: Provides a way to create *new* suppliers of the same type based on configuration.
*   `schema()`: Before running a query, the client often needs to know the column names and data types it will get back. This method provides that information.
*   `execute()`: This is the most important task! It takes the parsed SQL query ([UdiPgpStatment](06_sql_parser__udipgpqueryparser___udipgpstatment__.md)) and actually runs it using the backend tool, returning the data as rows.

Any tool wanting to be a UDI-PGP backend must provide code that fulfills *all* these requirements. For example, there would be an `OsquerySupplier` that implements `SqlSupplier`, and maybe a `BashSupplier` that also implements `SqlSupplier`, each with its own specific logic for `execute`, `schema`, etc.

## Managing the Specialists: Factory and Manager

Okay, so we have a standard job description (`SqlSupplier` trait) and different specialists (like `OsquerySupplier`) who follow it. But how does UDI-PGP actually *find* and *manage* these specialists based on your configuration? Two components help here:

1.  **`UdiPgpSupplierFactory` (The Recruiter/Hiring Agency):**
    *   **Role:** Knows *how to create* instances of different supplier *types*.
    *   **Analogy:** Think of a hiring agency that keeps a list of blueprints or instructions for building different kinds of specialists. When the project manager needs a new "Osquery" specialist, the agency knows exactly how to construct one based on the specific requirements (like local vs. remote, authentication details).
    *   **How it works:** Different backend implementations (like the `osquery` one) "register" themselves with the factory when UDI-PGP starts. They provide a function that the factory can call later to create new instances of that specific type.

    ```rust
    // Simplified concept from src/sql_supplier/admin.rs

    use crate::config::Supplier;
    use crate::error::UdiPgpResult;
    use crate::sql_supplier::SqlSupplierType; // The boxed trait type
    use std::collections::HashMap;

    // The factory holds functions to create suppliers
    #[derive(Debug, Clone, Default)]
    pub struct UdiPgpSupplierFactory {
        // Maps supplier type name (e.g., "osquery") to its creation function
        list: HashMap<String, fn(supplier: Supplier) -> UdiPgpResult<SqlSupplierType>>,
    }

    impl UdiPgpSupplierFactory {
        pub fn new() -> Self { /* ... */ }

        // How different backends tell the factory how to build them
        pub fn register(
            &mut self,
            supplier_type: &str, // e.g., "osquery"
            // The function that creates an instance of this type
            generate_new_fn: fn(supplier: Supplier) -> UdiPgpResult<SqlSupplierType>,
        ) {
            self.list.insert(supplier_type.to_string(), generate_new_fn);
        }

        // Used internally to create a supplier instance when needed
        pub(crate) fn create_supplier(&self, config: &Supplier) -> UdiPgpResult<SqlSupplierType> {
            // Find the right creation function based on config.supplier_type
            // Call that function with the specific config details
            // Return the newly created supplier instance
            // ... implementation details ...
            todo!() // Placeholder
        }
    }
    ```
    This factory doesn't manage the *active* suppliers, it just knows *how to build* them when asked.

2.  **`AdminSupplier` (The Project Manager):**
    *   **Role:** Manages the collection of *currently active* supplier instances that were requested in the [Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md). It uses the `UdiPgpSupplierFactory` to create these instances. It also handles adding/removing suppliers if the configuration changes dynamically.
    *   **Analogy:** The project manager keeps track of which contractors (plumber, electrician) are currently working on the house project. If the project scope changes (e.g., adding a new bathroom), the manager uses the hiring agency (Factory) to get a new plumber if needed and updates their list of active contractors.
    *   **How it works:** The `AdminSupplier` holds a map where the key is the supplier name (e.g., `"local-osquery"`) and the value is the actual, running instance of the supplier (like an `OsquerySupplier` object). When the `UdiPgpProcessor` needs to send a query to `"local-osquery"`, it asks the `AdminSupplier` for that specific instance.

    ```rust
    // Simplified from src/sql_supplier/admin.rs

    use crate::sql_supplier::{SqlSupplierMap, SqlSupplierType}; // Map type
    use crate::config::UdiPgpConfig;
    use crate::error::UdiPgpResult;
    use std::sync::Arc;
    use tokio::sync::{Mutex, RwLock}; // For safe concurrent access

    #[derive(Debug, Clone)]
    pub struct AdminSupplier {
        // Reference to the factory to create new suppliers
        factory: Arc<RwLock<UdiPgpSupplierFactory>>,
        // The list of currently active suppliers (Name -> Instance)
        // Arc<Mutex<...>> allows safe sharing and modification across tasks
        suppliers: Arc<RwLock<SqlSupplierMap>>,
    }

    impl AdminSupplier {
        pub fn new(suppliers: SqlSupplierMap, factory: UdiPgpSupplierFactory) -> Self {
            // ... initialize ...
            Self {
                 factory: Arc::new(RwLock::new(factory)),
                 suppliers: Arc::new(RwLock::new(suppliers)),
            }
        }

        // Find a specific, active supplier instance by its name/identifier
        pub async fn supplier(&self, identifier: &str) -> UdiPgpResult<Arc<Mutex<SqlSupplierType>>> {
            let suppliers_map = self.suppliers.read().await; // Read the current list safely
            match suppliers_map.get(identifier) {
                Some(supplier_instance) => Ok(supplier_instance.clone()), // Found it!
                None => {
                    // Error: No supplier with this name is currently active
                    Err(/* ... error handling ... */)
                }
            }
        }

        // Update the list of active suppliers based on new configuration
        pub async fn update(&mut self, new_config: &UdiPgpConfig) -> UdiPgpResult<()> {
            let mut current_suppliers = self.suppliers.write().await; // Lock for writing
            let factory = self.factory.read().await;

            // 1. Remove suppliers that are no longer in the new config
            // ... logic to find and remove ...

            // 2. Add or update suppliers based on the new config
            for (id, new_supplier_config) in &new_config.suppliers {
                if current_suppliers.contains_key(id) {
                    // Update existing supplier (call its `update` method)
                    // ... logic to get supplier and call update ...
                } else {
                    // Add new supplier: Use the factory!
                    let creation_func = factory.list.get(&new_supplier_config.supplier_type.to_string())
                        .ok_or(/* Error: Unknown supplier type */)?;
                    let new_supplier = creation_func(new_supplier_config.clone())?;
                    current_suppliers.insert(id.clone(), Arc::new(Mutex::new(new_supplier)));
                }
            }
            Ok(())
        }
    }
    ```
    The `AdminSupplier` is the bridge between the overall configuration and the actual running backend instances.

## Putting it Together: The Flow

Let's trace how a query gets to the right backend specialist:

1.  **Configuration:** You define a supplier in your `config.ncl` (or via CLI), e.g., `my-osquery = { type = "osquery", mode = "local", ... }`.
2.  **Startup:**
    *   UDI-PGP starts. The `osquery` backend code registers its creation function with the global `UdiPgpSupplierFactory`.
    *   The main `run` function reads your config.
    *   It creates an `AdminSupplier`.
    *   The `AdminSupplier` looks at your config, sees `"my-osquery"`. It asks the `UdiPgpSupplierFactory` to create an `"osquery"` type supplier using the provided config details.
    *   The factory calls the registered `osquery` creation function.
    *   A new `OsquerySupplier` instance is created and stored inside the `AdminSupplier`'s map under the name `"my-osquery"`.
3.  **Connection & Query:**
    *   You connect using `psql -d my-osquery ...`.
    *   Authentication succeeds ([Chapter 2: Startup & Authentication (UdiPgpStartupHandler)](02_startup___authentication__udipgpstartuphandler__.md)).
    *   You send a query: `SELECT * FROM users;`
4.  **Processing ([Chapter 3: UdiPgpProcessor](03_udipgpprocessor_.md)):**
    *   The `UdiPgpProcessor` receives the query.
    *   It parses the query and sees it's a `Supplier` type query.
    *   It knows you connected to the database (supplier) named `"my-osquery"`.
5.  **Execution:**
    *   The `UdiPgpProcessor` asks the `AdminSupplier`: "Give me the supplier instance for `my-osquery`".
    *   The `AdminSupplier` looks in its map and returns the active `OsquerySupplier` instance it created at startup.
    *   The `UdiPgpProcessor` calls the `execute` method on *that specific instance*, passing the parsed query.
    *   The `OsquerySupplier`'s `execute` method runs the necessary `osqueryi` command locally.
    *   Results come back from `osquery`.
    *   The `OsquerySupplier` formats the results into the expected `Vec<Vec<Row>>` format.
    *   The results are passed back through the Processor to the client.

### Visualizing the Query Flow

```mermaid
sequenceDiagram
    participant Client
    participant Processor as UdiPgpProcessor
    participant Admin as AdminSupplier
    participant Factory as UdiPgpSupplierFactory
    participant OsquerySup as OsquerySupplier (Instance)
    participant OsqueryTool as osquery Tool

    Note over Client, OsqueryTool: Initial Setup (Config -> Factory -> Admin -> Instance) happens at startup.

    Client->>Processor: SELECT * FROM users; (Connected to 'my-osquery')
    Processor->>Admin: Get supplier("my-osquery")
    Admin-->>Processor: Return OsquerySupplier instance
    Processor->>OsquerySup: execute(Parsed Query)
    OsquerySup->>OsqueryTool: Run query command
    OsqueryTool-->>OsquerySup: Return results (e.g., JSON)
    OsquerySup->>OsquerySup: Format results to Rows
    OsquerySup-->>Processor: Return Vec<Vec<Row>>
    Processor-->>Client: Send formatted results
```

This system makes UDI-PGP extensible. To add support for a new backend tool (say, `MagicTool`), someone just needs to:
1.  Create a `MagicToolSupplier` struct that implements the `SqlSupplier` trait.
2.  Register a function to create `MagicToolSupplier` instances with the `UdiPgpSupplierFactory`.
3.  Users can then define suppliers of `type = "magictool"` in their configuration!

## Conclusion

You've learned about the core mechanism UDI-PGP uses to interact with diverse backend tools like `osquery`. The `SqlSupplier` trait acts as a standard contract or job description. Implementations like `OsquerySupplier` fulfill this contract. The `UdiPgpSupplierFactory` knows how to create different types of suppliers, and the `AdminSupplier` manages the active instances based on the configuration, providing them to the `UdiPgpProcessor` when needed. This design keeps UDI-PGP flexible and allows new backend types to be added more easily.

So far, we've focused mainly on suppliers running locally. But what if the tool you want to query is on a different machine?

Next up: [Chapter 5: Remote Access](05_remote_access_.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)