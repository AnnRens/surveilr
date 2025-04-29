# Chapter 8: State Manager

Welcome to the final chapter of the UDI-PGP tutorial! In [Chapter 7: Introspection Backend](07_introspection_backend_.md), we saw how you can query UDI-PGP's internal state, like its current configuration or query logs, by selecting from special `udi_pgp_` tables. That backend *reads* the state from an internal SQLite database.

But how does that state get *updated*? How does UDI-PGP handle changes, like when you update the configuration using a `SET` command, or when it needs to record a new query in the log? And crucially, how does it do this safely when multiple things might be happening at once?

## The Problem: Managing Shared Information Safely

Imagine UDI-PGP as a busy kitchen. Several cooks (different parts of UDI-PGP like authentication, query processing) need to access and sometimes update shared resources:
*   The main recipe book (the [Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md)).
*   The order log (observability logs of queries).

What happens if two cooks try to update the same recipe in the book at the exact same moment? Or if one cook tries to read the recipe while another is halfway through changing it? You might end up with a corrupted recipe or incorrect information!

UDI-PGP faces a similar challenge. The [UdiPgpStartupHandler](02_startup___authentication__udipgpstartuphandler__.md) needs to read the configuration to check passwords. The [UdiPgpProcessor](03_udipgpprocessor_.md) needs to read the configuration to find the right supplier and might need to *update* the configuration if it receives a `SET udi_pgp_...` command. The logging system needs to constantly *add* entries to the query log.

Doing this without coordination is risky. UDI-PGP needs a central authority to manage these shared resources safely and consistently.

## Meet the Head Chef: The State Manager

The **State Manager** is UDI-PGP's "Head Chef" or central coordinator for shared information. Its job is to manage access to the shared, mutable (changeable) state, primarily:

1.  **`UdiPgpConfig`**: The application's main configuration.
2.  **Observability Logs (`QueryLogEntryMap`)**: The in-memory record of ongoing and recently completed queries.

It ensures that reads and updates happen in an orderly fashion, preventing conflicts and keeping the data consistent.

**Analogy:** Think of the State Manager as the keeper of a single, official logbook (or database) in a busy office. Instead of everyone scribbling in the book whenever they want, they send a request slip (a "message") to the keeper. The keeper processes these requests one by one, updating the logbook correctly. When someone needs the latest information, they ask the keeper for a copy of the relevant page.

## How it Works: Asynchronous Message Passing

The State Manager achieves coordination using an **asynchronous message-passing system**. Here's the idea:

1.  **No Direct Access:** Other components (like the Processor or Auth Handler) don't directly touch the shared `UdiPgpConfig` or logs held by the State Manager.
2.  **Sending Messages:** When a component needs to read or update the state, it creates a **message** describing its request (e.g., "Give me the config," "Add this supplier," "Log this event").
3.  **Mailbox (Tokio Channel):** It sends this message into a special asynchronous mailbox, technically a **Tokio MPSC (Multi-Producer, Single-Consumer) channel**. Think of it as dropping a request slip into the Head Chef's inbox. Many components can send messages (Multi-Producer).
4.  **Dedicated Task:** The State Manager runs as its own dedicated background task (like the Head Chef staying in their office). It continuously checks its inbox (the channel) for new messages.
5.  **One Message at a Time:** It pulls out messages one by one and processes them in the order they arrive (Single-Consumer). This ensures that updates happen sequentially and don't interfere with each other.
6.  **Updating State & Database:** When processing an update message (like `InsertSupplier`), the State Manager modifies its internal copy of the state (e.g., the `UdiPgpConfig`). Crucially, it also **persists** important changes to the **admin SQLite database** (the file specified by `admin-state-fs-path`). This makes the changes durable and visible to the [Introspection Backend](07_introspection_backend_.md).
7.  **Responding (if needed):** If the message was a request for data (like `ReadConfig`), the State Manager sends the requested information back to the original component using another temporary channel (a `oneshot` channel) included in the request message.

This message-passing approach prevents race conditions and ensures that everyone works with consistent information.

## Example Flow: Updating a Supplier via `SET` Command

