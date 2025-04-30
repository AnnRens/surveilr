# Chapter 5: Remote Access

In [Chapter 4: SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md), we learned how UDI-PGP uses a standard contract (the `SqlSupplier` trait) to talk to different backend tools, like `osquery`, running on the *same* machine as UDI-PGP itself.

But what if the tool you need to query isn't running locally? What if your `osquery` agent is on a completely different server across the network? How can UDI-PGP securely send your query over there, run it, and bring back the results?

This is where **Remote Access** comes in.

## The Problem: Reaching Distant Servers

Imagine you're running UDI-PGP on your laptop, but you need to check the running processes on several production web servers using `osquery`. Your `psql` client is connected to UDI-PGP on your laptop, but the actual `osquery` commands need to run on those remote web servers.

UDI-PGP needs a way to bridge this gap securely and efficiently. It can't just send commands over the open internet – that would be insecure!

## The Solution: Secure Couriers (SSH and `xxh`)

UDI-PGP acts like a secure dispatch service for your SQL queries. When a query is destined for a remote machine, UDI-PGP uses secure methods to:

1.  **Establish a Secure Connection:** Like setting up a private, encrypted tunnel or hotline to the remote server. This is primarily done using **SSH (Secure Shell)**.
2.  **Deliver the Command:** Send the query (translated into the appropriate command for the backend tool, like `osqueryi --json "SELECT ..."`) through the secure tunnel.
3.  **Execute the Command:** Run the command on the remote server.
4.  **Collect the Results:** Gather the output from the command on the remote server.
5.  **Return the Results:** Bring the results back through the secure tunnel to UDI-PGP, which then formats them for your `psql` client.

UDI-PGP uses two main tools for this "secure courier" job:

*   **`SshTunnelAccess`:** This is UDI-PGP's built-in way to manage standard SSH connections. It can create secure tunnels to remote hosts specified in your configuration, execute commands, and handle the communication. Think of it as the standard, reliable courier using established secure routes (SSH).
*   **`xxh`:** This is an external tool that UDI-PGP can *also* leverage. `xxh` (which stands for "xxh shell") is particularly good at running specific shells or commands (like `osquery`) on remote machines seamlessly, often installing necessary components on the fly. Think of `xxh` as a specialized courier optimized for delivering and running specific types of packages (commands) very efficiently.

## Configuring Remote Suppliers

How do you tell UDI-PGP that a supplier is remote? You do it in the [Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md), just like for local suppliers, but with a few key differences:

```nickel
# Simplified remote supplier config in my_config.ncl
{
  config = {
    # ... other settings like addr, admin-state-fs-path ...
    suppliers = {
      # Supplier named "webserver-osquery"
      "webserver-osquery" = {
        type = "osquery",  # Still uses osquery
        mode = "remote",   # <-- IMPORTANT: Tells UDI-PGP this is remote!

        # List of target servers for this supplier
        ssh_targets = [
          # Target 1: user@host:port,identifier
          "admin@192.168.1.101:22,server1",
          # Target 2: Another server
          "deploy@app.example.com:2222,server2",
          # You can list multiple targets
        ],

        # Authentication for connecting *to UDI-PGP* for this supplier
        auth = [
          { username = "analyst", password = "secure_password" },
        ],
      },
      # ... maybe other suppliers ...
    },
  }
  | import "udi_pgp_schema.ncl"
}
```

Let's break down the important parts for remote access:

*   **`mode = "remote"`**: This flag explicitly tells UDI-PGP that this supplier involves remote execution.
*   **`ssh_targets = [ ... ]`**: This is a list of strings, each defining a remote target server.
    *   The format is typically `"user@hostname:port,identifier"`.
    *   `user`: The username to log in as on the remote machine via SSH.
    *   `hostname`: The address or name of the remote server.
    *   `port`: The SSH port on the remote server (often 22, but can be different like 2222). The port is optional and defaults to 22 if omitted.
    *   `identifier`: A unique name you give to this specific target (e.g., `server1`, `server2`). This allows UDI-PGP to potentially manage connections to multiple targets within the same supplier definition, although often you might just have one target per supplier entry.
*   **SSH Keys:** Crucially, for SSH connections to work seamlessly (without password prompts interrupting the flow), the machine running UDI-PGP must have its SSH keys configured correctly to allow access to the target `user@hostname`. This usually involves having your private key (`~/.ssh/id_rsa` or similar) available and potentially added to an `ssh-agent`, as mentioned in the project's README. UDI-PGP relies on the underlying system's SSH setup.

When you connect with `psql -d webserver-osquery ...`, UDI-PGP knows it needs to use SSH (or potentially `xxh`) to reach the hosts listed in `ssh_targets`.

## How it Works: A Remote Query's Journey

Let's follow a query destined for our remote `webserver-osquery` supplier:

1.  **Connect:** You connect: `psql -h 127.0.0.1 -p 5555 -U analyst -d webserver-osquery`
2.  **Authenticate:** UDI-PGP's [Startup & Authentication (UdiPgpStartupHandler)](02_startup___authentication__udipgpstartuphandler__.md) checks your `analyst`/`secure_password` against the `auth` block in the config. Success!
3.  **Send Query:** You run: `SELECT pid, name FROM processes LIMIT 5;`
4.  **Process Query:** The [UdiPgpProcessor](03_udipgpprocessor_.md) receives the query, parses it, and sees it's a `Supplier` query for `webserver-osquery`.
5.  **Identify Mode:** The Processor checks the configuration for `webserver-osquery` and sees `mode = "remote"`.
6.  **Find Target(s):** It gets the list of `ssh_targets` (e.g., `"admin@192.168.1.101:22,server1"`).
7.  **Get Remote Handler:** The Processor asks the [SqlSupplier Interface & Management](04_sqlsupplier_interface___management_.md) system for the handler associated with `webserver-osquery`. This might be a specific `OsqueryRemoteSupplier` instance.
8.  **Establish Connection:** The `OsqueryRemoteSupplier` takes the first target (`server1`). It uses either:
    *   **`SshTunnelAccess`:** To establish a secure SSH connection to `admin@192.168.1.101` on port `22`, using the system's SSH keys.
    *   **`XxhSession`:** To potentially start an `xxh` session with `admin@192.168.1.101`, ensuring `osquery` is available in that remote shell environment.
9.  **Execute Remotely:** The handler sends the appropriate command (e.g., `osqueryi --json "SELECT pid, name FROM processes LIMIT 5;"`) through the established secure channel (SSH or `xxh`). The command runs *on* `192.168.1.101`.
10. **Receive Results:** The output (likely JSON) from the command on the remote server is captured and sent back through the secure channel.
11. **Format & Return:** The `OsqueryRemoteSupplier` receives the raw output, parses it, formats it into PostgreSQL-compatible rows, and hands it back to the Processor.
12. **Display:** The Processor sends the formatted rows back to your `psql` client, which displays the results.

If there were multiple `ssh_targets`, UDI-PGP might run the query on each target sequentially or concurrently, depending on the specific implementation, and potentially aggregate the results.

## Under the Hood: Code Glimpse

Let's peek at the components involved.

### Sequence Diagram: Remote Query Execution

This diagram shows the simplified flow using SSH:

```mermaid
sequenceDiagram
    participant Client
    participant Processor as UdiPgpProcessor
    participant RemoteSup as Remote Supplier (e.g., OsqueryRemote)
    participant SshAccess as SshTunnelAccess
    participant RemoteHost as Remote Server (SSH)

    Client->>Processor: SQL Query (for remote supplier)
    Processor->>RemoteSup: execute(Parsed Query)
    Note over RemoteSup, SshAccess: RemoteSup gets target details (user@host) from config
    RemoteSup->>SshAccess: Establish SSH Connection(user@host)
    SshAccess->>RemoteHost: SSH Handshake (using system keys)
    RemoteHost-->>SshAccess: Connection Established
    SshAccess-->>RemoteSup: Session Handle
    Note over RemoteSup, SshAccess: RemoteSup formulates command (e.g., osqueryi ...)
    RemoteSup->>SshAccess: execute_command(Session, "osqueryi ...")
    SshAccess->>RemoteHost: Send command via SSH
    RemoteHost->>RemoteHost: Run osqueryi command
    RemoteHost-->>SshAccess: Return command output (JSON)
    SshAccess-->>RemoteSup: Raw Results (JSON string)
    RemoteSup->>RemoteSup: Parse JSON, Format Rows
    RemoteSup-->>Processor: Formatted Results (Rows)
    Processor-->>Client: Send Results
    RemoteSup->>SshAccess: Close SSH Connection (eventually)
```

### Key Code Areas

1.  **Parsing SSH Targets (`src/remote_access/mod.rs`):**
    UDI-PGP needs to understand the `"user@host:port,id"` strings from the configuration.

    ```rust
    // Simplified FromStr implementation for UdiPgpSshTarget
    // in src/remote_access/mod.rs

    use std::str::FromStr;
    use crate::error::{UdiPgpError, UdiPgpResult};
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Eq, Clone, Deserialize, Serialize)]
    pub struct UdiPgpSshTarget {
        pub host: String,
        pub port: Option<u16>,
        pub user: String,
        pub id: String,
        // ... other fields like status ...
    }

    impl FromStr for UdiPgpSshTarget {
        type Err = UdiPgpError;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            // Example input: "admin@192.168.1.101:22,server1"

            // 1. Split by comma to separate connection info and id
            let parts: Vec<&str> = s.split(',').collect();
            if parts.len() != 2 { /* ... error handling ... */ }
            let connection_info = parts[0]; // "admin@192.168.1.101:22"
            let id = parts[1].to_owned();      // "server1"

            // 2. Split connection info by '@' to get user
            let (user, host_part) = connection_info.split_once('@')
                .ok_or(/* ... error ... */)?; // user="admin", host_part="192.168.1.101:22"

            // 3. Split host_part by ':' to get host and optional port
            let (host, port_str) = host_part.rsplit_once(':')
                                   .unwrap_or((host_part, "")); // host="192.168.1.101", port_str="22"

            // 4. Parse port if present
            let port = if !port_str.is_empty() {
                Some(port_str.parse().map_err(|_| /* ... error ... */)?)
            } else {
                None // Use default SSH port (22) if not specified
            };

            Ok(Self {
                host: host.to_owned(),
                port,
                user: user.to_owned(),
                id,
                // ... initialize other fields ...
            })
        }
    }
    ```
    This code takes the configuration string and breaks it down into the structured `UdiPgpSshTarget` object, which the remote supplier implementation can then easily use.

