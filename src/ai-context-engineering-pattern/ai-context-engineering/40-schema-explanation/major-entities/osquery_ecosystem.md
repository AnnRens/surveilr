---
title: "Schema: OSQuery Ecosystem - System Monitoring and Security Intelligence"
audience: ["Security Engineer", "DevOps Engineer", "Compliance Analyst", "System Administrator", "Security Analyst"]
domain: ["Cybersecurity", "Security", "Compliance", "System Monitoring", "Endpoint Intelligence"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
---

## Purpose

The OSQuery ecosystem is Surveilr's system monitoring and security intelligence layer that transforms endpoint data into queryable compliance and security insights. It enables continuous monitoring, policy enforcement, and security analytics through SQL-based queries against system state, providing comprehensive endpoint intelligence gathering across device fleets.

This ecosystem transforms manual, error-prone security monitoring into intelligent, automated surveillance workflows that provide continuous operational intelligence, predictive issue prevention, and seamless integration with Surveilr's broader compliance and security management systems.

## Core OSQuery Intelligence Concepts

### Central Coordination Model
The osQuery system uses a **policy-centric approach** where:
- **Policies** = SQL queries that check system compliance (disk encryption, patches, configurations)
- **Orchestration** = Scheduled execution framework for running policies across endpoints
- **Results** = System state data captured as uniform resources for correlation and analysis
- **Investigations** = Ad-hoc distributed queries for incident response and threat hunting
- **Evidence** = File carving and forensic data collection for security investigations

### Key Design Principles
- **Every system query becomes intelligence data** with complete audit trails
- **Every policy check becomes compliance evidence** for regulatory requirements
- **Every endpoint becomes a continuous source of security insights** through automated monitoring
- **State management enables stateful operations** and dependency tracking
- **Comprehensive investigation capabilities** support incident response and forensic analysis

## Schema Entities

### surveilr_osquery_ms_node - Device Registry

**Purpose**: The device enrollment registry where every endpoint that connects to the osQuery management server gets registered and tracked.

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
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    FOREIGN KEY("behavior_id") REFERENCES "behavior"("behavior_id"),
    UNIQUE("node_key"),
    UNIQUE("host_identifier", "os_version")
);
```

**Key Features**:
- **Fleet Inventory**: Complete registry of all monitored endpoints
- **Device Fingerprinting**: Unique identification through host_identifier and node_key
- **Platform Intelligence**: OS version, platform, and osQuery build information
- **Health Monitoring**: Last-seen timestamps for fleet connectivity tracking
- **Behavior Configuration**: Links to behavior settings that define policy execution

### surveilr_osquery_ms_distributed_query - Investigation Command Center

**Purpose**: Ad-hoc security investigations and incident response queries sent to specific devices for immediate intelligence gathering.

```sql
CREATE TABLE "surveilr_osquery_ms_distributed_query" (
    "query_id" VARCHAR PRIMARY KEY NOT NULL,
    "node_key" TEXT NOT NULL,
    "query_name" TEXT,
    "query_sql" TEXT NOT NULL,
    "discovery_query" TEXT,
    "status" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("node_key") REFERENCES "surveilr_osquery_ms_node"("node_key"),
    UNIQUE("query_id")
);
```

**Key Features**:
- **Incident Response**: Immediate deployment of investigation queries during security events
- **Threat Hunting**: Proactive search for indicators of compromise across the fleet
- **Discovery Queries**: Conditional execution based on system state
- **Status Tracking**: Monitor query execution progress (PENDING → SENT → COMPLETE)
- **Flexible Targeting**: Specific device targeting or platform-based distribution

**Common Query Types**:
- **Suspicious Process Detection**: Identify potentially malicious processes
- **Network Activity Analysis**: Monitor unusual network connections
- **File System Forensics**: Search for specific files or file modifications
- **User Activity Monitoring**: Track user sessions and authentication events

### surveilr_osquery_ms_distributed_result - Investigation Evidence

**Purpose**: Storage for results from distributed security investigations, serving as the digital evidence locker for incident response.

```sql
CREATE TABLE "surveilr_osquery_ms_distributed_result" (
    "surveilr_osquery_ms_distributed_result_id" VARCHAR PRIMARY KEY NOT NULL,
    "query_id" VARCHAR NOT NULL,
    "node_key" TEXT NOT NULL,
    "results" TEXT CHECK(json_valid(results)),
    "status_code" INTEGER,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("query_id") REFERENCES "surveilr_osquery_ms_distributed_query"("query_id"),
    FOREIGN KEY("node_key") REFERENCES "surveilr_osquery_ms_node"("node_key"),
    UNIQUE("query_id", "node_key")
);
```

**Key Features**:
- **Evidence Preservation**: Complete forensic chain of custody for investigation results
- **JSON Results**: Structured storage of osQuery result sets
- **Execution Status**: Success/failure tracking with detailed status codes
- **Multi-Device Correlation**: Results from distributed queries across multiple endpoints
- **Temporal Analysis**: Timestamp-based correlation of security events

### surveilr_osquery_ms_carve - File Extraction Intelligence

**Purpose**: Secure file retrieval system for extracting files from remote endpoints during forensic investigations.

```sql
CREATE TABLE "surveilr_osquery_ms_carve" (
    "surveilr_osquery_ms_carve_id" VARCHAR PRIMARY KEY NOT NULL,
    "node_key" TEXT NOT NULL,
    "session_id" TEXT,
    "carve_guid" TEXT NOT NULL,
    "carve_size" INTEGER,
    "block_count" INTEGER,
    "received_blocks" INTEGER DEFAULT 0,
    "status" TEXT,
    "start_time" TIMESTAMPTZ,
    "completion_time" TIMESTAMPTZ,
    "carve_path" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("node_key") REFERENCES "surveilr_osquery_ms_node"("node_key"),
    UNIQUE("carve_guid")
);
```

**Key Features**:
- **Forensic File Collection**: Secure extraction of files from endpoints for analysis
- **Progressive Transfer**: Block-based transfer with progress tracking
- **Status Monitoring**: Real-time tracking of carving operations (STARTING → IN_PROGRESS → COMPLETED)
- **Archive Handling**: Support for compressed archives containing multiple files
- **Chain of Custody**: Complete audit trail for forensic evidence handling

**Carving Status Progression**:
- **STARTING**: Carving operation initiated
- **IN_PROGRESS**: Blocks being transferred from endpoint
- **COMPLETED**: All blocks received successfully
- **FAILED**: Carving operation failed

### surveilr_osquery_ms_carved_extracted_file - File Inventory

**Purpose**: Detailed catalog of individual files extracted from carved archives, providing comprehensive forensic evidence inventory.

```sql
CREATE TABLE "surveilr_osquery_ms_carved_extracted_file" (
    "surveilr_osquery_ms_carved_extracted_file_id" VARCHAR PRIMARY KEY NOT NULL,
    "carve_guid" TEXT NOT NULL,
    "path" TEXT NOT NULL,
    "size_bytes" INTEGER,
    "content_digest" TEXT,
    "extracted_at" TIMESTAMPTZ,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("carve_guid") REFERENCES "surveilr_osquery_ms_carve"("carve_guid"),
    UNIQUE("carve_guid", "path")
);
```

**Key Features**:
- **File Metadata**: Complete file information including path, size, and checksum
- **Integrity Verification**: Content digest for ensuring file integrity
- **Archive Organization**: Links individual files back to their source carving operation
- **Timeline Analysis**: Extraction timestamps for forensic timeline reconstruction

### ur_ingest_session_osquery_ms_log - Operational Intelligence

**Purpose**: Comprehensive logging system for osQuery operational events, status messages, and system health monitoring.

```sql
CREATE TABLE "ur_ingest_session_osquery_ms_log" (
    "ur_ingest_session_osquery_ms_log_id" VARCHAR PRIMARY KEY NOT NULL,
    "node_key" TEXT,
    "log_type" TEXT,
    "log_data" TEXT,
    "applied_jq_filters" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("node_key") REFERENCES "surveilr_osquery_ms_node"("node_key"),
    UNIQUE("node_key", "log_data", "log_type")
);
```

**Key Features**:
- **System Health Monitoring**: Track osQuery infrastructure operational status
- **Log Filtering**: Applied jq filters for log processing and analysis
- **Node-Specific Logging**: Device-specific operational logs and events
- **Troubleshooting Support**: Detailed diagnostics for deployment issue resolution

## Relationships

- **🔗 Node to Device**: `surveilr_osquery_ms_node.device_id` → `device.device_id`
- **🔗 Node to Behavior**: `surveilr_osquery_ms_node.behavior_id` → `behavior.behavior_id`
- **🔗 Query to Node**: `surveilr_osquery_ms_distributed_query.node_key` → `surveilr_osquery_ms_node.node_key`
- **🔗 Result to Query**: `surveilr_osquery_ms_distributed_result.query_id` → `surveilr_osquery_ms_distributed_query.query_id`
- **🔗 Carve to Node**: `surveilr_osquery_ms_carve.node_key` → `surveilr_osquery_ms_node.node_key`
- **🔗 File to Carve**: `surveilr_osquery_ms_carved_extracted_file.carve_guid` → `surveilr_osquery_ms_carve.carve_guid`

## Sample Queries

### Fleet Health Monitoring
```sql
-- Monitor osQuery agent health across fleet
SELECT 
    n.host_identifier,
    n.platform,
    n.osquery_version,
    n.last_seen,
    CASE 
        WHEN n.last_seen > datetime('now', '-1 hour') THEN 'ONLINE'
        WHEN n.last_seen > datetime('now', '-24 hours') THEN 'STALE'
        ELSE 'OFFLINE'
    END as status,
    n.accelerate
