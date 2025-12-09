use std::time::Instant;

use anyhow::{Context, Result};
use resource::AttachmentExtraction;
use resource_imap::{elaboration::ImapElaboration, imap, ImapConfig};
use rusqlite::params;
use tracing::{debug, error, info, warn};
use tokio::time::{sleep, timeout, Duration};
use cron::Schedule;
use std::str::FromStr;

use crate::{
    cmd::imap::{ExtractAttachment, IngestImapArgs},
    ingest::{
        shared::{
            create_ingest_session, establish_db_connection, finalize_transaction,
            start_transaction, upsert_device, InsertableResource, ResourceElaboration,
            ResourceElaborationType,
        },
        IngestContext,
    },
    script::Script,
};

mod resources_insert;

/// Normalize common folder names to their IMAP-standard equivalents
fn normalize_folder_name(folder: &str) -> String {
    match folder {
        // Gmail/Common inbox variations
        "Inbox" => "INBOX".to_string(),
        "inbox" => "INBOX".to_string(),
        // Gmail special folders
        "Sent" => "[Gmail]/Sent Mail".to_string(),
        "sent" => "[Gmail]/Sent Mail".to_string(),
        "Drafts" => "[Gmail]/Drafts".to_string(),
        "drafts" => "[Gmail]/Drafts".to_string(),
        "Trash" => "[Gmail]/Trash".to_string(),
        "trash" => "[Gmail]/Trash".to_string(),
        "Spam" => "[Gmail]/Spam".to_string(),
        "spam" => "[Gmail]/Spam".to_string(),
        "Junk" => "[Gmail]/Spam".to_string(),
        "junk" => "[Gmail]/Spam".to_string(),
        "Important" => "[Gmail]/Important".to_string(),
        "important" => "[Gmail]/Important".to_string(),
        "Starred" => "[Gmail]/Starred".to_string(),
        "starred" => "[Gmail]/Starred".to_string(),
        "All Mail" => "[Gmail]/All Mail".to_string(),
        "all mail" => "[Gmail]/All Mail".to_string(),
        "All mail" => "[Gmail]/All Mail".to_string(),
        // Outlook/Exchange common folders
        "Deleted Items" => "INBOX/Deleted Items".to_string(),
        "deleted items" => "INBOX/Deleted Items".to_string(),
        "Sent Items" => "INBOX/Sent Items".to_string(),
        "sent items" => "INBOX/Sent Items".to_string(),
        // Return original if no normalization needed
        _ => folder.to_string(),
    }
}

/// Get the latest processed message date for incremental ingestion
fn get_last_processed_message_date(conn: &rusqlite::Connection, username: &str, folder: &str) -> Result<Option<String>> {
    let query = r#"
        SELECT m.date 
        FROM ur_ingest_session_imap_acct_folder_message m
        JOIN ur_ingest_session_imap_acct_folder f ON m.ingest_imap_acct_folder_id = f.ur_ingest_session_imap_acct_folder_id
        JOIN ur_ingest_session_imap_account a ON f.ingest_account_id = a.ur_ingest_session_imap_account_id
        WHERE a.email = ? AND f.folder_name = ?
        ORDER BY m.date DESC, m.created_at DESC
        LIMIT 1
    "#;
    
    match conn.query_row(query, params![username, folder], |row| {
        Ok(row.get::<_, String>(0)?)
    }) {
        Ok(date) => {
            debug!("Last processed message date for {}@{}: {}", username, folder, date);
            Ok(Some(date))
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            debug!("No previous messages found for {}@{}, will do full scan", username, folder);
            Ok(None)
        }
        Err(e) => Err(anyhow::anyhow!("Failed to get last processed message date: {}", e)),
    }
}

/// List available folders for the user without ingesting anything
async fn list_available_folders(args: &IngestImapArgs, _debug_level: u8) -> Result<()> {
    info!("Connecting to IMAP server to list available folders...");
    
    let config: ImapConfig = args.clone().into();
    let mut imap_resource = imap(&config).await?;
    imap_resource.init().await?;
    
    let available_folders = imap_resource.folders().await?;
    
    if available_folders.is_empty() {
        info!("No folders found in the mailbox.");
        return Ok(());
    }
    
    // Always show folder list for --list-folders command
    println!("\nAvailable folders ({} total):", available_folders.len());
    println!("{}", "=".repeat(50));
    
    for (i, folder) in available_folders.iter().enumerate() {
        println!("{}. {}", i + 1, folder);
    }
    
    println!("\nTo ingest emails from a specific folder, use:");
    println!("  --folder \"<exact_folder_name>\"");
    println!("\nExample:");
    if let Some(example_folder) = available_folders.iter().find(|&f| f != "INBOX") {
        println!("  --folder \"{example_folder}\"");
    } else {
        println!("  --folder \"INBOX\"");
    }
    
    Ok(())
}

