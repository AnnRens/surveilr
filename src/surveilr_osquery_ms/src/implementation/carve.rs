// this file is direct implementation of the osquery official example: https://github.com/osquery/osquery/blob/29f4694df214bc3bd4e7210873e05bb19374888b/tools/tests/test_http_server.py
// the only difference is that we use the RSSD for state management
// before you change anything here, file carving is very very detailed, so please go through the example extremely well

use base64::{engine::general_purpose, Engine as _};
use chrono::Local;
use rand::distributions::Alphanumeric;
use rand::{thread_rng, Rng};
use resource::Attachment;
use resource_serde::cmd::{CarverTaskParams, CarverTaskState, IngestTasksArgs};
use resource_serde::ingest::{ingest_tasks, INS_UR_SQL};
use rusqlite::{params, Error, OptionalExtension, Transaction};
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs::{create_dir_all, File};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::implementation::{get_behaviour_and_device_id, start_session};
use crate::{
    CarveBlockRequest, CarveBlockResponse, CarveInitRequest, CarveInitResponse, CarveSession,
    Carver, PostProcessType,
};

pub fn start_carve(
    tx: &Transaction,
    payload: &CarveInitRequest,
    carver: &Carver,
) -> rusqlite::Result<CarveInitResponse> {
    // println!("Carve Init Request: {payload:#?}");

    let exists: bool = tx
        .query_row(
            "SELECT 1 FROM surveilr_osquery_ms_node WHERE node_key = ?1",
            params![payload.node_key],
            |_| Ok(true),
        )
        .optional()?
        .unwrap_or(false);

    if !exists {
        return Err(Error::ModuleError("Invalid node key".to_string()));
    }

    // Check size limits
    if payload.carve_size > carver.carve_max_size {
        return Err(Error::ModuleError(format!(
            "Carve size exceeds maximum allowed size: {} > {}",
            payload.carve_size, carver.carve_max_size
        )));
    }

    if payload.block_count > carver.carve_max_blocks {
        return Err(Error::ModuleError(format!(
            "Block count exceeds maximum allowed blocks: {} > {}",
            payload.block_count, carver.carve_max_blocks
        )));
    }

    let session_id: String = thread_rng()
        .sample_iter(&Alphanumeric)
        .take(10)
        .map(char::from)
        .collect();

    let carve_path = Path::new(&carver.carved_content_home);
    if !carve_path.exists() {
        create_dir_all(carve_path)
            .map_err(|e| Error::ModuleError(format!("Failed to create carve directory: {}", e)))?;
    }

    let mut file_carve_map = carver.file_carve_map.lock().unwrap();
    file_carve_map.insert(
        session_id.clone(),
        CarveSession {
            block_count: payload.block_count,
            block_size: payload.block_size,
            blocks_received: HashMap::new(),
            carve_size: payload.carve_size,
            carve_guid: payload.carve_id.clone(),
            node_key: payload.node_key.clone(),
        },
    );

    let elaboration: Option<String> = tx
        .query_row(
            "SELECT dq.query_id, dq.elaboration
     FROM surveilr_osquery_ms_distributed_result dr
     JOIN surveilr_osquery_ms_distributed_query dq ON dr.query_id = dq.query_id
     WHERE json_extract(dr.results, '$[0].carve_guid') = ? 
     AND dr.node_key = ?",
            params![payload.carve_id, payload.node_key],
            |row| row.get(1),
        )
        .optional()?;

    tx.execute(
        "INSERT INTO surveilr_osquery_ms_carve (
            surveilr_osquery_ms_carve_id,
            node_key,
            session_id,
            carve_guid,
            carve_size,
            block_count,
            block_size,
            received_blocks,
            status,
            start_time,
            elaboration
        ) VALUES (ulid(), ?, ?, ?, ?, ?, ?, 0, 'STARTING', CURRENT_TIMESTAMP, ?)",
        params![
            payload.node_key,
            session_id,
            payload.carve_id,
            payload.carve_size,
            payload.block_count,
            payload.block_size,
            elaboration
        ],
    )?;

    Ok(CarveInitResponse { session_id })
}