FROM surveilr_osquery_ms_node n
WHERE n.deleted_at IS NULL
ORDER BY n.last_seen DESC;
```

### Security Investigation Analysis
```sql
-- Analyze distributed query results for security incidents
SELECT 
    dq.query_name,
    dq.query_sql,
    n.host_identifier,
    json_extract(dr.results, '$[0]') as findings,
    dr.status_code,
    dr.created_at as detection_time
FROM surveilr_osquery_ms_distributed_result dr
JOIN surveilr_osquery_ms_distributed_query dq ON dr.query_id = dq.query_id
JOIN surveilr_osquery_ms_node n ON dr.node_key = n.node_key
WHERE json_array_length(json_extract(dr.results, '$')) > 0
    AND dr.status_code = 0
    AND dr.created_at >= datetime('now', '-24 hours')
ORDER BY dr.created_at DESC;
```

### File Carving Operations
```sql
-- Monitor file carving operations and progress
SELECT 
    c.carve_guid,
    n.host_identifier,
    c.carve_size,
    c.received_blocks,
    c.block_count,
    ROUND((c.received_blocks * 100.0 / c.block_count), 2) as progress_percent,
    c.status,
    c.start_time,
    c.carve_path,
    COUNT(ef.surveilr_osquery_ms_carved_extracted_file_id) as extracted_files
