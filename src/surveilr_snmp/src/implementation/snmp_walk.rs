use anyhow::{anyhow, Result};
use std::time::Duration;

use crate::{SnmpDevice, SnmpOidResult, SnmpWalkResult};

// Helper function to perform a single GETNEXT operation with owned parameters
fn perform_single_getnext(
    agent_addr: String,
    community: Vec<u8>,
    retries: i32,
    current_oid_bytes: Vec<u64>,
    device_host: String,
    device_port: u16,
    timeout: Duration,
) -> Result<(Vec<u64>, String, String)> {  // Return owned values: OID parts, value string, type string
    use snmp2::{SyncSession, Oid, Value};
    
    let current_oid = Oid::from(&current_oid_bytes[..])
        .map_err(|e| anyhow!("Failed to create SNMP OID: {:?}", e))?;
        
    let mut session = SyncSession::new_v2c(&agent_addr, &community, Some(timeout), retries)
        .map_err(|e| anyhow!("Failed to create SNMP session: {:?}", e))?;
        
    // Use GETNEXT for walking (now that OID parsing is fixed)
    let response = session.getnext(&current_oid)
        .map_err(|e| anyhow!("SNMP GET failed for {}:{}: {:?}", device_host, device_port, e))?;
        
    #[allow(clippy::useless_conversion)]
    if let Some((response_oid, value)) = response.varbinds.into_iter().next() {
        // Convert OID to owned format
        let response_oid_str = response_oid.to_id_string();
        let oid_parts: Result<Vec<u64>, _> = response_oid_str.split('.')
            .map(|s| s.parse::<u64>())
            .collect();
        let oid_parts = oid_parts.map_err(|e| anyhow!("Failed to parse response OID: {}", e))?;
        
        // Convert value to owned format
        let (value_str, oid_type) = match value {
            Value::Integer(i) => (i.to_string(), "INTEGER"),
            Value::OctetString(bytes) => {
                // Try to convert to UTF-8 string, fall back to hex if not valid
                match String::from_utf8(bytes.to_vec()) {
                    Ok(s) => (s, "OCTET STRING"),
                    Err(_) => ("(binary data)".to_string(), "OCTET STRING (binary)"),
                }
            },
            Value::ObjectIdentifier(oid) => (
                format!(".{}", oid.to_id_string()), 
                "OBJECT IDENTIFIER"
            ),
            Value::IpAddress(ip) => (format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]), "IP ADDRESS"),
            Value::Counter32(c) => (c.to_string(), "COUNTER32"),
            Value::Unsigned32(g) => (g.to_string(), "UNSIGNED32"),
            Value::Timeticks(t) => (t.to_string(), "TIMETICKS"),
            Value::Counter64(c) => (c.to_string(), "COUNTER64"),
            _ => ("Unknown".to_string(), "UNKNOWN"),
        };
        
        Ok((oid_parts, value_str, oid_type.to_string()))
    } else {
        Err(anyhow!("No response from SNMP device at {}:{}", device_host, device_port))
    }
}

pub async fn perform_snmp_walk(
    device: &SnmpDevice,
    oids: &[String],
    device_key: &str,
) -> Result<SnmpWalkResult> {
    let mut results = Vec::new();

    tracing::info!(
        "Performing SNMP walk on device {}:{} for {} OIDs",
        device.host,
        device.port,
        oids.len()
    );

    for oid in oids {
        match walk_oid(device, oid).await {
            Ok(mut oid_results) => {
                results.append(&mut oid_results);
            }
            Err(e) => {
                tracing::warn!("Failed to walk OID {} on {}: {}", oid, device.host, e);
                // Continue with other OIDs even if one fails
            }
        }
    }

    Ok(SnmpWalkResult {
        device_key: device_key.to_string(),
        host: device.host.clone(),
        results,
        timestamp: chrono::Utc::now(),
    })
}

