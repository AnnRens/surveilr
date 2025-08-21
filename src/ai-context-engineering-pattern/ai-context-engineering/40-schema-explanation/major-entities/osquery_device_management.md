---
title: "OSQuery Device Management - Endpoint Fleet Registry and Health Monitoring"
audience: ["Security Engineer", "Fleet Administrator", "DevOps Engineer", "AI Assistant"]
domain: ["Device Management", "Endpoint Security", "Fleet Monitoring", "Agent Management"]
expertise_level: "Technical"
document_type: "system_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW osQuery agents on endpoints register and are managed in the fleet.
  When users ask about "osquery devices", "endpoint management", "agent enrollment", 
  or "fleet health", they're asking about the device management system.
ai_scope: |
  Covers osQuery agent enrollment, device registry, and fleet health monitoring.
  Does NOT cover distributed queries or file carving - see related documents.
related_docs: ["osquery_distributed_queries.md", "osquery_file_carving.md"]
---

## Purpose

The OSQuery device management system provides comprehensive endpoint enrollment, fleet registry, and health monitoring capabilities that enable secure, scalable management of osQuery agents across diverse computing environments. This system ensures continuous visibility into endpoint status, agent health, and fleet operational readiness.

*(AI note: When users ask "how many devices are monitored?" or "is my endpoint connected?", they're asking about the device management system that tracks all osQuery agents in the fleet.)*

The system provides automated enrollment, health monitoring, configuration management, and comprehensive audit trails, ensuring that security teams maintain complete visibility and control over their endpoint monitoring infrastructure.

*(AI note: This is about managing the osQuery AGENTS and DEVICES, not about what queries they run or what files they extract. Those are separate capabilities.)*

## Core Device Management Concepts

### Endpoint Lifecycle Management
**OSQuery agents follow a structured lifecycle**:
- **Enrollment** → Device registers with management server and receives node key
- **Configuration** → Device receives behavioral configuration and monitoring policies
- **Active Monitoring** → Continuous health checks and policy execution
- **Health Tracking** → Last-seen timestamps and connectivity status monitoring
- **Acceleration** → Performance optimization based on operational requirements

### Device Identity and Security
**Secure device identification through multiple mechanisms**:
- **Node Key** - Unique cryptographic identifier for secure communication
- **Host Identifier** - System-derived unique device identifier
- **Device Fingerprinting** - OS version, platform, and osQuery build information
- **Behavior Configuration** - Links to monitoring policies and execution parameters

*(AI note: When users ask about "device security" in osQuery context, explain the node key system and how devices authenticate securely with the management server.)*

## Schema Tables

### surveilr_osquery_ms_node - Device Registry and Fleet Inventory

**Purpose**: The central device enrollment registry where every endpoint that connects to the osQuery management server gets registered and tracked

```sql
CREATE TABLE "surveilr_osquery_ms_node" (
    "surveilr_osquery_ms_node_id" ULID PRIMARY KEY NOT NULL,
    "node_key" TEXT /* UNIQUE COLUMN */ NOT NULL,
    "host_identifier" TEXT NOT NULL,
    "os_version" TEXT,
    "platform" TEXT,
    "device_id" VARCHAR,
    "behavior_id" VARCHAR,
    "osquery_version" TEXT,
    "osquery_build_platform" TEXT,
    "osquery_build_distro" TEXT,
    "last_seen" TIMESTAMPTZ,
    "accelerate" INTEGER DEFAULT 0,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    FOREIGN KEY("behavior_id") REFERENCES "behavior"("behavior_id"),
    UNIQUE("node_key"),
    UNIQUE("host_identifier", "os_version")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `node_key` | TEXT | Unique cryptographic identifier for secure communication | Primary identity for all osQuery operations |
| `host_identifier` | TEXT | System-derived unique device identifier | Platform-specific device fingerprint |
| `os_version` | TEXT | Operating system version information | Platform intelligence for targeted operations |
| `platform` | TEXT | Operating system platform (windows, darwin, linux) | Cross-platform fleet management |
| `device_id` | VARCHAR | Links to broader Surveilr device infrastructure | Integration with device management |
| `behavior_id` | VARCHAR | Links to monitoring policies and configuration | Behavioral configuration management |
| `osquery_version` | TEXT | Version of osQuery agent installed | Version management and compatibility |
| `last_seen` | TIMESTAMPTZ | Last successful communication timestamp | Health monitoring and connectivity status |
| `accelerate` | INTEGER | Performance optimization flag | Agent performance tuning |

## Device Status Classification

### Connection Health Status
```sql
-- Device health status calculation
CASE 
    WHEN last_seen > datetime('now', '-1 hour') THEN 'ONLINE'
    WHEN last_seen > datetime('now', '-24 hours') THEN 'STALE'
    WHEN last_seen > datetime('now', '-7 days') THEN 'OFFLINE'
    ELSE 'LOST'
END as device_status
```

### Platform Distribution Analysis
```sql
-- Fleet platform composition
SELECT 
    platform,
    COUNT(*) as device_count,
    ROUND(COUNT(*) * 100.0 / (SELECT COUNT(*) FROM surveilr_osquery_ms_node WHERE deleted_at IS NULL), 2) as percentage,
    COUNT(CASE WHEN last_seen > datetime('now', '-1 hour') THEN 1 END) as online_count,
    AVG(accelerate) as avg_acceleration_setting
FROM surveilr_osquery_ms_node 
WHERE deleted_at IS NULL
GROUP BY platform
ORDER BY device_count DESC;
```

## Common Query Patterns

### Fleet Health Dashboard
```sql
-- Comprehensive fleet health monitoring
SELECT 
    n.host_identifier,
    n.platform,
    n.os_version,
    n.osquery_version,
    n.last_seen,
    CASE 
        WHEN n.last_seen > datetime('now', '-1 hour') THEN 'ONLINE'
        WHEN n.last_seen > datetime('now', '-24 hours') THEN 'STALE'
        WHEN n.last_seen > datetime('now', '-7 days') THEN 'OFFLINE'
        ELSE 'LOST'
    END as status,
    ROUND((julianday('now') - julianday(n.last_seen)) * 24, 2) as hours_since_last_seen,
    n.accelerate,
    b.name as behavior_configuration,
    d.name as device_name
FROM surveilr_osquery_ms_node n
LEFT JOIN behavior b ON n.behavior_id = b.behavior_id
LEFT JOIN device d ON n.device_id = d.device_id
WHERE n.deleted_at IS NULL
ORDER BY n.last_seen DESC;
```

### Fleet Version Management
```sql
-- OSQuery version distribution and upgrade tracking
SELECT 
    n.osquery_version,
    n.platform,
    COUNT(*) as device_count,
    COUNT(CASE WHEN n.last_seen > datetime('now', '-24 hours') THEN 1 END) as active_devices,
    MIN(n.created_at) as first_enrollment,
    MAX(n.last_seen) as latest_activity,
    GROUP_CONCAT(DISTINCT n.osquery_build_distro) as distributions
FROM surveilr_osquery_ms_node n
WHERE n.deleted_at IS NULL
GROUP BY n.osquery_version, n.platform
ORDER BY n.osquery_version DESC, device_count DESC;
```

### Device Enrollment Analysis
```sql
-- Track device enrollment patterns and trends
SELECT 
    DATE(n.created_at) as enrollment_date,
    n.platform,
    COUNT(*) as enrollments_per_day,
    COUNT(CASE WHEN n.last_seen > datetime('now', '-24 hours') THEN 1 END) as currently_active,
    ROUND(
        COUNT(CASE WHEN n.last_seen > datetime('now', '-24 hours') THEN 1 END) * 100.0 / COUNT(*), 
        2
    ) as retention_rate
FROM surveilr_osquery_ms_node n
WHERE n.created_at >= datetime('now', '-30 days')
    AND n.deleted_at IS NULL
GROUP BY DATE(n.created_at), n.platform
ORDER BY enrollment_date DESC, enrollments_per_day DESC;
```

### Device Configuration Compliance
```sql
-- Analyze device configuration compliance across the fleet
SELECT 
    b.name as behavior_configuration,
    n.platform,
    COUNT(*) as device_count,
    COUNT(CASE WHEN n.last_seen > datetime('now', '-1 hour') THEN 1 END) as online_devices,
    AVG(n.accelerate) as avg_acceleration,
    json_extract(n.elaboration, '$.fleet_configuration.configuration_refresh') as config_refresh_interval,
    json_extract(n.elaboration, '$.security_posture.security_clearance') as security_clearance_level
FROM surveilr_osquery_ms_node n
LEFT JOIN behavior b ON n.behavior_id = b.behavior_id
WHERE n.deleted_at IS NULL
GROUP BY b.behavior_id, n.platform
ORDER BY device_count DESC;
```

## Device Elaboration Examples

### Basic Device Configuration
```json
{
  "fleet_configuration": {
    "node_invalid": false,
    "enrolled": true,
    "configuration_refresh": "3600",
    "distributed_interval": "60",
    "logger_snapshot_event_type": true,
    "schedule_splay_percent": 10
  },
  "hardware_specifications": {
    "cpu_cores": 8,
    "memory_gb": 16,
    "storage_type": "SSD",
    "network_interface_count": 2,
    "virtualization": "vmware"
  },
  "security_configuration": {
    "disk_encryption": true,
    "secure_boot": true,
    "antivirus_enabled": true,
    "firewall_enabled": true,
    "automatic_updates": true
  },
  "monitoring_scope": {
    "file_integrity_monitoring": true,
    "network_monitoring": true,
    "process_monitoring": true,
    "user_activity_monitoring": true,
    "registry_monitoring": true
  }
}
```

### Enterprise Device Profile
```json
{
  "organizational_context": {
    "business_unit": "IT Operations",
    "cost_center": "CC-IT-001",
    "location": "Boston HQ - Floor 3",
    "responsible_admin": "PERSON-ADMIN-001",
    "security_clearance": "SECRET"
  },
  "compliance_requirements": {
    "frameworks": ["SOC2", "HIPAA", "PCI-DSS"],
    "audit_frequency": "quarterly",
    "data_retention_policy": "7_years",
    "encryption_requirements": "AES-256",
    "access_logging": "mandatory"
  },
  "operational_parameters": {
    "maintenance_window": "Saturday 02:00-06:00 EST",
    "performance_profile": "high_security",
    "network_restrictions": ["no_internet_access"],
    "software_restrictions": ["approved_applications_only"]
  },
  "escalation_procedures": {
    "security_incidents": ["security-team@company.com"],
    "technical_issues": ["it-support@company.com"],
    "compliance_violations": ["compliance@company.com"],
    "after_hours_contact": "+1-555-SECURITY"
  }
}
```

### Mobile/Remote Device Configuration
```json
{
  "deployment_context": {
    "device_type": "laptop",
    "deployment_location": "remote_worker",
    "vpn_required": true,
    "mobile_device_management": true,
    "certificate_based_auth": true
  },
  "connectivity_management": {
    "primary_connection": "cellular",
    "backup_connection": "wifi",
    "bandwidth_limitations": true,
    "connection_quality_monitoring": true,
    "offline_capabilities": true
  },
  "security_adaptations": {
    "enhanced_encryption": true,
    "biometric_authentication": true,
    "remote_wipe_capability": true,
    "geolocation_tracking": true,
    "suspicious_activity_detection": "enhanced"
  },
  "power_management": {
    "battery_optimization": true,
    "low_power_mode_support": true,
    "scheduled_wake_times": ["09:00", "13:00", "17:00"],
    "suspend_during_travel": true
  }
}
```

## Fleet Management Operations

### Device Enrollment
```sql
-- Register new device enrollment
INSERT INTO surveilr_osquery_ms_node (
    surveilr_osquery_ms_node_id,
    node_key,
    host_identifier,
    os_version,
    platform,
    osquery_version,
    osquery_build_platform,
    osquery_build_distro,
    elaboration,
    created_by
) VALUES (
    'NODE-ENROLLMENT-001',
    'unique-secure-node-key-12345',
    'hostname-boston-laptop-001',
    'macOS 14.1.1',
    'darwin',
    '5.10.2',
    'darwin',
    'homebrew',
    '{
        "fleet_configuration": {
            "enrolled": true,
            "configuration_refresh": "3600",
            "distributed_interval": "60"
        },
        "hardware_specifications": {
            "cpu_cores": 8,
            "memory_gb": 16
        },
        "security_configuration": {
            "disk_encryption": true,
            "secure_boot": true
        }
    }',
    'osquery-management-system'
);
```

### Device Health Update
```sql
-- Update device last-seen timestamp and health status
UPDATE surveilr_osquery_ms_node 
SET last_seen = CURRENT_TIMESTAMP,
    elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.health_status.cpu_usage_percent', 45,
        '$.health_status.memory_usage_percent', 68,
        '$.health_status.disk_usage_percent', 72,
        '$.health_status.network_connectivity', 'excellent',
        '$.health_status.osquery_performance', 'normal'
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'osquery-agent-heartbeat'
WHERE node_key = 'unique-secure-node-key-12345'
    AND deleted_at IS NULL;
