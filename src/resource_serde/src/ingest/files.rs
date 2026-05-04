use crate::{
    behaviour::Behaviour,
    cmd::IngestFilesArgs,
    ingest::{
        insert_uniform_resource, upserted_device, DbConn, IngestContext,
        UniformResourceWriterAction, UniformResourceWriterEntry, UniformResourceWriterState,
        DEVICE_PARTY_INS_SQL, INS_UR_INGEST_SESSION_FINISH_SQL, INS_UR_INGEST_SESSION_SQL,
        INS_UR_ISFSP_ENTRY_SQL, INS_UR_ISFSP_SQL, ORGANIZATION_INS_SQL, PARTY_INS_SQL,
    },
    script::Script,
    shell::transformers::{CsvTransformer, Transformer},
};
use anyhow::{Context, Result};
use common::query_sql_single;
use resource::{collection::ResourcesCollection, extract_path_info, UriNatureSupplier};
use rusqlite::{params, Connection, Result as RusqliteResult, ToSql};
use serde_json::json;
use tracing::{debug, error, info};

query_sql_single!(
    select_organization_party_id,
    "SELECT party_type_id FROM party_type WHERE value = ?1 LIMIT 1",
    value: &str;
    party_type_id: String
);

query_sql_single!(
    check_for_tenant_id,
    "SELECT party_id FROM party WHERE party_id = ?1 LIMIT 1",
    tenant_id: &str;
    party_id: String
);

pub async fn ingest_files(
    debug: u8,
    ingest_args: &IngestFilesArgs,
    lifecycle_sql: Option<Script>,
    extns: Vec<String>,
) -> Result<String> {
    // Validate arguments
    ingest_args.validate()?;

    // Check if watch mode is enabled
    if ingest_args.watch {
        return start_watch_mode(debug, ingest_args, lifecycle_sql, extns).await;
    }

    // Call the core ingestion logic
    ingest_files_core(debug, ingest_args, lifecycle_sql, extns)
}