2.  **Using SSH (`src/remote_access/session.rs`):**
    The `SshTunnelAccess` component provides the core functionality to connect and run commands.

    ```rust
    // Simplified SshTunnelAccess usage concept
    // (Actual implementation might be inside a specific remote supplier)
    // Refers to concepts in src/remote_access/session.rs

    use crate::remote_access::session::{SshTunnelAccess, SshTunnelSession};
    use crate::remote_access::ssh::key::SshKey; // For SSH keys
    use crate::remote_access::UdiPgpSshTarget; // The parsed target info

    async fn run_remote_command(target: &UdiPgpSshTarget, command_to_run: &str) -> Result<String, String> {
        // Construct the connection string (e.g., "admin@192.168.1.101")
        // Note: Port handling is usually managed internally by the SSH library/config
        let connection_string = format!("{}@{}", target.user, target.host);

        // We might need a dummy keypair for the structure, but the actual
        // authentication often relies on ssh-agent or system config.
        let keypair = SshKey::generate_random().unwrap(); // Simplified

        let access = SshTunnelAccess {
            connection_string,
            keypair,
        };

        // Establish the SSH session (simplified - tunneling not shown here for clarity)
        // The actual `create_tunnel` returns a session *and* a local tunnel address.
        // For simple command execution, we might use a direct session if available.
        // Let's assume a helper that gives us a session directly for this example.
        let session: SshTunnelSession = access.connect_direct().await.map_err(|e| e.to_string())?; // Fictional helper

        // Execute the command over the established session
        let output = session
            .execute_command(command_to_run, vec![]) // Pass command and arguments
            .await
            .map_err(|e| e.to_string())?;

        // Close the session (often handled automatically when `session` goes out of scope)
        // session.close().await.ok();

        Ok(output)
    }
    ```
    This conceptual snippet shows how a remote supplier might use `SshTunnelAccess`: create an access object with connection details, establish a session (perhaps directly or via a tunnel), execute the command using `execute_command`, and get the string output back. The actual implementation in `udi_pgp` might be more complex, potentially involving tunnels created using `create_tunnel`.

3.  **Using `xxh` (`src/remote_access/xxh.rs`):**
    If `xxh` is used (primarily on Unix-like systems), the flow involves creating an `XxhSession`.

    ```rust
    // Simplified XxhSession usage concept
    // Refers to concepts in src/remote_access/xxh.rs (Unix only)
    #[cfg(unix)]
    use crate::remote_access::xxh::{XxhSession, XxhError};
    use crate::remote_access::UdiPgpSshTarget;

    #[cfg(unix)]
    async fn run_remote_command_xxh(target: &UdiPgpSshTarget, command_to_run: &str) -> Result<String, XxhError> {
        // Create a new xxh session for the target user and host
        // This might check/install required xxh components on the remote host
        let session = XxhSession::new(&target.host, &target.user).await?;

        // Execute the command within the xxh remote environment
        let output = session.execute_command(command_to_run).await?;

        Ok(output)
    }
    ```
    This shows how an `XxhSession` can be created for a target. The `execute_command` method then runs the given command string within the specialized `xxh` environment on the remote host. The `xxh` tool itself handles the SSH connection details.

## Conclusion

You've now seen how UDI-PGP extends its reach beyond the local machine using its **Remote Access** capabilities. By configuring suppliers with `mode = "remote"` and specifying `ssh_targets`, you tell UDI-PGP where to send commands. It then acts as a secure courier, using tools like `SshTunnelAccess` (leveraging standard SSH) or potentially `xxh` to establish secure connections, execute commands remotely, and bring back the results. This allows you to manage and query tools like `osquery` across your infrastructure, all from a single `psql` connection to UDI-PGP. Remember that seamless remote access often relies on having your SSH keys correctly configured on the system running UDI-PGP.

We've seen how UDI-PGP receives queries, authenticates users, figures out where queries should go (local or remote), and interacts with backend suppliers. But how does it actually understand the *content* of the SQL query itself?

Next up: [Chapter 6: SQL Parser (UdiPgpQueryParser & UdiPgpStatment)](06_sql_parser__udipgpqueryparser___udipgpstatment__.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)