Let's trace how the State Manager handles a configuration update:

1.  **Client Sends `SET`:** You run `SET udi_pgp_serve_ncl_supplier = '{ my-new-supplier = {...} }';` in `psql`.
2.  **Processor Handles:** The [UdiPgpProcessor](03_udipgpprocessor_.md) receives the query. The [SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md) identifies it as a `Config` type query. The Processor's `handle_config` function is called.
3.  **Processor Sends Message:** The Processor extracts the new supplier details. Instead of directly changing any configuration object, it creates a `Message::InsertSupplier("my-new-supplier", supplier_details)` message. It sends this message to the State Manager using its channel sender (`config_tx.send(...)`).
4.  **State Manager Receives:** The State Manager task, waiting in its loop, receives the `InsertSupplier` message from its channel receiver (`rx.recv().await`).
5.  **State Manager Updates State:** It acquires a lock on its internal `UdiPgpConfig` object, adds `"my-new-supplier"` to the `suppliers` map, and releases the lock.
6.  **State Manager Updates DB:** It then calls its internal `update_suppliers` method, which connects to the SQLite database and updates the `udi_pgp_supplier` table to reflect the new supplier configuration.
7.  **Processor Responds:** The Processor, having sent the message, eventually gets confirmation (or an error) and sends an "OK" response back to the `psql` client.

The configuration is now updated both in the running state (managed by the State Manager) and in the persistent database, all done safely via message passing.

## Example Flow: Logging a Query

1.  **Query Starts:** A new query arrives and starts processing. The tracing system creates a "span" to track this query.
2.  **Logging Sends Messages:** The custom tracing layer (`UdiPgpTracingLayer` in `src/observability/mod.rs`) automatically sends messages to the State Manager:
    *   `Message::AddLogEntry { log: initial_entry, span_id: ... }`: When the span is created.
    *   `Message::UpdateLogEntry { span_id: ..., msg: UpdateLogEntry::StartTime(...) }`: When the query enters execution.
    *   `Message::UpdateLogEntry { span_id: ..., msg: UpdateLogEntry::Event(...) }`: If notable events occur during execution.
    *   `Message::UpdateLogEntry { span_id: ..., msg: UpdateLogEntry::EndTime(...) }`: When the query finishes.
3.  **State Manager Receives:** The State Manager receives these messages.
4.  **State Manager Updates In-Memory Log:** It updates an entry in its internal `log_entries` map (a `HashMap<Id, QueryLogEntry>`) corresponding to the query's `span_id`.
5.  **State Manager Updates DB (on EndTime):** When it receives the `EndTime` update, it knows the query is complete. It takes the final `QueryLogEntry` from its map and calls `self.insert_query_log` to write the full record to the `udi_pgp_observe_query_exec` table in the SQLite database.

## Under the Hood: Code and Sequence

Let's look at the key parts involved.

### Sequence Diagram: Handling `InsertSupplier`

This diagram shows how the Processor tells the State Manager to add a supplier:

```mermaid
sequenceDiagram
    participant Processor as UdiPgpProcessor
    participant Channel as Tokio MPSC Channel
    participant StateMgr as State Manager Task
    participant InternalCfg as Internal UdiPgpConfig (Mutexed)
    participant SQLiteDB as Admin SQLite DB

    Processor->>Channel: Send(Message::InsertSupplier("id", details))
    StateMgr->>Channel: Receive Message
    StateMgr->>InternalCfg: Lock Config
    StateMgr->>InternalCfg: Add/Update Supplier("id", details)
    InternalCfg-->>StateMgr: Config Updated
    StateMgr->>SQLiteDB: update_suppliers(Updated Config)
    SQLiteDB-->>StateMgr: DB Updated
    Note over Processor, SQLiteDB: Processor continues, potentially waiting for async operation confirmation if needed.
```

### Key Code Locations

**1. State Manager Structure (`src/state/mod.rs`)**

This defines the State Manager, holding the shared state (config, logs) wrapped for safe concurrent access (`Arc<Mutex<...>>`) and the database connection.