pub fn continue_carve(
    tx: &Transaction,
    payload: &CarveBlockRequest,
    carve_dir: &str,
    file_carve_map: &Arc<Mutex<HashMap<String, CarveSession>>>,
) -> rusqlite::Result<CarveBlockResponse> {
    let mut file_carve_map = file_carve_map.lock().unwrap();

    let session = match file_carve_map.get_mut(&payload.session_id) {
        Some(session) => session,
        None => {
            return Err(Error::ModuleError(format!(
                "Invalid session ID: {}",
                payload.session_id
            )))
        }
    };

    let node_key = session.node_key.clone();

    if session.blocks_received.contains_key(&payload.block_id) {
        return Ok(CarveBlockResponse { success: true });
    }

    if payload.block_id >= session.block_count {
        return Err(Error::ModuleError(format!(
            "Block ID out of range: {} >= {}",
            payload.block_id, session.block_count
        )));
    }

    // save the block data
    session
        .blocks_received
        .insert(payload.block_id, payload.data.clone());

    tx.execute(
        "UPDATE surveilr_osquery_ms_carve SET 
            received_blocks = received_blocks + 1,
            status = 'IN_PROGRESS',
            updated_at = CURRENT_TIMESTAMP
         WHERE session_id = ?",
        params![payload.session_id],
    )?;

    // check if all blocks are complete, then reassemble file
    if session.blocks_received.len() as u32 == session.block_count {
        let node_carve_dir = format!("{}/{}", carve_dir, node_key);
        create_dir_all(&node_carve_dir).map_err(|e| {
            Error::ModuleError(format!("Failed to create node carve directory: {}", e))
        })?;

        let out_file_name = format!("{}/{}", node_carve_dir, session.carve_guid);

        let first_block_data = general_purpose::STANDARD
            .decode(session.blocks_received.get(&0).unwrap())
            .map_err(|e| Error::ModuleError(format!("Failed to decode base64: {}", e)))?;

        // zstd compression or not. this will always be zstd compressed since I dictate the flags that will be passed to osqueryd
        // just adding .tar here on the off chance the user does not add the compression flag due to one reason or the other.
        // again, i didn't come up with these bytes myself (not that brilliant), please go through the official osquery implementation up top
        let file_ext = if first_block_data.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
            ".zst"
        } else {
            ".tar"
        };

        let out_file_path = format!("{}{}", out_file_name, file_ext);

        let mut output_file = File::create(&out_file_path)
            .map_err(|e| Error::ModuleError(format!("Failed to create output file: {}", e)))?;

        // put all blocks to the file in order
        for block_id in 0..session.block_count {
            if let Some(block_data) = session.blocks_received.get(&block_id) {
                let decoded = general_purpose::STANDARD
                    .decode(block_data)
                    .map_err(|e| Error::ModuleError(format!("Failed to decode base64: {}", e)))?;

                output_file
                    .write_all(&decoded)
                    .map_err(|e| Error::ModuleError(format!("Failed to write to file: {}", e)))?;
            } else {
                return Err(Error::ModuleError(format!("Missing block {}", block_id)));
            }
        }

        tx.execute(
            "UPDATE surveilr_osquery_ms_carve SET 
                status = 'COMPLETED',
                completion_time = CURRENT_TIMESTAMP,
                carve_path = ?,
                updated_at = CURRENT_TIMESTAMP
             WHERE session_id = ?",
            params![&out_file_path, payload.session_id],
        )?;

        file_carve_map.remove(&payload.session_id);

        let query_metadata: Option<String> = tx
            .query_row(
                "SELECT elaboration
             FROM surveilr_osquery_ms_carve 
             WHERE session_id = ?1",
                params![payload.session_id],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .unwrap_or(None);

        // println!("carve continua: {query_metadata:#?}");

        // Parse processing instructions
        let mut store_in_ur = false;
        let mut post_process = None::<PostProcessType>;
        let mut final_notebook_cell_id = None;

        if let Some(metadata_str) = query_metadata.clone() {
            if let Ok(metadata_json) = serde_json::from_str::<serde_json::Value>(&metadata_str) {
                if let Some(persist) = metadata_json.get("persist_as_ur") {
                    if let Some(persist_bool) = persist.as_bool() {
                        store_in_ur = persist_bool;
                    }
                }

                if let Some(cell_id) = metadata_json.get("notebook_cell_id") {
                    if let Some(id) = cell_id.as_str() {
                        final_notebook_cell_id = Some(id.to_string());
                    }
                }

                if let Some(post) = metadata_json.get("post_process") {
                    if let Ok(post_type) = serde_json::from_value::<PostProcessType>(post.clone()) {
                        post_process = Some(post_type);
                    }
                }
            }
        }

        process_carved_file(
            tx,
            &out_file_path,
            &node_key,
            store_in_ur,
            final_notebook_cell_id.clone(),
        )
        .map_err(|e| Error::ModuleError(format!("Failed to process carved file: {}", e)))?;

        // Apply notebook-specific processing if we have the info
        if let Some(post_type) = post_process {
            if let Some(cell_id) = final_notebook_cell_id {
                println!(
                    "Applying post-processing of type {:?} for cell ID {}",
                    post_type, cell_id
                );
                match post_type {
                    PostProcessType::Sqlite => {
                        let query = tx.query_row(
                            "SELECT interpretable_code FROM code_notebook_cell WHERE code_notebook_cell_id = ?1",
                            params![cell_id],
                            |row| row.get::<_, String>(0),
                        )?;
                        println!("Executing SQL from notebook cell: {}", cell_id);
                        tx.execute_batch(&query)?;
                    }
                    PostProcessType::CapturableExecutable => {
                        println!("Processing executable from notebook cell: {}", cell_id);
                        process_executable(tx, &out_file_path, &node_key, &cell_id)?;
                    }
                    PostProcessType::LogTypical => {
                        println!(
                            "Standard logging for carved file from notebook cell: {}",
                            cell_id
                        );
                    }
                }
            }
        }
    }

    Ok(CarveBlockResponse { success: true })
}