/// Core file ingestion logic without watch mode
fn ingest_files_core(
    debug: u8,
    ingest_args: &IngestFilesArgs,
    lifecycle_sql: Option<Script>,
    extns: Vec<String>,
) -> Result<String> {

    let mut dbc =
        DbConn::new(&ingest_args.state_db_fs_path, debug, Some(extns)).with_context(|| {
            format!(
                "[ingest_files] SQLite transaction in {}",
                ingest_args.state_db_fs_path
            )
        })?;
    let db_fs_path = dbc.db_fs_path.clone();

    if ingest_args.csv_transform_auto {
        dbc.initialize_csv_extension()?;
    }

    // putting everything inside a transaction improves performance significantly
    let tx = dbc.init(Some(&ingest_args.state_db_init_sql), lifecycle_sql)?;
    let (device_id, _device_name) = upserted_device(&tx, &common::DEVICE).with_context(|| {
        format!(
            "[ingest_files] upserted_device {} in {}",
            common::DEVICE.name,
            db_fs_path
        )
    })?;

    // handle multitenancy
    if let (Some(tenant_id), Some(tenant_name)) = (&ingest_args.tenant_id, &ingest_args.tenant_name)
    {
        let party_type_id = select_organization_party_id(&tx, "Organization")
            .with_context(|| format!("[ingest_files] party_type_id in {db_fs_path}"))?;

        if check_for_tenant_id(&tx, tenant_id).is_err() {
            let new_party_id: String = tx
                .query_row(
                    PARTY_INS_SQL,
                    params![tenant_id, &party_type_id, tenant_name],
                    |row| row.get(0),
                )
                .with_context(|| {
                    format!(
                        "[ingest_files] inserting party details using {PARTY_INS_SQL} in {db_fs_path}"
                    )
                })?;

            let _organization_id: String = tx
                .query_row(
                    ORGANIZATION_INS_SQL,
                    params![tenant_name, &new_party_id, String::new()],
                    |row| row.get(0),
                )
                .with_context(|| {
                    format!(
                        "[ingest_files] inserting organization details using {ORGANIZATION_INS_SQL} in {db_fs_path}"
                    )
                })?;

            let _: String = tx
                .query_row(
                    DEVICE_PARTY_INS_SQL,
                    params![&device_id, &new_party_id],
                    |row| row.get(0),
                )
                .with_context(|| {
                    format!(
                        "[ingest_files] inserting device_party details using {DEVICE_PARTY_INS_SQL} in {db_fs_path}"
                    )
                })?;
        } else {
            let _: String = tx
                .query_row(
                    DEVICE_PARTY_INS_SQL,
                    params![&device_id, &tenant_id],
                    |row| row.get(0),
                )
                .with_context(|| {
                    format!(
                        "[ingest_files] inserting device_party details using {DEVICE_PARTY_INS_SQL} in {db_fs_path}"
                    )
                })?;
        }
    };

    // the ulid() function we're using below is not built into SQLite, we define
    // it in persist::prepare_conn so it's initialized as part of `dbc`.

    let mut behaviour = Behaviour::new();
    let (mut file_ingestion_behaviour, mut behaviour_id) = behaviour
        .with_file_ingestion_behaviour(&device_id, ingest_args, &tx)
        .with_context(|| format!("[ingest_files] behavior issue {db_fs_path}"))?;


    if !ingest_args.include_state_db_in_ingestion {
        let canonical_db_fs_path = std::fs::canonicalize(std::path::Path::new(&db_fs_path))
            .with_context(|| format!("[ingest_files] unable to canonicalize in {db_fs_path}"))?;
        let canonical_db_fs_path = canonical_db_fs_path.to_string_lossy().to_string();
        // SQLite WAL mode creates auxiliary files by appending to the db filename
        let wal_path = format!("{}-wal", canonical_db_fs_path);
        let shm_path = format!("{}-shm", canonical_db_fs_path);

        // db-journal is for rollback mode (old behavior)
        let mut db_journal_path = std::path::PathBuf::from(&canonical_db_fs_path);
        db_journal_path.set_extension("db-journal");

        file_ingestion_behaviour
            .classifier
            .add_ignore_exact(canonical_db_fs_path.as_str());
        file_ingestion_behaviour
            .classifier
            .add_ignore_exact(&wal_path);
        file_ingestion_behaviour
            .classifier
            .add_ignore_exact(&shm_path);
        file_ingestion_behaviour
            .classifier
            .add_ignore_exact(db_journal_path.to_string_lossy().to_string().as_str());
    }

    if let Some(save_behavior_name) = &ingest_args.save_behavior {
        let saved_bid = behaviour
            .save(&tx, &device_id, save_behavior_name)
            .with_context(|| {
                format!(
                    "[ingest_files] saving {save_behavior_name} in {db_fs_path}"
                )
            })?;

        debug!("Saved behavior: {} ({})", save_behavior_name, saved_bid);
        behaviour_id = Some(saved_bid);
    }

    debug!(
        "Behavior: {}",
        behaviour_id.clone().unwrap_or(String::from("custom"))
    );

    let session_agent = json!({
        "agent": "surveilr",
        "version": env!("CARGO_PKG_VERSION")
    });
    let ingest_session_id: String = tx
        .query_row(
            INS_UR_INGEST_SESSION_SQL,
            params![
                device_id,
                behaviour_id,
                match behaviour.persistable_json_text() {
                    Ok(json_text) => json_text,
                    Err(_err) =>
                        String::from("JSON serialization error, TODO: convert err to string"),
                },
                session_agent.to_string(),
            ],
            |row| row.get(0),
        )
        .with_context(|| {
            format!(
                "[ingest_files] inserting UR walk session using {INS_UR_INGEST_SESSION_SQL} in {db_fs_path}"
            )
        })?;

    debug!("Walk Session: {ingest_session_id}");

    {
        let env_current_dir = std::env::current_dir()
            .unwrap()
            .to_string_lossy()
            .to_string();

        let mut ingest_stmts = IngestContext::from_conn(&tx, &ingest_args.state_db_fs_path)
            .with_context(|| format!("[ingest_files] ingest_stmts in {db_fs_path}"))?;

        // Helper function to normalize and validate paths
        fn normalize_and_validate_path(
            root_path: &str,
            _debug: u8,
        ) -> Result<Option<String>, String> {
            // Normalize the path
            let normalized_path = if root_path == "." {
                std::env::current_dir()
                    .map_err(|e| format!("Failed to get current directory: {e}"))?
                    .to_string_lossy()
                    .to_string()
            } else if let Some(stripped) = root_path.strip_prefix("./") {
                // Handle relative paths starting with ./
                let mut current_dir = std::env::current_dir()
                    .map_err(|e| format!("Failed to get current directory: {e}"))?;
                current_dir.push(stripped);
                current_dir.to_string_lossy().to_string()
            } else if root_path.starts_with("../") {
                // Handle relative paths starting with ../
                let mut current_dir = std::env::current_dir()
                    .map_err(|e| format!("Failed to get current directory: {e}"))?;
                current_dir.push(root_path);
                current_dir.to_string_lossy().to_string()
            } else {
                // Remove trailing slashes for consistency
                root_path.trim_end_matches('/').to_string()
            };

            // Check if path exists
            let path = std::path::Path::new(&normalized_path);
            if !path.exists() {
                return Err(format!("Path '{}' does not exist", normalized_path));
            }

            // Try to canonicalize
            match std::fs::canonicalize(path) {
                Ok(canonical_path_buf) => {
                    // Check if we can actually read the directory
                    if path.is_dir() {
                        match std::fs::read_dir(path) {
                            Ok(_) => {
                                Ok(Some(canonical_path_buf.into_os_string().into_string().unwrap()))
                            }
                            Err(e) => {
                                if e.kind() == std::io::ErrorKind::PermissionDenied {
                                    Err(format!("Permission denied reading directory '{}': {}", normalized_path, e))
                                } else {
                                    Err(format!("Failed to read directory '{}': {}", normalized_path, e))
                                }
                            }
                        }
                    } else {
                        // For files, check if we can read the metadata
                        match std::fs::metadata(path) {
                            Ok(_) => {
                                Ok(Some(canonical_path_buf.into_os_string().into_string().unwrap()))
                            }
                            Err(e) => {
                                if e.kind() == std::io::ErrorKind::PermissionDenied {
                                    Err(format!("Permission denied accessing file '{}': {}", normalized_path, e))
                                } else {
                                    Err(format!("Failed to access file '{}': {}", normalized_path, e))
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    // Check if it's a permission error
                    if e.kind() == std::io::ErrorKind::PermissionDenied {
                        Err(format!("Permission denied accessing path '{}': {}", normalized_path, e))
                    } else {
                        Err(format!("Failed to canonicalize path '{}': {}", normalized_path, e))
                    }
                }
            }
        }

        for root_path in &file_ingestion_behaviour.root_fs_paths {
            // Use our new path normalization function
            let canonical_path = match normalize_and_validate_path(root_path, debug) {
                Ok(Some(path)) => path,
                Ok(None) => {
                    // This branch should never happen now
                    return Err(anyhow::anyhow!("Path '{}' validation failed unexpectedly", root_path));
                }
                Err(err) => {
                    // Path validation failed - fail the entire ingestion
                    return Err(anyhow::anyhow!("{}", err));
                }
            };

            let ins_ur_wsp_params = params![ingest_session_id, canonical_path];
            let ingest_fs_path_id: String = ingest_stmts
                .ins_ur_isfsp_stmt
                .query_row(ins_ur_wsp_params, |row| row.get(0))
                .with_context(|| {
                    format!(
                        "[ingest_files] ins_ur_wsp_stmt {} with {} in {}",
                        INS_UR_ISFSP_SQL, "TODO: ins_ur_wsp_params.join()", db_fs_path
                    )
                })?;

            debug!("  Walk Session Path: {root_path} ({ingest_fs_path_id})");

            let rp: Vec<String> = vec![canonical_path.clone()];
            let resources = ResourcesCollection::from_smart_ignore(
                &rp,
                &file_ingestion_behaviour.classifier,
                None,
                false,
            );

            let mut urw_state = UniformResourceWriterState {
                state_db_fs_path: &db_fs_path,
                ingest_files_behavior: Some(&file_ingestion_behaviour),
                env_current_dir: &env_current_dir,
                device_id: &device_id,
                ingest_session_id: &ingest_session_id,
                ingest_fs_path_id: Some(&ingest_fs_path_id),
                resources: &resources,
                ingest_stmts: &mut ingest_stmts,
                carver_state: None,
                ingest_args: Some(ingest_args),
            };

            for resource_result in resources.uniform_resources() {
                match resource_result {
                    Ok(resource) => {
                        let mut urw_entry = UniformResourceWriterEntry {
                            path: Some(resource.uri()),
                            tried_alternate_nature: None,
                        };
                        let inserted =
                            insert_uniform_resource(&resource, &mut urw_state, &mut urw_entry);
                        let mut ur_status = inserted.action.ur_status();
                        let mut ur_diagnostics = inserted.action.ur_diagnostics();
                        let mut captured_exec_diags: Option<String> = None;

                        let uniform_resource_id = match &inserted.action {
                            UniformResourceWriterAction::Inserted(
                                ref uniform_resource_id,
                                _,
                            ) => Some(uniform_resource_id),
                            UniformResourceWriterAction::InsertedExecutableOutput(
                                ref uniform_resource_id,
                                None,
                                diags,
                            ) => {
                                captured_exec_diags =
                                    Some(serde_json::to_string_pretty(&diags).unwrap());
                                Some(uniform_resource_id)
                            }
                            UniformResourceWriterAction::CapturedExecutableSqlOutput(
                                ref sql_script,
                                diags,
                            ) => {
                                captured_exec_diags =
                                    Some(serde_json::to_string_pretty(&diags).unwrap());
                                match tx.execute_batch(sql_script) {
                                    Ok(_) => {
                                        ur_status = Some(String::from("EXECUTED_CAPTURED_SQL"));
                                        ur_diagnostics = Some(serde_json::to_string_pretty(&json!({
                                            "instance": "UniformResourceWriterAction::CapturedExecutableSqlOutput(err)",
                                            "SQL": sql_script
                                        })).unwrap());
                                        None
                                    }
                                    Err(err) => {
                                        ur_status = Some(String::from("ERROR"));
                                        ur_diagnostics = Some(serde_json::to_string_pretty(&json!({
                                            "instance": "UniformResourceWriterAction::CapturedExecutableSqlOutput(err)",
                                            "message": "Error executing batched SQL",
                                            "error": err.to_string(),
                                            "SQL": sql_script
                                        })).unwrap());
                                        None
                                    }
                                }
                            }
                            _ => None,
                        };

                        if let (Some(ur_id), Some(fs_path_id)) =
                            (uniform_resource_id, urw_state.ingest_fs_path_id)
                        {
                            match urw_state
                                .ingest_stmts
                                .ur_graph_edge_ins_stmt
                                .execute(params![
                                    "filesystem",
                                    "ingest_fs_path",
                                    fs_path_id,
                                    ur_id,
                                    None::<&String>
                                ]) {
                                Ok(_) => {}
                                Err(err) => error!("failed to create edge: {err}"),
                            };
                            // .with_context(|| "[ingest_files]: create an edge for fs_path")?;
                        }

                        match extract_path_info(
                            std::path::Path::new(&canonical_path),
                            std::path::Path::new(&inserted.uri),
                        ) {
                            Some((
                                file_path_abs,
                                file_path_rel_parent,
                                file_path_rel,
                                file_basename,
                                file_extn,
                            )) => {
                                match urw_state.ingest_stmts.ins_ur_isfsp_entry_stmt.execute(
                                    params![
                                        ingest_session_id,
                                        ingest_fs_path_id,
                                        uniform_resource_id,
                                        file_path_abs.into_os_string().into_string().unwrap(),
                                        file_path_rel_parent
                                            .into_os_string()
                                            .into_string()
                                            .unwrap(),
                                        file_path_rel.into_os_string().into_string().unwrap(),
                                        file_basename,
                                        file_extn.unwrap_or_default(),
                                        ur_status,
                                        ur_diagnostics,
                                        captured_exec_diags
                                    ],
                                ) {
                                    Ok(_) => {}
                                    Err(err) => {
                                        error!( "[ingest_files] unable to insert UR walk session path file system entry for {} in {}: {} ({})",
                                        &inserted.uri, db_fs_path, err, INS_UR_ISFSP_ENTRY_SQL
                                        )
                                    }
                                }
                            }
                            None => {
                                error!(
                                    "[ingest_files] error extracting path info for {} in {}",
                                    canonical_path, db_fs_path
                                )
                            }
                        }
                    }
                    Err(e) => {
                        error!("[ingest_files] Error processing a resource: {}", e);
                    }
                }
            }
        }

        if ingest_args.csv_transform_auto {
            let mut csv_transformer = CsvTransformer::new(
                &ingest_args.state_db_fs_path,
                &ingest_args.to_pretty_json()?,
                true,
                false,
                ingest_args.tenant_id.as_deref(),
                ingest_args.tenant_name.as_deref(),
            );
            csv_transformer
                .transform(&tx)
                .with_context(|| "[ingest_files failed to transform csv]")?;
        }
    }

    match tx.execute(INS_UR_INGEST_SESSION_FINISH_SQL, params![ingest_session_id]) {
        Ok(_) => {}
        Err(err) => {
            error!(
                "[ingest_files] unable to execute SQL {} in {}: {}",
                INS_UR_INGEST_SESSION_FINISH_SQL, db_fs_path, err
            )
        }
    }
    // putting everything inside a transaction improves performance significantly
    tx.commit().with_context(|| {
        format!(
            "[ingest_files] unable to perform final commit in {db_fs_path}"
        )
    })?;

    Ok(ingest_session_id)
}

use std::time::Duration;
use crate::ingest::WatchConfig;
use std::path::PathBuf;
use walkdir;

/// Start file watching daemon mode
async fn start_watch_mode(
    _debug: u8,
    ingest_args: &IngestFilesArgs,
    _lifecycle_sql: Option<Script>,
    _extns: Vec<String>,
) -> Result<String> {
    use tracing::{info, warn};
    
    info!("Starting file watching daemon mode");
    info!("Watching paths: {:?}", ingest_args.root_fs_path);
    
    // Convert CLI args to WatchConfig
    let watch_config = WatchConfig {
        watch_paths: ingest_args.root_fs_path.iter()
            .map(PathBuf::from)
            .collect(),
        ignore_patterns: {
            let mut patterns = if ingest_args.watch_ignore.is_empty() {
                // Default ignore patterns
                vec![
                    "*.tmp".to_string(),
                    "*.swp".to_string(),
                    "*.log".to_string(),
                    ".DS_Store".to_string(),
                    "Thumbs.db".to_string(),
                    "*.lock".to_string(),
                    "node_modules/**".to_string(),
                    ".git/**".to_string(),
                ]
            } else {
                // Handle comma-separated patterns in a single argument
                let mut user_patterns = Vec::new();
                for pattern_group in &ingest_args.watch_ignore {
                    if pattern_group.contains(',') {
                        // Split comma-separated patterns
                        user_patterns.extend(
                            pattern_group.split(',')
                                .map(|p| p.trim().to_string())
                                .filter(|p| !p.is_empty())
                        );
                    } else {
                        user_patterns.push(pattern_group.trim().to_string());
                    }
                }
                user_patterns
            };

            // ALWAYS add SQLite auxiliary file exclusions (WAL mode and journal mode)
            // These should never be ingested regardless of custom patterns
            patterns.push("*.db-wal".to_string());
            patterns.push("*.db-shm".to_string());
            patterns.push("*.db-journal".to_string());

            patterns
        },
        include_patterns: {
            // Handle comma-separated patterns in a single argument
            let mut patterns = Vec::new();
            for pattern_group in &ingest_args.watch_include {
                if pattern_group.contains(',') {
                    // Split comma-separated patterns
                    patterns.extend(
                        pattern_group.split(',')
                            .map(|p| p.trim().to_string())
                            .filter(|p| !p.is_empty())
                    );
                } else {
                    patterns.push(pattern_group.trim().to_string());
                }
            }
            patterns
        },
        debounce_duration: Duration::from_secs(ingest_args.watch_debounce),
        max_concurrent_ingestion: ingest_args.watch_concurrency,
    };

    info!("Watch configuration:");
    info!("   • Debounce: {}s", ingest_args.watch_debounce);
    info!("   • Max concurrency: {}", ingest_args.watch_concurrency);
    info!("   • Ignore patterns: {:?}", watch_config.ignore_patterns);
    if !watch_config.include_patterns.is_empty() {
        info!("   • Include patterns: {:?}", watch_config.include_patterns);
    }

    // Validate that watch paths exist
    for path in &watch_config.watch_paths {
        if !path.exists() {
            warn!("Watch path does not exist: {}", path.display());
        } else if !path.is_dir() {
            warn!("Watch path is not a directory: {}", path.display());
        } else {
            info!("Watching: {}", path.display());
        }
    }

    info!("File watching daemon started - press Ctrl+C to stop");
    
    // For Phase 1, we'll use a simpler blocking approach
    // In Phase 2, we'll integrate this with the existing async infrastructure
    
    info!("File watching daemon starting. The process will run until interrupted.");
    info!("   Press Ctrl+C to stop the file watching daemon.");
    
    // First, ingest existing files that match the include/ignore patterns
    info!("Initial ingestion of existing files with filtering...");
    
    // Apply the same filtering logic to initial scan
    for watch_path in &watch_config.watch_paths {
        if !watch_path.exists() || !watch_path.is_dir() {
            continue;
        }
        
        // Walk the directory and apply filtering
        let walker = walkdir::WalkDir::new(watch_path).into_iter();
        for entry in walker.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_file() && should_process_file(path, &watch_config) {
                info!("Processing initial file: {}", path.display());
                
                // Check if file already exists and handle appropriately
                match handle_file_modification(path, ingest_args) {
                    Ok(was_updated) => {
                        if was_updated {
                            info!("Updated existing file: {}", path.display());
                        } else {
                            // File not in database, ingest as new
                            let mut filtered_args = ingest_args.clone();
                            filtered_args.watch = false;
                            filtered_args.root_fs_path = vec![path.to_string_lossy().to_string()];
                            
                            match ingest_files_core(_debug, &filtered_args, _lifecycle_sql.clone(), _extns.clone()) {
                                Ok(_) => {
                                    info!("Ingested new file: {}", path.display());
                                }
                                Err(e) => {
                                    error!("Failed to ingest {}: {}", path.display(), e);
                                }
                            }
                        }
                    }
                    Err(e) => {
                        error!("Failed to process {}: {}", path.display(), e);
                    }
                }
            }
        }
    }
    
    info!("Initial filtered ingestion completed");
    
    // Use a simple, direct async file watching approach (following server pattern)
    use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
    use tokio::sync::mpsc;
    use std::collections::HashMap;
    use std::time::SystemTime;
    
    let (tx, mut rx) = mpsc::channel(1000);
    
    // Create file system watcher (this is synchronous and fine)
    let mut watcher = RecommendedWatcher::new(
        move |result: Result<Event, notify::Error>| {
            if let Ok(event) = result {
                // Use tokio mpsc, not std mpsc
                if let Err(e) = tx.blocking_send(event) {
                    error!("Failed to send watch event: {}", e);
                }
            }
        },
        Config::default(),
    )?;

    // Start watching all configured paths
    for path in &watch_config.watch_paths {
        info!("Watching path: {}", path.display());
        watcher.watch(path, RecursiveMode::Recursive)?;
    }

    info!("File watching active. Press Ctrl+C to stop.");
    
    // Pure async event loop (like the servers)
    let mut last_events: HashMap<std::path::PathBuf, SystemTime> = HashMap::new();
    let mut cleanup_timer = tokio::time::interval(Duration::from_secs(30));
    let mut db_check_timer = tokio::time::interval(Duration::from_secs(5));
    
    loop {
        tokio::select! {
            // Check if database still exists (every 5 seconds)
            _ = db_check_timer.tick() => {
                if !std::path::Path::new(&ingest_args.state_db_fs_path).exists() {
                    eprintln!("Database file has been deleted: {}", ingest_args.state_db_fs_path);
                    break;
                }
            }
            
            // Handle file system events
            event = rx.recv() => {
                match event {
                    Some(event) => {
                        use notify::EventKind;

                        // Add detailed logging to help diagnose platform-specific behavior
                        debug!("Received file system event: {:?} for paths: {:?}", event.kind, event.paths);

                        for path in event.paths.iter() {
                            // Handle different event types
                            match event.kind {
                                EventKind::Create(_) => {
                                    if path.is_file() {
                                        if should_process_file(path, &watch_config) {
                                            // File created - process individual file
                                            let now = SystemTime::now();
                                            
                                            // Simple debouncing
                                            if let Some(last_time) = last_events.get(path) {
                                                if now.duration_since(*last_time).unwrap_or(Duration::from_secs(0)) 
                                                    < watch_config.debounce_duration {
                                                    continue; // Skip if within debounce period
                                                }
                                            }
                                            
                                            last_events.insert(path.clone(), now);
                                            info!("New file created: {}", path.display());
                                            
                                            // Create modified args for single file ingestion
                                            let mut single_file_args = ingest_args.clone();
                                            single_file_args.root_fs_path = vec![path.to_string_lossy().to_string()];
                                            single_file_args.watch = false; // Prevent infinite recursion
                                            
                                            // Call the core ingestion function (non-async, no recursion)
                                            match ingest_files_core(0, &single_file_args, None, vec![]) {
                                                Ok(_) => {
                                                    info!("   New file ingested successfully");
                                                }
                                                Err(e) => {
                                                    error!("   Failed to ingest new file: {}", e);
                                                }
                                            }
                                        }
                                    } else if path.is_dir() {
                                        let now = SystemTime::now();

                                        if let Some(last_time) = last_events.get(path) {
                                            if now.duration_since(*last_time).unwrap_or(Duration::from_secs(0))
                                                < watch_config.debounce_duration {
                                                continue;
                                            }
                                        }

                                        last_events.insert(path.clone(), now);
                                        info!("New directory detected: {}", path.display());

                                        tokio::time::sleep(Duration::from_millis(200)).await;

                                        info!("Scanning directory for files to ingest...");
                                        let walker = walkdir::WalkDir::new(path).into_iter();
                                        let mut files_found = 0;
                                        let mut files_ingested = 0;

                                        for entry in walker.filter_map(Result::ok) {
                                            let entry_path = entry.path();
                                            if entry_path.is_file() && should_process_file(entry_path, &watch_config) {
                                                files_found += 1;

                                                info!("   Processing file: {}", entry_path.display());
                                                let mut single_file_args = ingest_args.clone();
                                                single_file_args.root_fs_path = vec![entry_path.to_string_lossy().to_string()];
                                                single_file_args.watch = false;

                                                match ingest_files_core(0, &single_file_args, None, vec![]) {
                                                    Ok(_) => {
                                                        files_ingested += 1;
                                                        info!("      File ingested successfully");
                                                    }
                                                    Err(e) => {
                                                        error!("      Failed to ingest file: {}", e);
                                                    }
                                                }
                                            }
                                        }

                                        if files_found > 0 {
                                            info!("   Directory scan completed: {} files found, {} processed", files_found, files_ingested);
                                        } else {
                                            info!("   No eligible files found in directory: {}", path.display());
                                        }
                                    }
                                }
                                EventKind::Modify(_) => {
                                    // File modified - check if it should be updated or ingested as new
                                    if path.is_file() && should_process_file(path, &watch_config) {
                                        let now = SystemTime::now();
                                        
                                        // Simple debouncing
                                        if let Some(last_time) = last_events.get(path) {
                                            if now.duration_since(*last_time).unwrap_or(Duration::from_secs(0)) 
                                                < watch_config.debounce_duration {
                                                continue; // Skip if within debounce period
                                            }
                                        }
                                        
                                        last_events.insert(path.clone(), now);
                                        info!("File modification detected: {}", path.display());
                                        
                                        // Check if file exists in database and handle as update or new ingestion
                                        match handle_file_modification(path, ingest_args) {
                                            Ok(was_updated) => {
                                                if !was_updated {
                                                    // File wasn't in database, treat as new file
                                                    info!("   File not found in database, treating as new file");
                                                    let mut single_file_args = ingest_args.clone();
                                                    single_file_args.root_fs_path = vec![path.to_string_lossy().to_string()];
                                                    single_file_args.watch = false; // Prevent infinite recursion
                                                    
                                                    match ingest_files_core(0, &single_file_args, None, vec![]) {
                                                        Ok(_) => {
                                                            info!("   File ingested as new successfully");
                                                        }
                                                        Err(e) => {
                                                            error!("   Failed to ingest file as new: {}", e);
                                                        }
                                                    }
                                                }
                                                // If was_updated is true, the function already handled it
                                            }
                                            Err(e) => {
                                                error!("   Failed to handle file modification: {}", e);
                                            }
                                        }
                                    }
                                }
                                EventKind::Remove(_) => {
                                    // File deleted - check if it was previously processed and should be handled
                                    if should_process_file_deletion(path, &watch_config) {
                                        info!("File deletion detected: {}", path.display());
                                        
                                        // Handle file deletion in database
                                        match handle_file_deletion(path, ingest_args) {
                                            Ok(_) => {
                                                info!("   File deletion handled successfully");
                                            }
                                            Err(e) => {
                                                error!("   Failed to handle file deletion: {}", e);
                                            }
                                        }
                                    }
                                }
                                _ => {
                                    debug!("Unhandled event type: {:?} for path: {}", event.kind, path.display());

                                    if path.is_dir() && path.exists() {
                                        let now = SystemTime::now();

                                        if let Some(last_time) = last_events.get(path) {
                                            if now.duration_since(*last_time).unwrap_or(Duration::from_secs(0))
                                                < watch_config.debounce_duration {
                                                continue;
                                            }
                                        }

                                        last_events.insert(path.clone(), now);
                                        info!("Directory detected via non-CREATE event: {}", path.display());
                                        info!("   (This may be a moved directory - attempting to process)");

                                        tokio::time::sleep(Duration::from_millis(200)).await;

                                        info!("Scanning directory for files to ingest...");
                                        let walker = walkdir::WalkDir::new(path).into_iter();
                                        let mut files_found = 0;
                                        let mut files_ingested = 0;

                                        for entry in walker.filter_map(Result::ok) {
                                            let entry_path = entry.path();
                                            if entry_path.is_file() && should_process_file(entry_path, &watch_config) {
                                                files_found += 1;

                                                info!("   Processing file: {}", entry_path.display());
                                                let mut single_file_args = ingest_args.clone();
                                                single_file_args.root_fs_path = vec![entry_path.to_string_lossy().to_string()];
                                                single_file_args.watch = false;

                                                match ingest_files_core(0, &single_file_args, None, vec![]) {
                                                    Ok(_) => {
                                                        files_ingested += 1;
                                                        info!("      File ingested successfully");
                                                    }
                                                    Err(e) => {
                                                        error!("      Failed to ingest file: {}", e);
                                                    }
                                                }
                                            }
                                        }

                                        if files_found > 0 {
                                            info!("   Directory scan completed: {} files found, {} processed", files_found, files_ingested);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    None => {
                        info!("File watcher channel closed");
                        break;
                    }
                }
            }
            
            // Periodic cleanup
            _ = cleanup_timer.tick() => {
                let cutoff = SystemTime::now() - (watch_config.debounce_duration * 2);
                last_events.retain(|_, time| *time > cutoff);
            }
        }
    }
    
    drop(watcher);
    
    // Check the reason for termination
    if !std::path::Path::new(&ingest_args.state_db_fs_path).exists() {
        Ok("File watching terminated: Database file was deleted".to_string())
    } else {
        Ok("File watching daemon stopped".to_string())
    }
}

// Helper function for file filtering
fn should_process_file(path: &std::path::Path, config: &WatchConfig) -> bool {
    let file_name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");

    // Skip hidden files and directories
    if file_name.starts_with('.') && file_name != "." && file_name != ".." {
        return false;
    }

    // Check ignore patterns
    for pattern in &config.ignore_patterns {
        if matches_simple_pattern(file_name, pattern) {
            return false;
        }
    }

    // If include patterns are specified, file must match at least one
    if !config.include_patterns.is_empty() {
        for pattern in &config.include_patterns {
            if matches_simple_pattern(file_name, pattern) {
                return true;
            }
        }
        return false;
    }

    true
}

// Check if a file deletion should be processed based on include/ignore patterns
fn should_process_file_deletion(path: &std::path::Path, config: &WatchConfig) -> bool {
    let file_name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("");

    // Skip hidden files and directories
    if file_name.starts_with('.') && file_name != "." && file_name != ".." {
        return false;
    }

    // If include patterns are specified, file must match at least one to be processed
    if !config.include_patterns.is_empty() {
        for pattern in &config.include_patterns {
            if matches_simple_pattern(file_name, pattern) {
                return true;
            }
        }
        return false;
    }

    // If no include patterns, process deletion unless it matches ignore patterns
    for pattern in &config.ignore_patterns {
        if matches_simple_pattern(file_name, pattern) {
            return false;
        }
    }

    true
}

// Check if a file already exists in the database and handle it as an update
fn handle_file_modification(path: &std::path::Path, ingest_args: &IngestFilesArgs) -> anyhow::Result<bool> {
    // Open database connection
    let db_path = &ingest_args.state_db_fs_path;
    let conn = Connection::open(db_path)
        .with_context(|| format!("Failed to open database: {db_path}"))?;
    
    // Try to get canonical path, but with better fallback handling
    let canonical_path_str = match std::fs::canonicalize(path) {
        Ok(canonical) => canonical.to_string_lossy().to_string(),
        Err(_) => {
            // Canonicalization failed (file might be deleted or path has issues)
            // Try to manually normalize the path by resolving relative components
            let mut normalized = std::path::PathBuf::new();
            for component in path.components() {
                match component {
                    std::path::Component::CurDir => {
                        // Skip "." components
                        continue;
                    }
                    std::path::Component::ParentDir => {
                        // Handle ".." by popping the last component
                        normalized.pop();
                    }
                    _ => {
                        normalized.push(component);
                    }
                }
            }
            
            // If the path is relative, make it absolute based on current dir
            if !normalized.is_absolute() {
                if let Ok(current_dir) = std::env::current_dir() {
                    normalized = current_dir.join(normalized);
                }
            }
            
            normalized.to_string_lossy().to_string()
        }
    };
    
    // Check if this file already exists in the database and get its details
    let existing_entry = conn.query_row(
        "SELECT ur_ingest_session_fs_path_entry_id, uniform_resource_id, ingest_session_id 
         FROM ur_ingest_session_fs_path_entry 
         WHERE file_path_abs = ?1 
         ORDER BY created_at DESC 
         LIMIT 1",
        [&*canonical_path_str],
        |row| Ok((
            row.get::<_, String>(0)?, // entry_id
            row.get::<_, Option<String>>(1)?, // uniform_resource_id
            row.get::<_, String>(2)?  // ingest_session_id
        ))
    );
    
    match existing_entry {
        Ok((entry_id, uniform_resource_id_opt, session_id)) => {
            info!("   File already exists in database (entry: {}), updating content and metadata", entry_id);
            
            // First update the tracking entry to mark it as updated
            let affected_rows = conn.execute(
                "UPDATE ur_ingest_session_fs_path_entry 
                 SET ur_status = 'UPDATED', 
                     updated_at = CURRENT_TIMESTAMP,
                     elaboration = json_set(COALESCE(elaboration, '{}'), '$.last_modified', datetime('now'))
                 WHERE ur_ingest_session_fs_path_entry_id = ?1",
                [&entry_id],
            ).with_context(|| format!("Failed to mark file as updated: {canonical_path_str}"))?;
            
            if affected_rows > 0 {
                info!("   Updated tracking record for: {} (session: {})", canonical_path_str, session_id);
                
                // Re-ingest the file content by directly updating the uniform_resource
                if let Some(ur_id) = uniform_resource_id_opt {
                    info!("   Re-reading file content to update uniform_resource...");
                    
                    // Read the updated file content
                    // Try to read as text first, fall back to binary if needed
                    let (content, content_bytes) = match std::fs::read_to_string(path) {
                        Ok(text_content) => {
                            // Successfully read as text
                            let bytes = text_content.as_bytes().to_vec();
                            (text_content, bytes)
                        }
                        Err(_) => {
                            // Fall back to binary reading
                            match std::fs::read(path) {
                                Ok(binary_content) => {
                                    // Convert to string representation for binary files
                                    let text_repr = format!("Binary file ({} bytes)", binary_content.len());
                                    (text_repr, binary_content)
                                }
                                Err(e) => {
                                    error!("   Failed to read file content: {}", e);
                                    return Err(e.into());
                                }
                            }
                        }
                    };
                    
                    use sha1::{Sha1, Digest};
                    
                    // Calculate new content digest using the actual file bytes
                    let mut hasher = Sha1::new();
                    hasher.update(&content_bytes);
                    let content_digest = format!("{:x}", hasher.finalize());
                    
                    // Get file metadata
                    let metadata = std::fs::metadata(path)?;
                    let size_bytes = metadata.len() as i64;
                    
                    // Convert file modification time to Unix timestamp for SQLite
                    let last_modified_timestamp = metadata.modified()
                        .map(|time| time.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs())
                        .unwrap_or(0) as i64;
                    
                    // Update the uniform_resource content directly
                    let ur_updated = conn.execute(
                        "UPDATE uniform_resource 
                         SET content = ?1,
                             content_digest = ?2,
                             size_bytes = ?3,
                             last_modified_at = datetime(?4, 'unixepoch'),
                             updated_at = CURRENT_TIMESTAMP,
                             elaboration = json_set(COALESCE(elaboration, '{}'), '$.content_updated', datetime('now'))
                         WHERE uniform_resource_id = ?5",
                        rusqlite::params![
                            &content,  // Now this is a String, not Vec<u8>
                            &content_digest,
                            &size_bytes,
                            &last_modified_timestamp,
                            &ur_id
                        ],
                    )?;
                    
                    if ur_updated > 0 {
                        info!("   File content updated successfully (uniform_resource: {})", ur_id);
                        info!("   Updated {} bytes, digest: {}...", size_bytes, &content_digest[..16]);
                        return Ok(true);
                    } else {
                        error!("   No uniform_resource record updated");
                    }
                } else {
                    // No existing uniform_resource, fall back to new ingestion
                    info!("   No existing uniform_resource found, will treat as new file");
                    return Ok(false);
                }
                
                return Ok(true); // Indicate this was handled as an update
            }
        }
        Err(_) => {
            // File doesn't exist in database
            return Ok(false);
        }
    }
    
    Ok(false) // File doesn't exist, should be handled as new
}

// Handle file deletion by updating database records
fn handle_file_deletion(path: &std::path::Path, ingest_args: &IngestFilesArgs) -> anyhow::Result<()> {    
    // Open database connection
    let db_path = &ingest_args.state_db_fs_path;
    let conn = Connection::open(db_path)
        .with_context(|| format!("Failed to open database: {db_path}"))?;
    
    // Try to get canonical path, but with better fallback handling for deleted files
    let canonical_path_str = match std::fs::canonicalize(path) {
        Ok(canonical) => canonical.to_string_lossy().to_string(),
        Err(_) => {
            // Canonicalization failed (file is deleted or path has issues)
            // Try to manually normalize the path by resolving relative components
            let mut normalized = std::path::PathBuf::new();
            for component in path.components() {
                match component {
                    std::path::Component::CurDir => {
                        // Skip "." components
                        continue;
                    }
                    std::path::Component::ParentDir => {
                        // Handle ".." by popping the last component
                        normalized.pop();
                    }
                    _ => {
                        normalized.push(component);
                    }
                }
            }
            
            // If the path is relative, make it absolute based on current dir
            if !normalized.is_absolute() {
                if let Ok(current_dir) = std::env::current_dir() {
                    normalized = current_dir.join(normalized);
                }
            }
            
            normalized.to_string_lossy().to_string()
        }
    };
    
    // Option 1: Mark as deleted instead of removing (preserves history)
    let affected_rows = conn.execute(
        "UPDATE ur_ingest_session_fs_path_entry 
         SET ur_status = 'DELETED', 
             elaboration = json_set(COALESCE(elaboration, '{}'), '$.deleted_at', datetime('now')) 
         WHERE file_path_abs = ?1",
        [&*canonical_path_str],
    ).with_context(|| format!("Failed to update deletion status for: {canonical_path_str}"))?;
    
    if affected_rows > 0 {
        info!("   Marked {} record(s) as deleted for: {}", affected_rows, canonical_path_str);
    } else {
        // File wasn't in database, which is fine
        info!("   File not found in database (may not have been ingested): {}", canonical_path_str);
    }
    
    Ok(())
}

// Simple pattern matching for file names (supports * wildcard)
fn matches_simple_pattern(filename: &str, pattern: &str) -> bool {
    // Handle exact match first
    if pattern == "*" {
        return true;
    }
    
    if pattern == filename {
        return true;
    }

    if pattern.contains('*') {
        // Use globset for proper pattern matching
        match globset::Glob::new(pattern) {
            Ok(glob) => glob.compile_matcher().is_match(filename),
            Err(_) => {
                // Fallback to simple matching for invalid patterns
                let parts: Vec<&str> = pattern.split('*').collect();
                if parts.len() == 2 {
                    let prefix = parts[0];
                    let suffix = parts[1];
                    return filename.starts_with(prefix) && filename.ends_with(suffix);
                }
                false
            }
        }
    } else {
        filename == pattern
    }
}