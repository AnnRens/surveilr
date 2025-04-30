# Chapter 1: Configuration (UdiPgpConfig)

Welcome to the Universal Data Infrastructure PostgreSQL Wire Proxy (UDI-PGP) tutorial! Before we dive into the powerful things UDI-PGP can do, we need to understand how to tell it *what* to do. That's where configuration comes in.

## What's the Big Idea? Setting the Stage

Imagine you're setting up a new game server for you and your friends. Before anyone can join, you need to decide things like:
*   What's the server's address (so people can find it)?
*   Who is allowed to join (usernames/passwords)?
*   What game map or mode should it run?

UDI-PGP is similar. It acts as a gateway, pretending to be a PostgreSQL database, but actually routing your SQL queries to other tools (like `osquery`). Before it can start listening for connections and routing queries, it needs instructions.

This set of instructions is handled by the **`UdiPgpConfig`**. Think of it as the main **settings panel** or **instruction manual** for the UDI-PGP server.

## Meet `UdiPgpConfig`: The Instruction Manual

`UdiPgpConfig` holds all the essential settings UDI-PGP needs to operate. Key pieces of information include:

1.  **Listening Address (`addr`):** Where should the UDI-PGP server listen for incoming connections from PostgreSQL clients (like `psql`)? This is like the game server's address (e.g., `127.0.0.1:5555`).
2.  **Suppliers:** What are the backend tools UDI-PGP should talk to? Each backend is called a "Supplier". You define *which* tools (e.g., `osquery`), *how* to connect to them (locally or remotely via SSH), and potentially specific configurations for them (like ATC files for `osquery`). You can define multiple suppliers, each with a unique name. Think of this like choosing which game modes are available on your server. We'll learn more about suppliers in [Chapter 4: SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md).
3.  **Authentication (`auth`):** Who is allowed to connect to *this* UDI-PGP server and access specific suppliers? You define usernames and passwords. This is like the player list or password for your game server. Authentication details are often defined *per supplier*.
4.  **Operational Settings:** Things like where to expose health check (`health`) and performance metrics (`metrics`) endpoints, which are useful for monitoring the server itself.
5.  **Admin Database:** A path to a local SQLite database file (`admin-state-fs-path`) used by UDI-PGP to store its own operational state and query logs.

Without a valid configuration, UDI-PGP wouldn't know where to listen, who to talk to, or who to let in.

## How to Give UDI-PGP its Instructions

There are two main ways to provide configuration to UDI-PGP:

1.  **Command-Line Arguments (CLI):** For very simple setups, you can specify settings directly when you run the `surveilr udi pgp` command using flags like `-a` (address), `-u` (username), `-p` (password), `-i` (supplier ID), etc.

    ```bash
    # Example using CLI flags from the README
    surveilr udi pgp -a 127.0.0.1:5555 -u john -p doe -i supplier-one osquery local
    ```
    This tells UDI-PGP to listen on `127.0.0.1:5555`, allow user `john` with password `doe`, and set up one `osquery` supplier named `supplier-one` running locally. CLI flags are great for quick tests but can become cumbersome for complex setups with many suppliers.

2.  **Configuration Files (Recommended):** For anything more than a basic setup, using a configuration file is much cleaner and more manageable. UDI-PGP supports configuration files written in **JSON** or **Nickel** (`.ncl`). When you provide a configuration file using the `-c` flag, UDI-PGP ignores most other CLI flags and uses the file as the single source of truth.

    ```bash
    # Example using a Nickel configuration file
    surveilr udi pgp -c ./my_config.ncl
    ```
    This tells UDI-PGP to load all its settings from the `my_config.ncl` file.

Let's focus on configuration files, as they are more powerful.

## Anatomy of a Configuration File (Nickel Example)

Nickel is a configuration language that's often easier to write and maintain than JSON, especially for larger configurations. Here's a *simplified* example of what a `my_config.ncl` file might look like:

```nickel
# my_config.ncl
{
  # The main configuration block
  config = {
    # Where UDI-PGP listens for connections
    addr = "127.0.0.1:5555",

    # Optional: Where to expose metrics and health endpoints
    metrics = "127.0.0.1:9091",
    health = "127.0.0.1:9092",

    # Where UDI-PGP stores its internal state
    admin-state-fs-path = "./my-udi-admin.db",

    # Define the backend suppliers
    suppliers = {
      # Supplier 1: Named "local-osquery"
      "local-osquery" = {
        type = "osquery",     # Use the osquery tool
        mode = "local",       # Run osquery commands on the same machine
        # Define who can connect to THIS supplier
        auth = [
          { username = "admin", password = "secretpassword" },
        ],
      },
      # You could define more suppliers here...
      # "remote-server" = { ... }
    },
  }
  # We include schema validation (magic happens here!)
  | import "udi_pgp_schema.ncl" # Assumes schema file exists
}

```

Let's break this down:

*   **`config = { ... }`**: This is the main container for all UDI-PGP settings.
*   **`addr`**: Specifies the listen address (`IP:PORT`). PostgreSQL clients will connect here.
*   **`metrics` / `health`**: Optional addresses for monitoring endpoints.
*   **`admin-state-fs-path`**: Path to the SQLite database file for UDI-PGP's internal use.
*   **`suppliers = { ... }`**: This is a dictionary where you define each backend supplier.
*   **`"local-osquery" = { ... }`**: Defines a supplier named `local-osquery`. When connecting with `psql`, you'd use this name as the database name (e.g., `psql -d local-osquery ...`).
*   **`type = "osquery"`**: Tells UDI-PGP this supplier uses the `osquery` tool.
*   **`mode = "local"`**: Specifies that `osquery` commands should be run locally on the same machine where UDI-PGP is running.
*   **`auth = [ ... ]`**: A list of users allowed to access *this specific supplier*. Here, only the user `admin` with password `secretpassword` can query `local-osquery`.