```

### Fleet Configuration Management
```sql
-- Update device behavior configuration
UPDATE surveilr_osquery_ms_node 
SET behavior_id = 'BEHAVIOR-HIGH-SECURITY-001',
    elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.configuration_change.timestamp', datetime('now'),
        '$.configuration_change.reason', 'security_policy_update',
        '$.configuration_change.approved_by', 'PERSON-SECURITY-ADMIN-001',
        '$.fleet_configuration.configuration_refresh', '1800'
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'fleet-configuration-manager'
WHERE host_identifier = 'hostname-boston-laptop-001'
    AND deleted_at IS NULL;
```

## Fleet Analytics and Reporting

### Fleet Health Summary
```sql
-- Generate comprehensive fleet health summary
SELECT 
    'TOTAL_DEVICES' as metric,
    COUNT(*) as value,
    'devices' as unit
FROM surveilr_osquery_ms_node 
WHERE deleted_at IS NULL

UNION ALL

SELECT 
    'ONLINE_DEVICES' as metric,
    COUNT(*) as value,
    'devices' as unit
FROM surveilr_osquery_ms_node 
WHERE last_seen > datetime('now', '-1 hour')
    AND deleted_at IS NULL

UNION ALL

SELECT 
    'STALE_DEVICES' as metric,
    COUNT(*) as value,
    'devices' as unit
