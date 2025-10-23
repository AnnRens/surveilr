use rusqlite::Transaction;
use serde::{Deserialize, Serialize};

pub mod cmd;
pub mod implementation;

pub use cmd::SnmpArgs;

pub(crate) const SNMP_DEVICE_INSERT_SQL: &str = "INSERT INTO surveilr_snmp_device (
    surveilr_snmp_device_id, device_key, snmp_host, snmp_port, snmp_community, snmp_version, 
    snmp_timeout, snmp_retries, device_type, device_description, last_seen, device_id, behavior_id
) VALUES (ulid(), ulid(), ?, ?, ?, ?, ?, ?, ?, ?, CURRENT_TIMESTAMP, ?, ?) 
ON CONFLICT (snmp_host, snmp_port) DO UPDATE SET 
    last_seen = CURRENT_TIMESTAMP, 
    updated_at = CURRENT_TIMESTAMP,
    snmp_community = EXCLUDED.snmp_community,
    device_description = EXCLUDED.device_description
RETURNING device_key;";

pub(crate) const SNMP_COLLECTION_INSERT_SQL: &str = "INSERT INTO surveilr_snmp_collection (
    surveilr_snmp_collection_id, device_key, oid, oid_value, oid_type, collected_at
) VALUES (ulid(), ?, ?, ?, ?, CURRENT_TIMESTAMP) 
ON CONFLICT (device_key, oid, collected_at) DO UPDATE SET 
    oid_value = EXCLUDED.oid_value,
    oid_type = EXCLUDED.oid_type,
    updated_at = CURRENT_TIMESTAMP
RETURNING surveilr_snmp_collection_id;";

pub(crate) const BEHAVIOUR_CONFIG_SELECT_SQL: &str =
    "SELECT behavior_conf_json FROM behavior WHERE behavior_id = ?;";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SnmpDevice {
    pub host: String,
    pub port: u16,
    pub community: String,
    pub version: String,
    pub timeout: u32,
    pub retries: u32,
    pub device_type: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SnmpOidResult {
    pub oid: String,
    pub value: String,
    pub oid_type: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SnmpWalkResult {
    pub device_key: String,
    pub host: String,
    pub results: Vec<SnmpOidResult>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SnmpBehaviorConfig {
    #[serde(rename = "snmp-devices")]
    pub devices: Vec<SnmpDevice>,
    #[serde(rename = "snmp-oids")]
    pub oids: Vec<String>,
    #[serde(rename = "snmp-interval")]
    pub interval: Option<u64>,
    #[serde(rename = "results-uniform-resource-store")]
    pub store_in_uniform_resource: Option<bool>,
}

pub fn get_all_snmp_devices(tx: &Transaction) -> rusqlite::Result<Vec<String>> {
    let mut stmt = tx.prepare("SELECT device_key FROM surveilr_snmp_device WHERE status = 'active' AND last_seen > datetime('now', '-1 day')")?;
    
    let device_keys_iter = stmt.query_map([], |row| row.get::<_, String>(0))?;
    
    let mut device_keys = Vec::new();
    for device_key_result in device_keys_iter {
        device_keys.push(device_key_result?);
    }
    
    Ok(device_keys)
}