FROM surveilr_osquery_ms_carve c
JOIN surveilr_osquery_ms_node n ON c.node_key = n.node_key
LEFT JOIN surveilr_osquery_ms_carved_extracted_file ef ON c.carve_guid = ef.carve_guid
WHERE c.deleted_at IS NULL
GROUP BY c.carve_guid
ORDER BY c.start_time DESC;
```

### Compliance Policy Execution
```sql
-- Track policy execution across endpoints using orchestration integration
SELECT 
    n.host_identifier,
    n.platform,
    cnc.cell_name as policy_name,
    json_extract(cnc.cell_governance, '$.policy.critical') as is_critical,
    os.orch_started_at as last_execution,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL THEN 'COMPLETED'
        WHEN os.orch_started_at IS NOT NULL THEN 'RUNNING'
        ELSE 'PENDING'
    END as execution_status
FROM surveilr_osquery_ms_node n
JOIN device d ON n.device_id = d.device_id
LEFT JOIN orchestration_session os ON d.device_id = os.device_id
    AND os.orchestration_nature_id = 'osquery-ms'
LEFT JOIN code_notebook_cell cnc ON cnc.notebook_name = 'osQuery Management Server (Policy)'
WHERE n.deleted_at IS NULL
    AND os.orch_started_at >= datetime('now', '-24 hours')
ORDER BY n.host_identifier, os.orch_started_at DESC;
```

## Integration Patterns

### OSQuery + Orchestration Integration
```sql
-- Comprehensive policy execution tracking
SELECT 
    os.orchestration_session_id,
    n.host_identifier,
    on.nature as orchestration_type,
    COUNT(ose.orchestration_session_entry_id) as policies_executed,
    os.orch_started_at,
    os.orch_finished_at,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL THEN 'COMPLETED'
        ELSE 'IN_PROGRESS'
    END as status
