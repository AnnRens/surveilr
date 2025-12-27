use anyhow::{anyhow, Result};
use std::net::Ipv4Addr;
use std::str::FromStr;
use std::time::Duration;

use crate::{SnmpDevice, SnmpOidResult};

pub struct NetworkRange {
    pub base_ip: Ipv4Addr,
    pub subnet_mask: u8,
}

impl FromStr for NetworkRange {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split('/').collect();
        if parts.len() != 2 {
            return Err(anyhow!("Invalid network format. Expected CIDR notation like 192.168.1.0/24"));
        }

        let base_ip = Ipv4Addr::from_str(parts[0])?;
        let subnet_mask: u8 = parts[1].parse()?;

        if subnet_mask > 32 {
            return Err(anyhow!("Invalid subnet mask. Must be between 0 and 32"));
        }

        Ok(NetworkRange { base_ip, subnet_mask })
    }
}

impl NetworkRange {
    pub fn hosts(&self) -> Vec<Ipv4Addr> {
        let mut hosts = Vec::new();
        let host_bits = 32 - self.subnet_mask;
        
        // Special case for /32 (single host) and /31 networks
        if self.subnet_mask == 32 {
            // Single host - just return the base IP
            hosts.push(self.base_ip);
            return hosts;
        }
        
        if self.subnet_mask == 31 {
            // Point-to-point link - return both addresses
            let base_u32 = u32::from(self.base_ip);
            let network_mask = !((1 << host_bits) - 1);
            let network_address = base_u32 & network_mask;
            hosts.push(Ipv4Addr::from(network_address));
            hosts.push(Ipv4Addr::from(network_address + 1));
            return hosts;
        }
        
        // Standard networks - exclude network and broadcast addresses
        let num_hosts = 2_u32.pow(host_bits as u32) - 2;
        let base_u32 = u32::from(self.base_ip);
        let network_mask = !((1 << host_bits) - 1);
        let network_address = base_u32 & network_mask;

        for i in 1..=num_hosts {
            let host_address = network_address + i;
            hosts.push(Ipv4Addr::from(host_address));
        }

        hosts
    }
}

pub async fn discover_snmp_devices(
    network: &str,
    community: &str,
    version: &str,
    timeout: u32,
    retries: u32,
) -> Result<Vec<SnmpDevice>> {
    let network_range = NetworkRange::from_str(network)?;
    let hosts = network_range.hosts();

    let mut discovered_devices = Vec::new();
    let timeout_duration = Duration::from_secs(timeout as u64);

    tracing::info!("Scanning {} hosts in network {} (parallel)", hosts.len(), network);

    // Use futures to test hosts in parallel with concurrency limit
    use futures::stream::{FuturesUnordered, StreamExt};
    
    let mut futures = FuturesUnordered::new();
    
    for host in hosts {
        let host_str = host.to_string();
        let community = community.to_string();
        let version = version.to_string();
        
        futures.push(async move {
            let result = test_snmp_device(&host_str, 161, &community, &version, timeout_duration, retries).await;
            (host_str, result)
        });
    }
    
    // Process results as they complete
    while let Some((host, result)) = futures.next().await {
        match result {
            Ok(Some(device)) => {
                tracing::info!("Discovered SNMP device: {}", host);
                discovered_devices.push(device);
            }
            Ok(None) => {
                // Device responded but no SNMP
                tracing::debug!("Host {} does not support SNMP", host);
            }
            Err(e) => {
                tracing::debug!("Failed to test SNMP on {}: {}", host, e);
            }
        }
    }

    tracing::info!("Discovery complete. Found {} SNMP devices", discovered_devices.len());
    Ok(discovered_devices)
}

pub async fn test_snmp_device(
    host: &str,
    port: u16,
    community: &str,
    version: &str,
    timeout: Duration,
    retries: u32,
) -> Result<Option<SnmpDevice>> {
    // For now, we'll implement a basic SNMP test
    // In a real implementation, this would use the snmp crate to perform an actual SNMP query
    
    // Try to get system description OID (1.3.6.1.2.1.1.1.0)
    // Run the sync SNMP operation in a blocking task
    let result = tokio::task::spawn_blocking({
        let host = host.to_string();
        let community = community.to_string();
        move || perform_snmp_get(&host, port, &community, "1.3.6.1.2.1.1.1.0", timeout, retries)
    }).await.map_err(|e| anyhow!("Task join error: {}", e))?;
    
    match result {
        Ok(result) => {
            let device = SnmpDevice {
                host: host.to_string(),
                port,
                community: community.to_string(),
                version: version.to_string(),
                timeout: timeout.as_secs() as u32,
                retries,
                device_type: Some("discovered".to_string()),
                description: Some(result.value),
            };
            Ok(Some(device))
        }
        Err(e) => {
            tracing::debug!("SNMP test failed for {}: {}", host, e);
            Ok(None)
        }
    }
}

fn perform_snmp_get(
    host: &str,
    port: u16,
    community: &str,
    oid: &str,
    timeout: Duration,
    retries: u32,
) -> Result<SnmpOidResult> {
    tracing::debug!("Performing SNMP GET on {}:{} for OID {}", host, port, oid);
    
    use snmp2::{SyncSession, Value, Oid};
    
    // Parse OID - handle both "1.3.6.1..." and ".1.3.6.1..." formats
    let oid_parts: Result<Vec<u32>, _> = if oid.starts_with('.') {
        oid.split('.').skip(1) // Skip the leading empty part from ".1.3.6..."
            .map(|s| s.parse::<u32>())
            .collect()
    } else {
        oid.split('.') // No leading dot, parse all parts
            .map(|s| s.parse::<u32>())
            .collect()
    };
    
    let oid_parts = oid_parts.map_err(|e| anyhow!("Invalid OID format {}: {}", oid, e))?;
    let oid_u64: Vec<u64> = oid_parts.iter().map(|&x| x as u64).collect();
    let snmp_oid = Oid::from(&oid_u64[..]).map_err(|e| anyhow!("Failed to create SNMP OID: {:?}", e))?;
    
    // Create SNMP session with built-in timeout (SyncSession supports timeout directly)
    let agent_addr = format!("{}:{}", host, port);
    let mut session = SyncSession::new_v2c(&agent_addr, community.as_bytes(), Some(timeout), retries as i32)
        .map_err(|e| anyhow!("Failed to create SNMP session: {:?}", e))?;
    
    // Perform SNMP GET (timeout is handled by the session)
    let response = session.get(&snmp_oid)
        .map_err(|e| anyhow!("SNMP GET failed for {}:{}: {:?}", host, port, e))?;
    
    // Process response
    #[allow(clippy::useless_conversion)]
    if let Some((response_oid, value)) = response.varbinds.into_iter().next() {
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
        
        Ok(SnmpOidResult {
            oid: format!(".{}", response_oid.to_id_string()),
            value: value_str,
            oid_type: oid_type.to_string(),
        })
    } else {
        Err(anyhow!("No response from SNMP device at {}:{} for OID {}", host, port, oid))
    }
}