// fn process_executable(
//     tx: &Transaction,
//     file_path: &str,
//     node_key: &str,
//     cell_id: &str,
// ) -> rusqlite::Result<()> {
//     //todo: find the path file(use notebook name) in the node_key dir to execute the interpretable code upon, instead of file_path, take in the content home dir
//     let interpretable_code = tx.query_row(
//         "SELECT interpretable_code FROM code_notebook_cell WHERE code_notebook_cell_id = ?1",
//         params![cell_id],
//         |row| row.get::<_, String>(0),
//     )?;

//     let node_hostname: String = tx.query_row(
//         "SELECT 
//             host_identifier
//         FROM surveilr_osquery_ms_node 
//         WHERE node_key = ?1",
//         params![node_key],
//         |row| row.get(0),
//     )?;

//     let path = Path::new(file_path);
//     if !path.exists() {
//         return Err(Error::ModuleError(format!(
//             "Executable file not found: {}",
//             file_path
//         )));
//     }

//     let state_db_fs_path =
//         tx.query_row("PRAGMA database_list", [], |row| row.get::<_, String>(2))?;

//     let ingest_args = IngestTasksArgs {
//         state_db_fs_path: state_db_fs_path.clone(),
//         state_db_init_sql: Vec::new(),
//         stdin: true,
//         stats: false,
//         stats_json: false,
//     };

//     let task_with_metadata = format!(
//         "# Carved File: {}\n# Node Key: {}\n# Notebook Cell ID: {}\n\n{}",
//         file_path, node_key, cell_id, interpretable_code
//     );
//     // println!("{task_with_metadata}");
//     let task_params = CarverTaskParams {
//         tx,
//         input_string: &task_with_metadata,
//         db_path: &state_db_fs_path,
//         state: CarverTaskState {
//             carved_file_path: file_path.to_string(),
//             node_id: node_key.to_string(),
//             host_name: node_hostname,
//         },
//     };