/// Main entry point for ingesting emails from IMAP.
pub async fn ingest_imap(args: &IngestImapArgs, lifecycle_sql: Option<Script>, debug_level: u8) -> Result<()> {
    // Check if watch mode is enabled
    if args.watch {
        return start_imap_watch_mode(args, lifecycle_sql, debug_level).await;
    }
    
    // Call the core ingestion logic
    ingest_imap_core(args, lifecycle_sql, debug_level).await
}

/// Classification of IMAP ingestion errors
#[derive(Debug, Clone)]
enum IngestionErrorType {
    /// Critical connection/authentication errors that should cause watch mode to exit
    Critical,
    /// Recoverable errors that should retry with backoff
    Recoverable,
    /// Configuration errors that should be reported but allow continuation
    Configuration,
}

/// Categorize IMAP errors for appropriate handling in watch mode
fn categorize_imap_error(error_msg: &str) -> IngestionErrorType {
    if error_msg.contains("Connection timeout") || 
       error_msg.contains("Failed to connect to IMAP server") ||
       error_msg.contains("Invalid server address") ||
       error_msg.contains("IMAP authentication failed") ||
       error_msg.contains("TLS handshake timeout") ||
       error_msg.contains("Failed to establish secure connection") {
        IngestionErrorType::Critical
    } else if error_msg.contains("Folder") && error_msg.contains("not found") ||
              error_msg.contains("Invalid folder") ||
              error_msg.contains("Folder") && error_msg.contains("access") ||
              error_msg.contains("No messages found") ||
              error_msg.contains("Empty folder") {
        IngestionErrorType::Configuration
    } else {
        IngestionErrorType::Recoverable
    }
}

/// Perform initial IMAP connection and folder validation (for watch mode)
async fn validate_imap_connection_and_folder(args: &IngestImapArgs) -> Result<String> {
    info!("Performing initial IMAP connection and folder validation...");

    let config: ImapConfig = args.clone().into();
    let mut imap_resource = imap(&config).await
        .with_context(|| "Failed to connect to IMAP server for initial validation")?;
    
    imap_resource.init().await
        .with_context(|| "Failed to initialize IMAP resource for initial validation")?;

    let available_folders = imap_resource.folders().await
        .with_context(|| "Failed to list available folders for initial validation")?;
    
    // Normalize common folder names before validation
    let normalized_folder = normalize_folder_name(&config.folder);
    let folder_to_use = if normalized_folder != config.folder {
        info!("Auto-corrected folder name from '{}' to '{}'", config.folder, normalized_folder);
        normalized_folder
    } else {
        config.folder.clone()
    };
    
    // Validate that the specified folder exists before attempting to ingest
    if folder_to_use != "*" {
        // Check if the folder exists (case-sensitive and exact match)
        if !available_folders.contains(&folder_to_use) {
            // Try case-insensitive match for better UX
            let folder_lower = folder_to_use.to_lowercase();
            let case_insensitive_matches: Vec<_> = available_folders
                .iter()
                .filter(|f| f.to_lowercase() == folder_lower)
                .collect();
            
            if case_insensitive_matches.is_empty() {
                // No matches found, provide helpful error message
                let suggestion = if available_folders.len() <= 10 {
                    format!(". Available folders are: {}", available_folders.join(", "))
                } else {
                    format!(". Found {} folders. Use '*' to see all available folders", available_folders.len())
                };
                return Err(anyhow::anyhow!(
                    "Critical: Folder '{}' not found{}. Watch mode cannot start.",
                    folder_to_use,
                    suggestion
                ));
            } else {
                // Found case-insensitive match(es) - Treat as critical error to force correction
                let suggested_folder = case_insensitive_matches[0];
                return Err(anyhow::anyhow!(
                    "Critical: Folder '{}' not found. Did you mean '{}'? (Folder names are case-sensitive). Watch mode cannot start.",
                    folder_to_use,
                    suggested_folder
                ));
            }
        }
        
        info!("Validated folder '{}' exists. Initial check successful.", folder_to_use);
    } else {
        info!("Using '*' to process all folders. Initial check successful.");
    }
    
    // Success - return the final, validated folder name
    Ok(folder_to_use)
}