Using a file like this makes it easy to see your entire setup at a glance and manage multiple suppliers cleanly.

## Behind the Scenes: Loading the Configuration

What happens when you run `surveilr udi pgp -c ./my_config.ncl`?

1.  **Read File:** UDI-PGP reads the content of `my_config.ncl`.
2.  **(If Nickel) Parse & Convert:** Because it's a `.ncl` file, UDI-PGP uses its internal Nickel processing logic (found in `src/config/nickel.rs`) to understand the Nickel syntax. It validates the configuration against an internal schema (to catch errors early!) and then converts the Nickel configuration into standard JSON format internally. This JSON isn't usually saved permanently but is used for the next step.
3.  **(If JSON or after Nickel conversion) Deserialize:** UDI-PGP takes the JSON data (either directly from a `.json` file or after converting from `.ncl`) and parses it into the internal `UdiPgpConfig` Rust structure (defined in `src/config/mod.rs`). This structured data is then used throughout the application.

Here's a simplified view of the process:

```mermaid
sequenceDiagram
    participant User
    participant UDI_PGP_CLI as UDI-PGP CLI
    participant ConfigLoader as Config Loader
    participant FileSystem
    participant NickelParser as Nickel Parser (Optional)
    participant JSONParser as JSON Parser
    participant ConfigStruct as UdiPgpConfig Struct

    User->>UDI_PGP_CLI: run `surveilr udi pgp -c my_config.ncl`
    UDI_PGP_CLI->>ConfigLoader: Start loading config from 'my_config.ncl'
    ConfigLoader->>FileSystem: Read 'my_config.ncl'
    FileSystem-->>ConfigLoader: Return file content
    alt Nickel File (.ncl)
        ConfigLoader->>NickelParser: Parse Nickel content
        NickelParser-->>ConfigLoader: Return intermediate JSON
        ConfigLoader->>JSONParser: Parse JSON content
    else JSON File (.json)
        ConfigLoader->>JSONParser: Parse JSON content
    end
    JSONParser-->>ConfigLoader: Return structured data
    ConfigLoader->>ConfigStruct: Populate UdiPgpConfig struct
    ConfigStruct-->>UDI_PGP_CLI: Configuration ready!
    UDI_PGP_CLI->>User: Server starts with loaded config...
```

The key Rust structure holding the configuration looks something like this (simplified):

```rust
// Simplified from src/config/mod.rs

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
// ... other imports

// Represents a single backend supplier
#[derive(Debug, Clone, Deserialize)]
pub struct Supplier {
    pub supplier_type: SupplierType, // e.g., Osquery
    pub mode: UdiPgpModes,          // e.g., local, remote
    // ... other fields like ssh_targets, auth
    pub auth: Vec<Auth>,
}

// Represents the entire configuration
#[derive(Debug, Clone, Deserialize)]
pub struct UdiPgpConfig {
    addr: SocketAddr, // The main listening address
    pub metrics: Option<SocketAddr>,
    pub health: Option<SocketAddr>,
    pub suppliers: HashMap<String, Supplier>, // Map of supplier name -> supplier config
    pub admin_state_fs_path: PathBuf,
    // ... other fields
}

impl UdiPgpConfig {
    // Tries to load configuration from a file (JSON or Nickel)
    pub fn try_from_file<P: AsRef<Path>>(path: P) -> UdiPgpResult<UdiPgpConfig> {
        // ... logic to detect extension (.json or .ncl)
        // ... calls internal functions to parse JSON or Nickel
        // ... returns the populated UdiPgpConfig struct
    }
    // ... other helper methods
}
```

This `UdiPgpConfig` object, once loaded, becomes the central reference point for settings within UDI-PGP.

## Dynamic Updates: Changing Settings on the Fly

UDI-PGP also supports changing *some* configuration settings *while it's running*! This is done by sending special SQL `SET` commands through a connected `psql` client. For example, you can add or update supplier definitions without restarting the proxy.

```sql
-- Example from README to update/add a supplier using Nickel syntax
SET udi_pgp_serve_ncl_supplier = '{ my-new-supplier = { type = "osquery", mode = "local", auth = [{ username = "newuser", password = "newpass" }] } }';
```

This is a more advanced feature. The changes are managed internally by the [State Manager](08_state_manager_.md), ensuring the running server uses the updated settings.

## Conclusion

You've learned about `UdiPgpConfig`, the essential instruction manual for UDI-PGP. It defines where the server listens, what backend suppliers it uses, who can connect, and other operational details. While you can use command-line flags for simple cases, configuration files (especially Nickel) are the recommended way to manage your setup. UDI-PGP reads these files, validates them, and loads the settings into an internal structure to guide its behavior.

Now that we know how to *configure* UDI-PGP, let's see how it actually *starts up* and handles the initial connection and authentication process.

Next up: [Chapter 2: Startup & Authentication (UdiPgpStartupHandler)](02_startup___authentication__udipgpstartuphandler__.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)