```rust
// Simplified from src/state/mod.rs
use std::{collections::HashMap, sync::Arc};
use rusqlite::Connection;
use tokio::sync::{mpsc, Mutex};
use crate::{config::UdiPgpConfig, observability::QueryLogEntryMap};
use self::messages::Message;

pub struct StateManager {
    // Shared configuration, protected by a Mutex
    config: Arc<Mutex<UdiPgpConfig>>,
    // Shared in-memory logs, protected by a Mutex
    log_entries: Arc<Mutex<QueryLogEntryMap>>,
    // Connection to the persistent SQLite database
    conn: Connection,
}

impl StateManager {
    // Initializes the State Manager, opens DB connection, loads initial state
    pub fn init(config: &UdiPgpConfig) -> anyhow::Result<Self> {
        // ... open DB connection, run DDL (admin_ddl) ...
        let connection = Connection::open(&config.admin_state_fs_path)?;
        admin_ddl(&connection)?; // Ensure tables exist
        // ... store initial config in DB ...

        Ok(StateManager {
            config: Arc::new(Mutex::new(config.clone())),
            log_entries: Arc::new(Mutex::new(HashMap::new())),
            conn: connection,
        })
    }
    // ... handle method below ...
}
```

**2. The Message Handling Loop (`src/state/mod.rs`)**

This is the core loop where the State Manager waits for and processes messages.

```rust
// Simplified from handle method in src/state/mod.rs
use self::messages::{Message, UpdateLogEntry};
use tracing::{debug, error, Level};

impl StateManager {
    pub async fn handle(&mut self, mut rx: mpsc::Receiver<Message>) {
        // Get references to the shared state
        let shared_config = &self.config;
        let log_entries = &self.log_entries;

        // Loop forever, waiting for messages
        while let Some(message) = rx.recv().await {
            match message {
                Message::ReadConfig(response_tx) => {
                    let state = shared_config.lock().await; // Lock for reading
                    let state_info = state.clone();
                    // Send the config back to the requester
                    if response_tx.send(state_info).is_err() { /* ... error ... */ }
                }
                Message::InsertSupplier(id, supplier) => {
                    let mut config = shared_config.lock().await; // Lock for writing
                    config.suppliers.insert(id, supplier);
                    // Persist change to DB
                    self.update_suppliers(&config); // Calls DB function
                }
                Message::UpdateCore(metrics, health) => {
                    let mut config = shared_config.lock().await;
                    config.metrics = metrics;
                    config.health = health;
                    self.update_core(&config); // Calls DB function
                }
                Message::AddLogEntry { log, span_id } => {
                    let mut logs = log_entries.lock().await;
                    logs.entry(span_id).or_insert(log);
                }
                Message::UpdateLogEntry { span_id, msg } => {
                    let mut logs = log_entries.lock().await;
                    if let Some(entry) = logs.get_mut(&span_id) {
                         match msg {
                            UpdateLogEntry::StartTime(t) => entry.exec_start_at = Some(t),
                            UpdateLogEntry::Event(event, level) => {
                                // ... add event, maybe update error message ...
                            }
                            UpdateLogEntry::EndTime(t) => {
                                entry.exec_finish_at = Some(t);
                                // Persist completed log to DB
                                self.insert_query_log(entry);
                                // Also update SET query status if applicable
                                self.update_udi_pgp_set_record(entry);
                            }
                        }
                    }
                }
                Message::CreateConfigQueryLog { /* ... details ... */ } => {
                    // Persist details about the SET command to DB
                    self.create_udi_pgp_set_record(/* ... */);
                }
                // ... other message types ...
            }
        }
    }
}
```

**3. Example Message Definition (`src/state/messages.rs`)**

This shows the structure of the messages sent between components.