//     match ingest_tasks(0, &ingest_args, None, Some(&task_params)) {
//         Ok(_ingest_session_id) => {
//             // println!("{ingest_session_id:#?}");
//         }
//         Err(e) => {
//             eprintln!("{e}");
//         }
//     };
//     Ok(())
// }

pub fn process_carved_file(
    tx: &Transaction,
    file_path: &str,
    node_key: &str,
    store_in_ur: bool,
    notebook_id: Option<String>,
) -> anyhow::Result<()> {
    let extracted_files = extract_carved_files_to_disk(tx, file_path)?;
    create_or_update_manifest(tx, file_path, node_key, &extracted_files, notebook_id)?;

    if store_in_ur {
        store_extracted_files_in_ur(tx, node_key, &extracted_files)?;
    }

    Ok(())
}

fn process_executable(
    tx: &Transaction,
    file_path: &str,
    node_key: &str,
    cell_id: &str,
) -> rusqlite::Result<()> {
    let interpretable_code = tx.query_row(
        "SELECT interpretable_code FROM code_notebook_cell WHERE code_notebook_cell_id = ?1",
        params![cell_id],
        |row| row.get::<_, String>(0),
    )?;

    let node_hostname: String = tx.query_row(
        "SELECT 
            host_identifier
        FROM surveilr_osquery_ms_node 
        WHERE node_key = ?1",
        params![node_key],
        |row| row.get(0),
    )?;

    let archive_path = Path::new(file_path);
    let extracted_dir = archive_path.parent().unwrap().to_path_buf();

    let mut stmt = tx.prepare(
        "SELECT path FROM surveilr_osquery_ms_carved_extracted_file WHERE carve_guid = ?1",
    )?;
    let extracted_files = stmt.query_map(
        params![archive_path.file_stem().unwrap().to_string_lossy()],
        |row| row.get::<_, String>(0),
    )?;

    let mut files_processed = 0;

    for file_result in extracted_files {
        let extracted_file_path = file_result?;

        println!("Processing extracted file: {}", extracted_file_path);

        let params = CarverTaskParams {
            tx,
            input_string: &interpretable_code,
            db_path: &tx.query_row("PRAGMA database_list", [], |row| row.get::<_, String>(2))?,
            state: CarverTaskState {
                carved_file_path: extracted_file_path.clone(),
                node_id: node_key.to_string(),
                host_name: node_hostname.clone(),
            },
        };

        match ingest_tasks(
            0,
            &IngestTasksArgs {
                state_db_fs_path: params.db_path.to_string(),
                state_db_init_sql: Vec::new(),
                stdin: true,
                stats: false,
                stats_json: false,
            },
            None,
            Some(&params),
        ) {
            Ok(ingest_session_id) => {
                println!(
                    "Successfully processed file {} with ingest session: {}",
                    extracted_file_path, ingest_session_id
                );
                files_processed += 1;
            }
            Err(e) => {
                eprintln!(
                    "Error processing extracted file {}: {}",
                    extracted_file_path, e
                );
            }
        };
    }

    if files_processed == 0 {
        println!(
            "No individual files processed, trying to process directory: {}",
            extracted_dir.display()
        );
    }

    //     let dir_params = CarverTaskParams {
    //         tx,
    //         input_string: &interpretable_code,
    //         db_path: &tx.query_row("PRAGMA database_list", [], |row| row.get::<_, String>(2))?,
    //         state: CarverTaskState {
    //             carved_file_path: file_path.to_string(),
    //             node_id: node_key.to_string(),
    //             host_name: node_hostname,
    //         },
    //     };

    //     match ingest_tasks(
    //         0,
    //         &IngestTasksArgs {
    //             state_db_fs_path: dir_params.db_path.to_string(),
    //             state_db_init_sql: Vec::new(),
    //             stdin: false,
    //             stats: false,
    //             stats_json: false,
    //         },
    //         None,
    //         Some(&dir_params),
    //     ) {
    //         Ok(ingest_session_id) => {
    //             println!(
    //                 "Successfully processed directory with ingest session: {}",
    //                 ingest_session_id
    //             );
    //         }
    //         Err(e) => {
    //             eprintln!("Error processing directory: {}", e);
    //         }
    //     };
    // }

    Ok(())
}

