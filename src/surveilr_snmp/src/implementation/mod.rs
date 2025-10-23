use anyhow::Result;
use common::DEVICE;
use resource_serde::{
    ingest::{INS_UR_INGEST_SESSION_SQL, INS_UR_SQL},
    persist::upserted_device,
};
use rusqlite::{params, Transaction, OptionalExtension};
use serde_json::json;
use sha1::Digest;

use crate::{
    SnmpBehaviorConfig, SnmpDevice, SnmpOidResult, SnmpWalkResult,
    BEHAVIOUR_CONFIG_SELECT_SQL, SNMP_COLLECTION_INSERT_SQL, SNMP_DEVICE_INSERT_SQL,
};

pub mod discovery;
pub mod snmp_walk;

pub fn register_snmp_device(
    tx: &Transaction,
    device: &SnmpDevice,
    device_id: &str,
    behavior_id: Option<&str>,
) -> Result<String> {
    let device_key: String = tx.query_row(
        SNMP_DEVICE_INSERT_SQL,
        params![
            device.host,
            device.port,
            device.community,
            device.version,
            device.timeout,
            device.retries,
            device.device_type,
            device.description,
            device_id,
            behavior_id
        ],
        |row| row.get(0),
    )?;

    Ok(device_key)
}

pub fn store_snmp_collection(
    tx: &Transaction,
    device_key: &str,
    oid_results: &[SnmpOidResult],
) -> Result<Vec<String>> {
    let mut collection_ids = Vec::new();

    for oid_result in oid_results {
        let collection_id: String = tx.query_row(
            SNMP_COLLECTION_INSERT_SQL,
            params![
                device_key,
                oid_result.oid,
                oid_result.value,
                oid_result.oid_type
            ],
            |row| row.get(0),
        )?;
        collection_ids.push(collection_id);
    }

    Ok(collection_ids)
}

pub fn store_snmp_as_uniform_resource(
    tx: &Transaction,
    walk_result: &SnmpWalkResult,
    device_id: &str,
    ingest_session_id: &str,
) -> Result<String> {
    let content = json!({
        "surveilrSnmpDeviceKey": walk_result.device_key,
        "surveilrSnmpHost": walk_result.host,
        "surveilrSnmpTimestamp": walk_result.timestamp,
        "surveilrSnmpResults": walk_result.results
    });

    let content_digest = format!("{:x}", sha1::Sha1::digest(content.to_string().as_bytes()));

    let uniform_resource_id: String = tx.query_row(
        INS_UR_SQL,
        params![
            device_id,
            ingest_session_id,
            format!("snmp:device-data:{}", walk_result.host),
            content_digest,
            content.to_string(),
            "application/json",
            content.to_string().len() as i64,
            None::<String>, // last_modified_at
            None::<String>, // content_fm_body_attrs
            None::<String>, // frontmatter
            None::<String>  // elaboration
        ],
        |row| row.get(0),
    )?;

    // Create edge in device graph
    tx.execute(
        "INSERT INTO uniform_resource_edge (
            graph_name,
            nature,
            node_id,
            uniform_resource_id,
            elaboration
        ) VALUES (?, ?, ?, ?, ?) 
        ON CONFLICT (graph_name, nature, node_id, uniform_resource_id) DO UPDATE SET 
            elaboration = EXCLUDED.elaboration;",
        params![
            "snmp",
            "device-data",
            walk_result.device_key,
            uniform_resource_id,
            None::<String>
        ],
    )?;

    Ok(uniform_resource_id)
}

pub fn get_snmp_behavior_config(
    tx: &Transaction,
    behavior_id: &str,
) -> Result<Option<SnmpBehaviorConfig>> {
    let config_json: Option<String> = tx
        .query_row(
            BEHAVIOUR_CONFIG_SELECT_SQL,
            params![behavior_id],
            |row| row.get(0),
        )
        .optional()?;

    if let Some(json_str) = config_json {
        let config: SnmpBehaviorConfig = serde_json::from_str(&json_str)?;
        Ok(Some(config))
    } else {
        Ok(None)
    }
}

pub fn ensure_device_and_session(
    tx: &Transaction,
    device_host: &str,
) -> Result<(String, String)> {
    // Get or create device
    let (device_id, _device_state) = upserted_device(tx, &DEVICE)?;

    // Create ingest session
    let ingest_session_id: String = tx.query_row(
        INS_UR_INGEST_SESSION_SQL,
        params![
            device_id,
            None::<String>, // behavior_id
            None::<String>, // behavior_json
            chrono::Utc::now().to_rfc3339(),
            None::<String>, // ingest_finished_at
            json!({
                "snmp_agent": "surveilr_snmp",
                "snmp_host": device_host
            }).to_string()
        ],
        |row| row.get(0),
    )?;

    Ok((device_id, ingest_session_id))
}