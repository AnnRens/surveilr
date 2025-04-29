# Chapter 2: Startup & Authentication (UdiPgpStartupHandler)

In [Chapter 1: Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md), we learned how to give UDI-PGP its instructions using configuration files, telling it where to listen, what backend "Suppliers" to use, and who is allowed to connect.

Now, let's see what happens when someone *actually tries* to connect! How does UDI-PGP handle that first knock on the door?

## The Security Guard: Why Authentication Matters

Imagine you've set up UDI-PGP to connect to an important tool like `osquery` on your servers. You don't want just *anyone* to be able to connect and run queries, potentially accessing sensitive information or running disruptive commands. You need a way to check if the person trying to connect is allowed.

This is where **Startup & Authentication** comes in. It's like having a security guard at the main entrance of your office building. Before letting someone in, the guard needs to check their ID badge (credentials) to make sure they are authorized to enter.

Our "security guard" in UDI-PGP is called the **`UdiPgpStartupHandler`**.

## Meet `UdiPgpStartupHandler`: The Gatekeeper

When a PostgreSQL client (like `psql` or a graphical tool like DBeaver) tries to connect to the address UDI-PGP is listening on (which we set in the [Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md)), the `UdiPgpStartupHandler` is the first component it interacts with.

Its main jobs are:

1.  **Mimic PostgreSQL:** It pretends to be a real PostgreSQL server during the initial connection phase. This "startup protocol" involves a back-and-forth conversation to establish the connection.
2.  **Get Credentials:** It asks the client for its username, password, and the "database" it wants to connect to (which, in UDI-PGP, corresponds to a configured Supplier name).
3.  **Check Authorization:** It takes the username and password provided by the client and checks them against the allowed credentials defined in the `UdiPgpConfig` for the specific Supplier the client requested.
4.  **Grant or Deny Access:**
    *   If the credentials are correct for that Supplier, it sends an "Authentication Ok" message back to the client and allows the connection to proceed to the next stage, where actual SQL queries can be processed ([Chapter 3: UdiPgpProcessor](03_udipgpprocessor_.md)).
    *   If the credentials are *incorrect* (wrong password, user not found for that supplier), it sends an error message back and closes the connection, just like the security guard denying entry.

## The Connection Handshake: Step-by-Step

Let's walk through what happens when you try to connect using `psql`, assuming you configured UDI-PGP like in Chapter 1, with a supplier named `local-osquery` requiring username `admin` and password `secretpassword`.

You might run a command like this:

```bash
psql -h 127.0.0.1 -p 5555 -U admin -d local-osquery
```

Here's the conversation between `psql` and `UdiPgpStartupHandler`:

1.  **`psql` -> UDI-PGP:** "Hi, I want to connect. My username is `admin`, and I want to use the database `local-osquery`." (This is the initial "Startup Message").
2.  **UDI-PGP (`UdiPgpStartupHandler`) -> `psql`:** "Okay, I see you want to connect as `admin` to `local-osquery`. Please provide your password." (Sends an `AuthenticationCleartextPassword` request).
3.  **`psql` -> UDI-PGP:** "Here's my password: `secretpassword`." (Sends a "Password Message").
4.  **UDI-PGP (`UdiPgpStartupHandler`):** *Internally:* "Let me check my list (the `UdiPgpConfig`). Does the `local-osquery` supplier allow user `admin` with password `secretpassword`?" *Checks config...* "Yes, it does!"
5.  **UDI-PGP (`UdiPgpStartupHandler`) -> `psql`:** "Authentication successful! Welcome. Here are some server details you might need (like version, encoding)." (Sends `AuthenticationOk` and server parameters).
6.  **Connection Established:** The `UdiPgpStartupHandler`'s job is done for this connection. It hands over control to the [UdiPgpProcessor](03_udipgpprocessor_.md) which will handle the SQL queries `psql` sends next.

If you had provided the wrong password in step 3, then in step 5, UDI-PGP would have sent an error like "Password authentication failed" and closed the connection immediately.

## Under the Hood: How `UdiPgpStartupHandler` Works

Let's peek behind the curtain.

### The Initial Handshake (Sequence Diagram)

This diagram shows the flow we just described:

```mermaid
sequenceDiagram
    participant Client as psql Client
    participant Listener as UDI-PGP Listener
    participant StartupHandler as UdiPgpStartupHandler
    participant Config as UdiPgpConfig (via StateManager)
    participant Processor as Query Processor

    Client->>Listener: Connect (TCP)
    Listener->>StartupHandler: Handle new connection
    Client->>StartupHandler: Startup Message (user='admin', db='local-osquery')
    StartupHandler->>Client: Request Password (AuthenticationCleartextPassword)
    Client->>StartupHandler: Password Message ('secretpassword')
    StartupHandler->>Config: Get expected password for user 'admin', supplier 'local-osquery'
    Config-->>StartupHandler: Return password 'secretpassword'
    alt Credentials OK
        StartupHandler->>Client: AuthenticationOk + Server Parameters
        StartupHandler->>Listener: Handover to Processor
        Listener->>Processor: Start handling queries
    else Credentials WRONG
        StartupHandler->>Client: ErrorResponse (Auth Failed)
        StartupHandler->>Client: Close Connection
    end

```

### Key Code Components

1.  **Creating the Handler (`src/lib.rs`):**
    When UDI-PGP starts, the main `run` function creates an instance of `UdiPgpStartupHandler`. It needs two main things:
    *   An `AuthSource`: This is the component responsible for actually fetching the *expected* password from the configuration. We use `UdiPgpAuthSource`.
    *   A `ServerParameterProvider`: This provides standard PostgreSQL server parameters (like version) back to the client upon successful authentication. We use `UdiPgpParameters`.

    ```rust
    // Simplified from src/lib.rs

    use crate::startup::{UdiPgpAuthSource, UdiPgpParameters, UdiPgpStartupHandler};
    use crate::state::StateManager; // For sending messages to get config
    use crate::processor::UdiPgpProcessor;
    use pgwire::api::MakeHandler;
    use pgwire::tokio::process_socket;
    use std::sync::Arc;
    use tokio::net::TcpListener;
    use tokio::sync::mpsc; // For communication channel with StateManager

    pub async fn run(config: &UdiPgpConfig, suppliers: SqlSupplierMap) -> anyhow::Result<()> {
        // Channel to communicate with the State Manager (which holds the config)
        let (tx, rx) = mpsc::channel(32);
        // ... start StateManager ...

        // Create the authenticator (Startup Handler)
        let authenticator = Arc::new(UdiPgpStartupHandler::new(
            UdiPgpAuthSource::new(tx.clone()), // Give it the channel to ask for config
            UdiPgpParameters::new(),           // Standard server parameters
            tx.clone(),                        // Also needs channel for its own config reads
        ));

        // ... create processor ...
        let listener = TcpListener::bind(config.addr()).await?;
        info!("UDI PGP SQLD listening on {}", config.addr());

        loop {
            // ... select! logic for shutdown and accepting connections ...
            let (connection, _) = listener.accept().await?;
            let authenticator_ref = authenticator.clone();
            // ... processor clone ...
            tokio::spawn(async move {
                // process_socket uses the authenticator for the initial phase
                process_socket(
                    connection,
                    None,
                    authenticator_ref, // Our handler!
                    /* processor for queries */
                    /* processor for cleanup */
                )
                .await
            });
        }
    }
    ```
    This code sets up the `UdiPgpStartupHandler` and tells the underlying network library (`pgwire`) to use it whenever a new client connects.

2.  **Getting the Password (`src/startup.rs` - `UdiPgpAuthSource`):**
    The `UdiPgpAuthSource` implements the `AuthSource` trait. Its job is to find the correct password for a given username and supplier (database name) from the current configuration. It does this by sending a message to the [State Manager](08_state_manager_.md) which holds the latest `UdiPgpConfig`.

    ```rust
    // Simplified from src/startup.rs

    use pgwire::api::auth::{AuthSource, LoginInfo, Password};
    use pgwire::error::PgWireResult;
    use tokio::sync::{mpsc, oneshot}; // For messaging
    use crate::state::messages::Message; // Messages for StateManager
    use crate::config::UdiPgpConfig;
    use crate::error::UdiPgpResult;
    use crate::processor::UdiPgpProcessor; // To extract supplier name

    pub struct UdiPgpAuthSource {
        config_tx: mpsc::Sender<Message>, // Channel TO StateManager
    }

    impl UdiPgpAuthSource {
        pub fn new(tx: mpsc::Sender<Message>) -> Self { Self { config_tx: tx } }

        // Helper to ask StateManager for the current config
        async fn read_config(&self) -> UdiPgpResult<UdiPgpConfig> {
            let (response_tx, response_rx) = oneshot::channel(); // Channel FROM StateManager
            self.config_tx.send(Message::ReadConfig(response_tx)).await?; // Send request
            Ok(response_rx.await?) // Wait for reply
        }
    }

    #[async_trait]
    impl AuthSource for UdiPgpAuthSource {
        async fn get_password(&self, login: &LoginInfo) -> PgWireResult<Password> {
            // Figure out which supplier the client asked for (from the 'database' name)
            let (supplier_id, _) = UdiPgpProcessor::extract_supplier_and_database(login.database())?;
            let user = login.user().unwrap_or_default(); // Get username

            // Ask the State Manager for the current configuration
            let config = self.read_config().await?;

            // Look up the user and password in the config for that specific supplier
            match config.supplier_auth(&supplier_id, user)? {
                Some(auth_info) => Ok(Password::new(None, auth_info.password().as_bytes().to_vec())),
                None => {
                    // User not found for this supplier in config!
                    Err(PgWireError::AuthenticationError("User not found or invalid".into()))
                }
            }
        }
    }
    ```
    This code clearly shows how the authentication connects back to the `UdiPgpConfig` data we discussed in Chapter 1.