/// Start IMAP watch mode with cron-based scheduling and proper timeout handling
async fn start_imap_watch_mode(args: &IngestImapArgs, lifecycle_sql: Option<Script>, debug_level: u8) -> Result<()> {
    info!("Starting IMAP watch mode with interval: {}", args.watch_interval);

    // Perform critical validation once before starting the loop
    if let Err(e) = validate_imap_connection_and_folder(args).await {
        error!("Pre-flight IMAP validation failed: {}", e);
        // Return the error immediately, preventing the watch mode from starting
        return Err(e); 
    }

    // Parse the cron expression
    let schedule = Schedule::from_str(&args.watch_interval)
        .with_context(|| format!("Invalid cron expression: {}", args.watch_interval))?;
    
    info!("IMAP daemon mode started. Press Ctrl+C to stop.");
    
    // Configuration for timeout and retry logic
    let ingestion_timeout = Duration::from_secs(300); // 5 minute timeout for ingestion
    let mut consecutive_failures = 0;
    let max_consecutive_failures = 5;
    
    // Perform initial ingestion with timeout
    info!("Starting initial IMAP ingestion...");
    let initial_result = timeout(
        ingestion_timeout,
        ingest_imap_core_impl(args, lifecycle_sql.clone(), false, debug_level)
    ).await;
    
    match initial_result {
        Ok(Ok(_)) => {
            info!("Initial IMAP ingestion completed successfully");
            consecutive_failures = 0;
        }
        Ok(Err(e)) => {
            let error_msg = e.to_string();
            match categorize_imap_error(&error_msg) {
                IngestionErrorType::Critical => {
                    error!("Critical IMAP error in watch mode: {}", e);
                    return Err(e);
                }
                IngestionErrorType::Configuration => {
                    warn!("IMAP configuration error (will continue watch mode): {}", e);
                    consecutive_failures += 1;
                }
                IngestionErrorType::Recoverable => {
                    warn!("Initial IMAP ingestion failed (will retry): {}", e);
                    consecutive_failures += 1;
                }
            }
        }
        Err(_) => {
            error!("Initial IMAP ingestion timed out after {} seconds", ingestion_timeout.as_secs());
            consecutive_failures += 1;
        }
    }
    
    loop {
        // Check if we've had too many consecutive failures
        if consecutive_failures >= max_consecutive_failures {
            error!("Too many consecutive failures ({}/{}), exiting watch mode", consecutive_failures, max_consecutive_failures);
            return Err(anyhow::anyhow!("IMAP watch mode failed after {} consecutive failures", consecutive_failures));
        }
        
        // Calculate next execution time with backoff for failures
        let now = chrono::Utc::now();
        let next_run = schedule.upcoming(chrono::Utc).next();
        
        if let Some(next_time) = next_run {
            let base_duration = (next_time - now).to_std().unwrap_or(Duration::from_secs(60));
            
            // Apply exponential backoff for consecutive failures
            let backoff_multiplier = if consecutive_failures > 0 { 2_u64.pow(consecutive_failures.min(4) as u32) } else { 1 };
            let duration_until_next = Duration::from_secs(base_duration.as_secs() * backoff_multiplier);
            
            if consecutive_failures > 0 {
                warn!("Next IMAP check scheduled for: {} (with {}x backoff due to {} failures)", 
                      (now + chrono::Duration::seconds(duration_until_next.as_secs() as i64)).format("%Y-%m-%d %H:%M:%S UTC"),
                      backoff_multiplier, consecutive_failures);
            } else {
                info!("Next IMAP check scheduled for: {}", next_time.format("%Y-%m-%d %H:%M:%S UTC"));
            }
            
            // Wait until next scheduled time
            sleep(duration_until_next).await;
            
            // Execute incremental IMAP ingestion with timeout
            info!("Starting incremental IMAP ingestion...");
            let ingestion_result = timeout(
                ingestion_timeout,
                ingest_imap_core_impl(args, lifecycle_sql.clone(), true, debug_level)
            ).await;
            
            match ingestion_result {
                Ok(Ok(_)) => {
                    info!("Incremental IMAP ingestion completed successfully");
                    consecutive_failures = 0; // Reset failure counter on success
                }
                Ok(Err(e)) => {
                    let error_msg = e.to_string();
                    match categorize_imap_error(&error_msg) {
                        IngestionErrorType::Critical => {
                            error!("Critical IMAP error in watch mode: {}", e);
                            return Err(e);
                        }
                        IngestionErrorType::Configuration => {
                            warn!("IMAP configuration error: {}", e);
                            consecutive_failures += 1;
                        }
                        IngestionErrorType::Recoverable => {
                            warn!("Incremental IMAP ingestion failed: {}", e);
                            consecutive_failures += 1;
                        }
                    }
                    
                    if consecutive_failures > 0 {
                        warn!("Consecutive failures: {}/{}", consecutive_failures, max_consecutive_failures);
                    }
                }
                Err(_) => {
                    error!("IMAP ingestion timed out after {} seconds", ingestion_timeout.as_secs());
                    consecutive_failures += 1;
                    warn!("Consecutive failures (including timeout): {}/{}", consecutive_failures, max_consecutive_failures);
                }
            }
        } else {
            warn!("No future execution time found for cron expression: {}", args.watch_interval);
            consecutive_failures += 1;
            sleep(Duration::from_secs(60)).await;
        }
    }
}