fn extract_carved_files_to_disk(
    tx: &Transaction,
    file_path: &str,
) -> anyhow::Result<Vec<ExtractedFile>> {
    use std::fs;

    let path = Path::new(file_path);
    if !path.exists() {
        return Err(anyhow::anyhow!("File not found: {}", file_path));
    }

    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?;

    let carve_guid = path.file_stem().unwrap().to_string_lossy().to_string();
    let node_dir = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Unable to determine node directory"))?;

    let mut file = File::open(path)?;
    let mut content = Vec::new();
    file.read_to_end(&mut content)?;

    let attachment = Attachment {
        name: Some(filename.to_string()),
        uri: filename.to_string(),
        nature: path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(String::from),
        size: Some(content.len()),
        content: Some(content),
        checksum: None,
    };

    let attachments = match attachment.decompress() {
        Ok(Some(attachments)) => attachments,
        Ok(None) => vec![attachment],
        Err(err) => return Err(anyhow::anyhow!("Error extracting attachments: {}", err)),
    };

    let mut extracted_files = Vec::new();

    for attachment in attachments {
        let uri = attachment
            .name
            .clone()
            .unwrap_or_else(|| "unnamed_file".to_string());

        let clean_uri = if uri.contains("osquery_carve_") {
            // the extracted file from the archive usually includes patterns like /tmp/osquery_carve_GUID/actual/path
            // so, we need to remove it first
            if let Some(actual_path) = uri.split("/osquery_carve_").nth(1) {
                if let Some(path_index) = actual_path.find('/') {
                    actual_path[path_index..].to_string()
                } else {
                    Path::new(&uri)
                        .file_name()
                        .and_then(|f| f.to_str())
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "unnamed_file".to_string())
                }
            } else {
                uri
            }
        } else {
            uri
        };

        let content = attachment.content.clone().unwrap_or_default();

        let content_digest = attachment.checksum.clone().unwrap_or_else(|| {
            let mut hasher = Sha1::new();
            hasher.update(&content);
            format!("{:x}", hasher.finalize())
        });

        let size_bytes = attachment.size.unwrap_or(content.len());
        let nature = attachment.nature.clone();

        let extract_path = node_dir.join(clean_uri.trim_start_matches('/'));

        if let Some(parent) = extract_path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(&extract_path, &content)?;

        extracted_files.push(ExtractedFile {
            path: extract_path.to_string_lossy().into_owned(),
            uri: clean_uri,
            content,
            content_digest,
            size_bytes,
            nature,
        });
    }

    for file in &extracted_files {
        tx.execute(
            "INSERT INTO surveilr_osquery_ms_carved_extracted_file (
                surveilr_osquery_ms_carved_extracted_file_id, 
                carve_guid, 
                path, 
                size_bytes, 
                content_digest, 
                extracted_at
            ) VALUES (ulid(), ?, ?, ?, ?, CURRENT_TIMESTAMP)",
            params![
                carve_guid,
                file.path,
                file.size_bytes as i64,
                file.content_digest,
            ],
        )?;
    }

    Ok(extracted_files)
}

struct ExtractedFile {
    path: String,
    uri: String,
    content: Vec<u8>,
    content_digest: String,
    size_bytes: usize,
    nature: Option<String>,
}