3.  **Handling the Startup Flow (`src/startup.rs` - `UdiPgpStartupHandler`):**
    This is the core logic that orchestrates the handshake. It implements the `StartupHandler` trait.

    ```rust
    // Simplified from src/startup.rs

    use pgwire::api::{auth::*, ClientInfo, PgWireConnectionState};
    use pgwire::messages::{startup::Authentication, PgWireBackendMessage, PgWireFrontendMessage};
    use pgwire::error::{PgWireResult, PgWireError};
    use futures::{Sink, SinkExt}; // For sending messages back to client

    #[derive(Debug, Clone, new)]
    pub struct UdiPgpStartupHandler<A: AuthSource, P: ServerParameterProvider> {
        auth_source: A, // Our UdiPgpAuthSource to get passwords
        parameter_provider: P, // To send server info
        config_tx: mpsc::Sender<Message>, // To read config (e.g., check if any suppliers exist)
    }

    #[async_trait]
    impl<V: AuthSource, P: ServerParameterProvider> StartupHandler for UdiPgpStartupHandler<V, P> {
        async fn on_startup<C>( /* ... client and message details ... */) -> PgWireResult<()>
        where
            C: ClientInfo + Sink<PgWireBackendMessage> + Unpin + Send, // Client can receive messages
             /* ... error handling bounds ... */
        {
            match message {
                // 1. Client sent initial Startup message
                PgWireFrontendMessage::Startup(ref startup) => {
                    // ... save client parameters like username, database ...

                    // Ask for password (simple cleartext for now)
                    client.set_state(PgWireConnectionState::AuthenticationInProgress);
                    client.send(PgWireBackendMessage::Authentication(Authentication::CleartextPassword)).await?;
                }
                // 2. Client sent Password message
                PgWireFrontendMessage::PasswordMessageFamily(pwd_msg) => {
                    let received_password = pwd_msg.into_password()?; // Extract password bytes
                    let login_info = LoginInfo::from_client_info(client); // Get user/db info

                    // Ask our AuthSource for the *expected* password from config
                    let expected_password = self.auth_source.get_password(&login_info).await?;

                    // Compare!
                    if expected_password.password() == received_password.password.as_bytes() {
                        // SUCCESS! Finish authentication and send server params
                        finish_authentication(client, &self.parameter_provider).await?;
                    } else {
                        // FAILURE! Send error and close connection
                        let error = ErrorResponse::from(/* Error details */);
                        client.feed(PgWireBackendMessage::ErrorResponse(error)).await?;
                        client.close().await?;
                    }
                }
                _ => { /* Ignore other message types during startup */ }
            }
            Ok(())
        }
    }
    ```
    This `on_startup` function acts like a mini state machine, reacting differently based on whether it receives the initial `Startup` message or the subsequent `PasswordMessageFamily` message, using the `AuthSource` to validate the password.

## Conclusion

You've now seen how UDI-PGP handles the crucial first step of a client connection: Startup and Authentication. The `UdiPgpStartupHandler` acts as the gatekeeper, mimicking the PostgreSQL protocol and using the details from our [Configuration (UdiPgpConfig)](01_configuration__udipgpconfig__.md) (via the `UdiPgpAuthSource`) to verify the client's identity before granting access.

Once a client is successfully authenticated, the connection is ready for the real action: processing SQL queries. Let's see how that works next!

Next up: [Chapter 3: UdiPgpProcessor](03_udipgpprocessor_.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)