/// Core IMAP ingestion logic extracted from the main function
async fn ingest_imap_core(args: &IngestImapArgs, lifecycle_sql: Option<Script>, debug_level: u8) -> Result<()> {
    ingest_imap_core_impl(args, lifecycle_sql, false, debug_level).await
}

/// Internal implementation with incremental flag
async fn ingest_imap_core_impl(args: &IngestImapArgs, lifecycle_sql: Option<Script>, is_incremental: bool, debug_level: u8) -> Result<()> {
    // Handle list-folders flag early
    if args.list_folders {
        return list_available_folders(args, debug_level).await;
    }
    let mut dbc = establish_db_connection(&args.state_db_fs_path, "imap")?;
    let db_fs_path = &dbc.db_fs_path.clone();

    // Temporarily disable foreign key constraints before starting transaction
    dbc.conn.execute("PRAGMA foreign_keys = OFF;", [])
        .with_context(|| "[ingest_imap] Failed to disable foreign key constraints")?;
    
    let tx = start_transaction(&mut dbc, &args.state_db_init_sql, "imap", lifecycle_sql)?;
    
    let (device_id, _) = upsert_device(&tx, "imap")?;
    let ingest_session_id = create_ingest_session(&tx, &device_id, "imap")?;

    debug!("Imap Session: {ingest_session_id}");

    let config: ImapConfig = args.clone().into();
    let mut resource_elaboration = ResourceElaboration {
        resource_type: ResourceElaborationType::Imap,
        device_id,
        ingest_session_id: ingest_session_id.clone(),
        progress: config.progress,
        elaboration: ImapElaboration::new(&config),
        extract_attachment_method: {
            if let Some(method) = &args.extract_attachments {
                match method {
                    ExtractAttachment::No => AttachmentExtraction::Skip,
                    ExtractAttachment::UniformResource => AttachmentExtraction::UniformResource,
                    ExtractAttachment::Yes => AttachmentExtraction::AttachmentTable,
                }
            } else {
                AttachmentExtraction::Skip
            }
        },
    };

    let mut imap_resource = imap(&config).await?;
    imap_resource.init().await?;
    let available_folders = imap_resource.folders().await?;
    
    // Normalize common folder names before validation
    let normalized_folder = normalize_folder_name(&config.folder);
    let folder_to_use = if normalized_folder != config.folder {
        info!("Auto-corrected folder name from '{}' to '{}'", config.folder, normalized_folder);
        normalized_folder
    } else {
        config.folder.clone()
    };
    
    // Validate that the specified folder exists before attempting to ingest
    if folder_to_use != "*" {
        // Check if the folder exists (case-sensitive and exact match)
        if !available_folders.contains(&folder_to_use) {
            // Try case-insensitive match for better UX
            let folder_lower = folder_to_use.to_lowercase();
            let case_insensitive_matches: Vec<_> = available_folders
                .iter()
                .filter(|f| f.to_lowercase() == folder_lower)
                .collect();
            
            if case_insensitive_matches.is_empty() {
                // No matches found, provide helpful error message
                let suggestion = if available_folders.len() <= 10 {
                    format!(". Available folders are: {}", available_folders.join(", "))
                } else {
                    format!(". Found {} folders. Use '*' to see all available folders", available_folders.len())
                };
                return Err(anyhow::anyhow!(
                    "Folder '{}' not found{}",
                    folder_to_use,
                    suggestion
                ));
            } else {
                // Found case-insensitive match(es)
                let suggested_folder = case_insensitive_matches[0];
                return Err(anyhow::anyhow!(
                    "Folder '{}' not found. Did you mean '{}'? (Folder names are case-sensitive)",
                    folder_to_use,
                    suggested_folder
                ));
            }
        }
        
        info!("Validated folder '{}' exists. Processing messages...", folder_to_use);
    }
    
    let mut ingestion_folders = imap_resource.specified_folders(&folder_to_use).await?;
    resource_elaboration.elaboration.discovered_folder_count = available_folders.len();
    
    // Additional validation: ensure specified_folders returned results
    if ingestion_folders.is_empty() && folder_to_use != "*" {
        return Err(anyhow::anyhow!(
            "Folder '{}' exists but could not be accessed. Check folder permissions or try a different folder name format",
            folder_to_use
        ));
    }

    {
        let mut ingest_stmts = IngestContext::from_conn(&tx, db_fs_path)
            .with_context(|| format!("[ingest_imap] ingest_stmts in {db_fs_path}"))?;
        let acct_id: String = ingest_stmts.ur_ingest_session_imap_account_stmt.query_row(
            params![
                ingest_session_id,
                config.username,
                config.password,
                config.addr
            ],
            |row| row.get(0),
        )?;

        let start = Instant::now();
        for folder in ingestion_folders.iter_mut() {
            let processing_result = if is_incremental {
                // For incremental runs, check if we have a last processed date
                match get_last_processed_message_date(&tx, &config.username.as_ref().unwrap(), &folder.name)? {
                    Some(last_date) => {
                        info!("Performing incremental ingestion for folder '{}' since {}", folder.name, last_date);
                        imap_resource.process_messages_in_folder_since(folder, &last_date).await
                    }
                    None => {
                        info!("No previous messages found for folder '{}', performing full scan", folder.name);
                        imap_resource.process_messages_in_folder(folder).await
                    }
                }
            } else {
                // For initial runs, always do full scan
                info!("Performing initial ingestion for folder '{}'", folder.name);
                imap_resource.process_messages_in_folder(folder).await
            };
            
            match processing_result {
                Ok(_) => {}
                Err(err) => {
                    error!("Error processing folder '{}': {}", folder.name, err);
                    continue;
                }
            };
            
            folder.insert(
                &mut ingest_stmts,
                Some((acct_id.clone(), imap_resource.username(), "".to_string())),
                &mut resource_elaboration,
            )?;
        }

        let email_ingest_duration = format!("{:.2?}", start.elapsed());
        resource_elaboration.elaboration.email_ingest_duration = Some(email_ingest_duration);
    }

    match tx.execute(
        "UPDATE ur_ingest_session
SET ingest_finished_at = CURRENT_TIMESTAMP,
    elaboration = COALESCE(?2, NULL)
WHERE ur_ingest_session_id = ?1;",
        params![
            ingest_session_id,
            serde_json::to_string_pretty(&resource_elaboration.elaboration)?
        ],
    ) {
        Ok(_) => {}
        Err(err) => {
            error!("[ingest_imap] unable to execute ingest session end time: {}", err);
        }
    }

    let result = finalize_transaction(tx, "imap");
    
    // Re-enable foreign key constraints after transaction is committed
    match dbc.conn.execute("PRAGMA foreign_keys = ON;", []) {
        Ok(_) => {
            debug!("Foreign key checks re-enabled for IMAP ingestion");
        }
        Err(err) => {
            error!("[ingest_imap] Failed to re-enable foreign key constraints: {}", err);
        }
    }
    
    result
}