fn create_or_update_manifest(
    tx: &Transaction,
    file_path: &str,
    node_key: &str,
    extracted_files: &[ExtractedFile],
    notebook_id: Option<String>,
) -> anyhow::Result<()> {
    use serde_yaml;
    use std::fs;

    let path = Path::new(file_path);

    let node_dir = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("Unable to determine node directory"))?;

    let node_info = tx.query_row(
        "SELECT 
            node_key, 
            host_identifier, 
            tls_cert_subject, 
            os_version, 
            platform, 
            last_seen,
            osquery_version,
            osquery_build_platform
        FROM surveilr_osquery_ms_node 
        WHERE node_key = ?1",
        params![node_key],
        |row| {
            Ok(serde_json::json!({
                "node_key": row.get::<_, String>(0)?,
                "host_identifier": row.get::<_, String>(1)?,
                "tls_cert_subject": row.get::<_, Option<String>>(2)?,
                "os_version": row.get::<_, String>(3)?,
                "platform": row.get::<_, String>(4)?,
                "last_seen": row.get::<_, String>(5)?,
                "osquery_version": row.get::<_, String>(6)?,
                "osquery_build_platform": row.get::<_, String>(7)?,
                "carved_files": {
                    "original_archive": file_path.to_string(),
                    "extracted_files": extracted_files.iter().map(|f| f.path.clone()).collect::<Vec<_>>(),
                },
                "carve_time": Local::now().to_rfc3339(),
                "notebook_id": notebook_id
            }))
        },
    )?;

    let manifest_path = node_dir.join("MANIFEST.yml");
    let manifest_content = serde_yaml::to_string(&node_info)?;
    fs::write(&manifest_path, manifest_content)?;

    Ok(())
}

fn store_extracted_files_in_ur(
    tx: &Transaction,
    node_key: &str,
    extracted_files: &[ExtractedFile],
) -> anyhow::Result<()> {
    let (behaviour, device_id, behaviour_id) = get_behaviour_and_device_id(node_key, tx)?;
    let ingest_session_id = start_session(tx, &behaviour_id, &device_id, &behaviour)?;

    for file in extracted_files {
        let _ur_id = tx.query_row(
            INS_UR_SQL,
            params![
                device_id,
                ingest_session_id,
                &None::<String>,
                &file.uri,
                &file.nature,
                &file.content,
                &file.content_digest,
                file.size_bytes as i64,
                &None::<String>,
                &None::<String>,
                &None::<String>,
                &None::<String>,
                &None::<String>,
            ],
            |row| row.get::<_, String>(0),
        )?;
    }

    Ok(())
}

pub fn list_carves(
    conn: &rusqlite::Connection,
    status_filter: Option<&str>,
) -> rusqlite::Result<Vec<serde_json::Value>> {
    let mut sql = "SELECT 
                      surveilr_osquery_ms_carve_id,
                      node_key,
                      session_id,
                      carve_guid,
                      carve_size,
                      block_count,
                      block_size,
                      received_blocks,
                      carve_path,
                      status,
                      start_time,
                      completion_time
                  FROM 
                      surveilr_osquery_ms_carve"
        .to_string();

    if status_filter.is_some() {
        sql.push_str(" WHERE status = ?1");
    }

    sql.push_str(" ORDER BY start_time DESC");

    let mut stmt = conn.prepare(&sql)?;

    let map_fn = |row: &rusqlite::Row| -> rusqlite::Result<Value> {
        Ok(serde_json::json!({
            "id": row.get::<_, String>(0)?,
            "node_key": row.get::<_, String>(1)?,
            "session_id": row.get::<_, String>(2)?,
            "carve_guid": row.get::<_, String>(3)?,
            "carve_size": row.get::<_, i64>(4)?,
            "block_count": row.get::<_, i32>(5)?,
            "block_size": row.get::<_, i32>(6)?,
            "received_blocks": row.get::<_, i32>(7)?,
            "carve_path": row.get::<_, Option<String>>(8)?,
            "status": row.get::<_, String>(9)?,
            "start_time": row.get::<_, String>(10)?,
            "completion_time": row.get::<_, Option<String>>(11)?,
        }))
    };

    let carve_iter = if let Some(status) = status_filter {
        stmt.query_map(params![status], map_fn)?
    } else {
        stmt.query_map([], map_fn)?
    };

    let mut carves = Vec::new();
    for carve in carve_iter {
        carves.push(carve?);
    }

    Ok(carves)
}