FROM surveilr_osquery_ms_node 
WHERE last_seen BETWEEN datetime('now', '-24 hours') AND datetime('now', '-1 hour')
    AND deleted_at IS NULL

UNION ALL

SELECT 
    'OFFLINE_DEVICES' as metric,
    COUNT(*) as value,
    'devices' as unit
FROM surveilr_osquery_ms_node 
WHERE last_seen < datetime('now', '-24 hours')
    AND deleted_at IS NULL;
```

### Platform Distribution Analysis
```sql
-- Analyze fleet composition across platforms
SELECT 
    platform,
    osquery_version,
    COUNT(*) as device_count,
    COUNT(CASE WHEN last_seen > datetime('now', '-1 hour') THEN 1 END) as online_count,
    ROUND(
        COUNT(CASE WHEN last_seen > datetime('now', '-1 hour') THEN 1 END) * 100.0 / COUNT(*), 
        2
    ) as online_percentage,
    MIN(created_at) as first_enrollment,
    MAX(last_seen) as latest_activity
FROM surveilr_osquery_ms_node 
WHERE deleted_at IS NULL
GROUP BY platform, osquery_version
ORDER BY platform, device_count DESC;
```

### Device Performance Monitoring
```sql
-- Monitor device performance and acceleration settings
SELECT 
    n.host_identifier,
    n.platform,
    n.accelerate,
    json_extract(n.elaboration, '$.health_status.cpu_usage_percent') as cpu_usage,
    json_extract(n.elaboration, '$.health_status.memory_usage_percent') as memory_usage,
    json_extract(n.elaboration, '$.health_status.osquery_performance') as osquery_performance,
    ROUND((julianday('now') - julianday(n.last_seen)) * 24 * 60, 2) as minutes_since_last_seen
