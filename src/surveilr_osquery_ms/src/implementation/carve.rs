// this file is direct implementation of the osquery official example: https://github.com/osquery/osquery/blob/29f4694df214bc3bd4e7210873e05bb19374888b/tools/tests/test_http_server.py
// the only difference is that we use the RSSD for state management
// before you change anything here, file carving is very very detailed, so please go through the example extremely well

use base64::{engine::general_purpose, Engine as _};
use rand::distributions::Alphanumeric;
use rand::{thread_rng, Rng};
use resource::Attachment;
use rusqlite::{params, Error, OptionalExtension, Transaction};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{create_dir_all, File};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use crate::{
    CarveBlockRequest, CarveBlockResponse, CarveInitRequest, CarveInitResponse, CarveSession,
    Carver,
};

pub fn start_carve(
    tx: &Transaction,
    payload: &CarveInitRequest,
    carver: &Carver,
) -> rusqlite::Result<CarveInitResponse> {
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

    // check carve size and block count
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

    let carve_path = Path::new(&carver.carve_dir);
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
            start_time
        ) VALUES (ulid(), ?, ?, ?, ?, ?, ?, 0, 'STARTING', CURRENT_TIMESTAMP)",
        params![
            payload.node_key,
            session_id,
            payload.carve_id,
            payload.carve_size,
            payload.block_count,
            payload.block_size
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
        extract_and_print_carved_file(&out_file_path).unwrap();
    }

    Ok(CarveBlockResponse { success: true })
}

pub fn extract_and_print_carved_file(file_path: &str) -> anyhow::Result<()> {
    println!("Examining carved file: {}", file_path);

    // Check if the file exists
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(anyhow::anyhow!("File not found: {}", file_path));
    }

    // Get filename from path
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid filename"))?;

    // Read the file content
    let mut file = File::open(path)?;
    let mut content = Vec::new();
    file.read_to_end(&mut content)?;

    println!("File size: {} bytes", content.len());

    // Create an Attachment from the file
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

    // Extract all files using the decompress method
    match attachment.decompress() {
        Ok(Some(attachments)) => {
            println!("\nExtracted {} files from archive", attachments.len());
            println!("=================================");

            for (index, attachment) in attachments.iter().enumerate() {
                println!(
                    "\n[{}] File: {}",
                    index + 1,
                    attachment.name.as_deref().unwrap_or("unnamed")
                );

                if let Some(size) = attachment.size {
                    println!("Size: {} bytes", size);
                }

                if let Some(nature) = &attachment.nature {
                    println!("Type: {}", nature);
                }

                if let Some(checksum) = &attachment.checksum {
                    println!("SHA1: {}", checksum);
                }

                if let Some(content) = &attachment.content {
                    // Try to print as text if it seems like text
                    if is_printable_text(content) {
                        println!("\nContent (as text):");
                        println!("--------------------");
                        println!("{}", String::from_utf8_lossy(content));
                    } else {
                        // Just print some basic info for binary files
                        println!(
                            "Binary content, first 32 bytes: {:?}",
                            content.iter().take(32).collect::<Vec<_>>()
                        );
                    }
                    println!("--------------------");
                } else {
                    println!("No content available");
                }
            }

            Ok(())
        }
        Ok(None) => {
            println!("No files were extracted from the archive");
            Ok(())
        }
        Err(err) => {
            println!("Error extracting files: {}", err);
            Err(err)
        }
    }
}

/// Helper function to determine if content is printable text
fn is_printable_text(content: &[u8]) -> bool {
    // Consider text if:
    // - All bytes are ASCII printable characters, or
    // - Common whitespace (newline, tab, carriage return), or
    // - UTF-8 text with reasonable printable/control char ratio

    // Quick check for ASCII text
    if content
        .iter()
        .all(|&b| b.is_ascii_graphic() || b.is_ascii_whitespace())
    {
        return true;
    }

    // Check if it looks like UTF-8 with mostly printable chars
    if let Ok(text) = std::str::from_utf8(content) {
        // Count printable vs control characters
        let total_chars = text.chars().count();
        let control_chars = text
            .chars()
            .filter(|c| c.is_control() && *c != '\n' && *c != '\r' && *c != '\t')
            .count();

        // Allow up to 5% control characters
        if total_chars > 0 && (control_chars as f64 / total_chars as f64) < 0.05 {
            return true;
        }
    }

    false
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