async fn walk_oid(device: &SnmpDevice, base_oid: &str) -> Result<Vec<SnmpOidResult>> {
    tracing::debug!(
        "Walking OID {} on device {}:{}",
        base_oid,
        device.host,
        device.port
    );

    use snmp2::Oid;
    
    let _timeout = Duration::from_secs(device.timeout as u64);
    
    // Parse base OID - handle both "1.3.6.1..." and ".1.3.6.1..." formats
    let oid_parts: Result<Vec<u32>, _> = if base_oid.starts_with('.') {
        base_oid.split('.').skip(1) // Skip the leading empty part from ".1.3.6..."
            .map(|s| s.parse::<u32>())
            .collect()
    } else {
        base_oid.split('.') // No leading dot, parse all parts
            .map(|s| s.parse::<u32>())
            .collect()
    };
    
    let oid_parts = oid_parts.map_err(|e| anyhow!("Invalid OID format {}: {}", base_oid, e))?;
    let oid_u64: Vec<u64> = oid_parts.iter().map(|&x| x as u64).collect();
    let base_snmp_oid = Oid::from(&oid_u64[..]).map_err(|e| anyhow!("Failed to create SNMP OID: {:?}", e))?;
    
    let agent_addr = format!("{}:{}", device.host, device.port);
    let mut results = Vec::new();
    let mut current_oid = base_snmp_oid.clone();
    
    // Perform SNMP walk using GETNEXT operations
    loop {
        // Convert current OID to bytes for the helper function
        let current_oid_str = current_oid.to_id_string();
        let current_oid_parts: Result<Vec<u64>, _> = current_oid_str.split('.')
            .map(|s| s.parse::<u64>())
            .collect();
        let current_oid_bytes = current_oid_parts
            .map_err(|e| anyhow!("Failed to parse current OID: {}", e))?;
            
        let getnext_result = tokio::task::spawn_blocking({
            let agent_addr = agent_addr.clone();
            let community = device.community.as_bytes().to_vec();
            let retries = device.retries as i32;
            let device_host = device.host.clone();
            let device_port = device.port;
            let timeout = Duration::from_secs(device.timeout as u64);
            move || perform_single_getnext(
                agent_addr,
                community,
                retries,
                current_oid_bytes,
                device_host,
                device_port,
                timeout,
            )
        }).await.map_err(|e| anyhow!("Task join error: {}", e))?;
        
        let (response_oid_parts, value_str, oid_type) = match getnext_result {
            Ok(result) => result,
            Err(e) => {
                tracing::debug!("SNMP walk ended due to error: {}", e);
                break;
            }
        };
        
        // Check if we're still within the base OID tree
        // Convert response OID parts to u32 for comparison
        let response_parts: Vec<u32> = response_oid_parts.iter().map(|&x| x as u32).collect();
        
        if !oid_is_child_of(&response_parts, &oid_parts) {
            tracing::debug!("Walked beyond base OID tree, stopping");
            break; // Walked beyond the base OID tree
        }
        
        results.push(SnmpOidResult {
            oid: format!(".{}", response_oid_parts.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(".")),
            value: value_str,
            oid_type,
        });
        
        // Update current OID for next iteration
        current_oid = Oid::from(&response_oid_parts[..])
            .map_err(|e| anyhow!("Failed to create OID for next iteration: {:?}", e))?;
        
        // Prevent infinite loops - limit to reasonable number of results
        if results.len() > 1000 {
            tracing::warn!("SNMP walk for {} exceeded 1000 results, stopping", base_oid);
            break;
        }
    }
    
    tracing::debug!("Walk of {} returned {} results", base_oid, results.len());
    Ok(results)
}

// Helper function to check if an OID is a child of another OID
fn oid_is_child_of(child: &[u32], parent: &[u32]) -> bool {
    if child.len() <= parent.len() {
        return false;
    }
    
    for (i, &parent_part) in parent.iter().enumerate() {
        if child.get(i) != Some(&parent_part) {
            return false;
        }
    }
    
    true
}

pub fn get_default_oids() -> Vec<String> {
    vec![
        // System MIB
        "1.3.6.1.2.1.1".to_string(),          // System group
        
        // Interface MIB  
        "1.3.6.1.2.1.2.2.1.2".to_string(),   // Interface names
        "1.3.6.1.2.1.2.2.1.8".to_string(),   // Interface operational status
        "1.3.6.1.2.1.2.2.1.10".to_string(),  // Interface bytes in
        "1.3.6.1.2.1.2.2.1.16".to_string(),  // Interface bytes out
        
        // SNMP MIB
        "1.3.6.1.2.1.11".to_string(),        // SNMP group
        
        // Host Resources MIB
        "1.3.6.1.2.1.25.1.1".to_string(),    // Host uptime
        "1.3.6.1.2.1.25.2.2".to_string(),    // Storage table
        "1.3.6.1.2.1.25.3.3".to_string(),    // Processor table
    ]
}