FROM surveilr_osquery_ms_node n
WHERE n.deleted_at IS NULL
    AND n.last_seen > datetime('now', '-24 hours')
ORDER BY CAST(json_extract(n.elaboration, '$.health_status.cpu_usage_percent') AS REAL) DESC;
```

## Performance Optimization

### Recommended Indexes
```sql
-- OSQuery device management performance indexes
CREATE INDEX IF NOT EXISTS idx_osquery_node_key ON surveilr_osquery_ms_node(node_key);
CREATE INDEX IF NOT EXISTS idx_osquery_host_identifier ON surveilr_osquery_ms_node(host_identifier);
CREATE INDEX IF NOT EXISTS idx_osquery_platform ON surveilr_osquery_ms_node(platform);
CREATE INDEX IF NOT EXISTS idx_osquery_last_seen ON surveilr_osquery_ms_node(last_seen);
CREATE INDEX IF NOT EXISTS idx_osquery_device_id ON surveilr_osquery_ms_node(device_id);
CREATE INDEX IF NOT EXISTS idx_osquery_behavior_id ON surveilr_osquery_ms_node(behavior_id);
```

### Query Optimization Tips
- Use `node_key` for unique device lookups
- Filter by `platform` for cross-platform fleet analysis
- Use `last_seen` with appropriate time ranges for health monitoring
- Combine `device_id` joins for integration with broader Surveilr systems

## AI Questions This Document Should Answer

### Device Management Basics
- How do osQuery agents register and enroll with the management server?
- What information is tracked for each device in the fleet?
- How do I check the health status of osQuery agents across my fleet?
- What happens when a device goes offline or becomes unresponsive?

### Fleet Monitoring and Analytics
- How do I monitor the overall health of my osQuery deployment?
- What metrics are available for fleet performance analysis?
- How do I identify devices that need attention or updates?
- What reporting capabilities exist for fleet management?

### Configuration Management
- How are device configurations and behaviors managed centrally?
- What happens when I update a device's monitoring configuration?
- How do I deploy configuration changes across multiple devices?
- What acceleration and performance tuning options are available?

### Security and Compliance
- How are devices securely authenticated and identified?
- What security measures protect the communication between agents and server?
- How do I ensure compliance across my device fleet?
- What audit capabilities exist for device management operations?

### Integration and Scaling
- How does osQuery device management integrate with other Surveilr systems?
- What considerations exist for scaling to large device fleets?
- How do I manage devices across different platforms and environments?
- What automation capabilities exist for device lifecycle management?

*(AI note: When answering questions about osQuery device management, emphasize the central registry concept and how all other osQuery operations (queries, carving) depend on proper device enrollment and health monitoring. Always connect device status back to operational capabilities.)*