```rust
// Simplified from src/state/messages.rs
use std::net::SocketAddr;
use tokio::sync::oneshot;
use tracing::{span, Level};
use crate::{
    config::{Supplier, UdiPgpConfig},
    observability::{log_entry::QueryLogEntry, QueryLogEntryMap},
};

// Represents an update to a log entry
pub enum UpdateLogEntry {
    StartTime(String),
    EndTime(String),
    Event(String, Level),
}

// Represents messages sent TO the State Manager
pub enum Message {
    // Config Updates
    UpdateCore(Option<SocketAddr>, Option<SocketAddr>),
    InsertSupplier(String, Supplier),

    // Config Reads
    ReadConfig(oneshot::Sender<UdiPgpConfig>), // Sender to reply back

    // Log Updates
    AddLogEntry { log: QueryLogEntry, span_id: span::Id },
    UpdateLogEntry { span_id: span::Id, msg: UpdateLogEntry },
    CreateConfigQueryLog { /* ... details ... */ },

    // Log Reads
    ReadLogEntries(oneshot::Sender<QueryLogEntryMap>), // Sender to reply back
}
```

**4. Database Interaction (`src/state/database.rs`)**

This file contains the functions the State Manager calls to interact with the SQLite database (using the `rusqlite` crate).

```rust
// Simplified example from src/state/database.rs
use crate::{config::UdiPgpConfig, observability::log_entry::QueryLogEntry};
use common::execute_sql; // Helper macro
use rusqlite::Connection;
use tracing::debug;

// Macro defines a function insert_supplier(...)
execute_sql!(
    insert_supplier,
    "INSERT INTO udi_pgp_supplier (...) VALUES (...) ...",
    // ... parameters ...
);

// Macro defines a function upsert_udi_pgp_observe_query_exec(...)
execute_sql!(
    upsert_udi_pgp_observe_query_exec,
    "INSERT INTO udi_pgp_observe_query_exec (...) VALUES (...) ON CONFLICT(...) DO UPDATE SET ...",
    // ... parameters ...
);

impl StateManager {
    // Called by handle() after updating internal config
    pub fn update_suppliers(&self, config: &UdiPgpConfig) {
        let conn = &self.conn;
        // ... clear existing suppliers in DB ...
        for (id, supplier) in &config.suppliers {
            // ... serialize complex fields like auth, ssh_targets to JSON ...
            insert_supplier(conn, /* ... parameters ... */)
                .expect("Failed to insert suppliers");
        }
        debug!("Inserting suppliers into DB was succesful");
    }

    // Called by handle() when a query log entry is finished
    pub fn insert_query_log(&self, entry: &QueryLogEntry) {
        let conn = &self.conn;
        // ... determine status, serialize complex fields ...
        upsert_udi_pgp_observe_query_exec(conn, /* ... parameters ... */)
            .expect("Failed to insert log");
        debug! {"Inserted log successfully"};
    }
    // ... other DB interaction functions (update_core, set records) ...
}
```

## Conclusion

The **State Manager** is the central nervous system for UDI-PGP's shared configuration and operational logs. By using an asynchronous message-passing system built on Tokio channels, it ensures that concurrent requests to read or update state are handled safely and sequentially. It acts as the single source of truth for the running configuration and logs, processing requests one by one. Furthermore, it persists important state changes (like configuration updates and completed query logs) to the internal SQLite database, making the state durable and accessible via the [Introspection Backend](07_introspection_backend_.md). This robust mechanism is key to UDI-PGP's stability and consistency.

---

This concludes our journey through the core components of UDI-PGP! We've covered:
1.  How to define the proxy's behavior with [Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md).
2.  How clients connect and get authenticated with the [Startup & Authentication (UdiPgpStartupHandler)](02_startup___authentication__udipgpstartuphandler__.md).
3.  How incoming queries are routed by the central [UdiPgpProcessor](03_udipgpprocessor_.md).
4.  The standard contract for backend tools: [SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md).
5.  How UDI-PGP connects to tools on other machines via [Remote Access](05_remote_access_.md).
6.  How SQL commands are understood by the [SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md).
7.  How to query UDI-PGP's own status using the [Introspection Backend](07_introspection_backend_.md).
8.  And finally, how shared state is safely managed and persisted by the [State Manager](08_state_manager_.md).

We hope this tutorial has given you a solid foundation for understanding and using the Universal Data Infrastructure PostgreSQL Wire Proxy. Happy querying!

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)