FROM orchestration_session os
JOIN device d ON os.device_id = d.device_id
JOIN surveilr_osquery_ms_node n ON d.device_id = n.device_id
JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
LEFT JOIN orchestration_session_entry ose ON os.orchestration_session_id = ose.session_id
WHERE on.nature = 'osquery-ms'
    AND os.orch_started_at >= datetime('now', '-7 days')
    AND os.deleted_at IS NULL
GROUP BY os.orchestration_session_id
ORDER BY os.orch_started_at DESC;
```

### OSQuery + Uniform Resource Intelligence
```sql
-- Link osQuery results to uniform resource evidence
SELECT 
    dr.query_id,
    dq.query_name,
    n.host_identifier,
    ur.uri as evidence_location,
    ur.nature as evidence_type,
    ur.size_bytes,
    ur.created_at as evidence_timestamp
FROM surveilr_osquery_ms_distributed_result dr
JOIN surveilr_osquery_ms_distributed_query dq ON dr.query_id = dq.query_id
JOIN surveilr_osquery_ms_node n ON dr.node_key = n.node_key
JOIN uniform_resource ur ON ur.uri LIKE '%osquery%' || dr.query_id || '%'
WHERE dr.status_code = 0
    AND json_array_length(json_extract(dr.results, '$')) > 0
    AND dr.created_at >= datetime('now', '-24 hours')
ORDER BY dr.created_at DESC;
```

## Elaboration Examples

### Node Elaboration (Device Configuration)
```json
{
  "fleet_configuration": {
    "node_invalid": false,
    "enrolled": true,
    "configuration_refresh": "3600",
    "distributed_interval": "60",
    "logger_snapshot_event_type": true
  },
  "hardware_info": {
    "cpu_cores": 8,
    "memory_gb": 16,
    "disk_encryption": true,
    "secure_boot": true
  },
  "security_posture": {
    "antivirus_enabled": true,
    "firewall_enabled": true,
    "automatic_updates": true,
    "security_clearance": "SECRET"
  },
  "compliance_frameworks": ["SOC2", "HIPAA", "PCI-DSS"],
  "monitoring_scope": {
    "file_integrity": true,
    "network_monitoring": true,
    "process_monitoring": true,
    "user_activity": true
  }
}
```

### Distributed Query Elaboration (Investigation Context)
```json
{
  "investigation_context": {
    "incident_id": "INC-2024-001",
    "severity": "HIGH",
    "incident_type": "malware_detection",
    "analyst": "security-team@company.com"
  },
  "query_parameters": {
    "search_timeframe": "24_hours",
    "target_platforms": ["windows", "darwin"],
    "priority": "urgent",
    "auto_carve": true
  },
  "response_actions": {
    "isolate_on_match": false,
    "alert_security_team": true,
    "carve_suspicious_files": true,
    "collect_memory_dump": false
  },
  "compliance_requirements": {
    "data_retention": "7_years",
    "encryption_required": true,
    "audit_trail": true
  }
}
```

### Carving Operation Elaboration (Forensic Details)
```json
{
  "forensic_context": {
    "case_number": "CASE-2024-001",
    "evidence_tag": "EVD-001",
    "chain_of_custody": "security-analyst-001",
    "legal_hold": true
  },
  "carving_parameters": {
    "max_file_size": "100MB",
    "compression": "gzip",
    "encryption": "AES-256",
    "checksum_algorithm": "SHA-256"
  },
  "target_files": {
    "file_patterns": [
      "/tmp/suspicious*",
      "/var/log/security*",
      "/home/*/Downloads/*.exe"
    ],
    "exclude_patterns": [
      "*.log",
      "*.tmp"
    ]
  },
  "preservation_requirements": {
    "retention_period": "indefinite",
    "backup_locations": ["evidence-server-1", "evidence-server-2"],
    "access_controls": ["security-team", "legal-team"]
  }
}
```

## AI Questions This Document Should Answer

- How does the osQuery ecosystem enable continuous endpoint monitoring and security intelligence?
- What distributed query capabilities exist for incident response and threat hunting?
- How are file carving operations managed for forensic evidence collection?
- What node management and fleet health monitoring capabilities are provided?
- How does osQuery integrate with Surveilr's orchestration and uniform resource systems?
- What compliance and audit capabilities are built into the osQuery ecosystem?
- How are investigation results stored and analyzed for security intelligence?
- What operational logging and troubleshooting capabilities exist for osQuery deployments?
- How does the osQuery ecosystem support multi-tenant security monitoring?
- What performance and scalability considerations exist for large-scale osQuery deployments?