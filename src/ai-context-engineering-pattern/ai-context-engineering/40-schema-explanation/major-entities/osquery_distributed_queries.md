---
title: "OSQuery Distributed Queries - Ad-Hoc Investigation and Threat Hunting"
audience: ["Security Analyst", "Incident Response Specialist", "Threat Hunter", "AI Assistant"]
domain: ["Security Investigation", "Threat Hunting", "Incident Response", "Real-Time Queries"]
expertise_level: "Technical"
document_type: "process_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW security teams run ad-hoc queries across osQuery endpoints for investigations.
  When users ask about "distributed queries", "threat hunting", "investigation queries", 
  or "real-time endpoint queries", they're asking about the distributed query system.
ai_scope: |
  Covers real-time query distribution, investigation results, and threat hunting workflows.
  Does NOT cover device enrollment or file carving - see related documents.
related_docs: ["osquery_device_management.md", "osquery_file_carving.md"]
---

## Purpose

The OSQuery distributed query system enables real-time security investigations and threat hunting by allowing security teams to deploy SQL queries across endpoint fleets for immediate intelligence gathering. This system supports incident response, proactive threat hunting, and forensic analysis through on-demand query distribution and result collection.

*(AI note: When users ask "how do I search for threats across my endpoints?" or "can I run a query on all devices?", they're asking about the distributed query system that enables real-time fleet-wide investigations.)*

The system provides immediate threat detection, flexible query targeting, comprehensive result collection, and audit trails for investigation activities, ensuring that security teams can rapidly respond to incidents and proactively hunt for threats.

*(AI note: This is about RUNNING QUERIES across the fleet, not about managing devices or extracting files. It's the investigation and threat hunting capability.)*

## Core Distributed Query Concepts

### Query Lifecycle Management
**Distributed queries follow a structured execution flow**:
- **Query Creation** → Security analyst defines investigation query and target criteria
- **Distribution** → Query deployed to targeted endpoints based on selection criteria
- **Execution** → Endpoints execute query and capture results locally
- **Collection** → Results transmitted back to management server for analysis
- **Analysis** → Security team analyzes aggregated results for threats and insights

### Query Targeting Strategies
**Flexible endpoint targeting for investigations**:
- **Fleet-Wide** - Deploy query to all active endpoints
- **Platform-Specific** - Target specific operating systems (Windows, macOS, Linux)
- **Device-Specific** - Target individual devices for focused investigation
- **Conditional** - Use discovery queries to target based on system state
- **Risk-Based** - Target high-risk or high-value endpoints first

*(AI note: When users ask about "targeting queries", explain these strategies and how they enable efficient use of system resources while maximizing investigation effectiveness.)*

## Schema Tables

### surveilr_osquery_ms_distributed_query - Investigation Command Center

**Purpose**: Ad-hoc security investigations and incident response queries sent to specific devices for immediate intelligence gathering

```sql
CREATE TABLE "surveilr_osquery_ms_distributed_query" (
    "query_id" VARCHAR PRIMARY KEY NOT NULL,
    "node_key" TEXT NOT NULL,
    "query_name" TEXT,
    "query_sql" TEXT NOT NULL,
    "discovery_query" TEXT,
    "status" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("node_key") REFERENCES "surveilr_osquery_ms_node"("node_key"),
    UNIQUE("query_id")
);
```

### surveilr_osquery_ms_distributed_result - Investigation Evidence Collection

**Purpose**: Storage for results from distributed security investigations, serving as the digital evidence repository for incident response

```sql
CREATE TABLE "surveilr_osquery_ms_distributed_result" (
    "surveilr_osquery_ms_distributed_result_id" VARCHAR PRIMARY KEY NOT NULL,
    "query_id" VARCHAR NOT NULL,
    "node_key" TEXT NOT NULL,
    "results" TEXT CHECK(json_valid(results)),
    "status_code" INTEGER,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("query_id") REFERENCES "surveilr_osquery_ms_distributed_query"("query_id"),
    FOREIGN KEY("node_key") REFERENCES "surveilr_osquery_ms_node"("node_key"),
    UNIQUE("query_id", "node_key")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `query_id` | VARCHAR | Unique identifier for investigation query | Links queries to their results across devices |
| `node_key` | TEXT | Target device for query execution | Determines which endpoint executes the query |
| `query_name` | TEXT | Human-readable investigation identifier | Descriptive name for tracking purposes |
| `query_sql` | TEXT | The actual osQuery SQL to execute | Investigation logic and data collection criteria |
| `discovery_query` | TEXT | Conditional execution logic | Pre-flight check to determine if query should run |
| `status` | TEXT | Query execution status | PENDING → SENT → COMPLETE → FAILED |
| `results` | TEXT | JSON array of query results | Investigation findings and evidence data |
| `status_code` | INTEGER | Execution success/failure indicator | 0 = success, non-zero = error |

## Query Status Progression

### Normal Execution Flow
**Successful distributed query progression**:
1. **PENDING** → Query created and waiting for distribution
2. **SENT** → Query distributed to target endpoint(s)
3. **EXECUTING** → Endpoint actively running the query
4. **COMPLETE** → Query executed successfully with results available
5. **COLLECTED** → Results transmitted back to management server

### Error Conditions
**Query execution failure scenarios**:
- **TIMEOUT** → Query execution exceeded time limits
- **ERROR** → SQL execution error or system failure
- **REJECTED** → Endpoint rejected query due to policy or resource constraints
- **UNREACHABLE** → Target endpoint not available for query distribution

*(AI note: When users ask about "query status", use these progression stages to explain where their investigation stands and what to expect next.)*

## Common Investigation Query Patterns

### Process and Malware Detection
```sql
-- Search for suspicious processes across endpoints
SELECT 
    dq.query_name,
    n.host_identifier,
    n.platform,
    dr.results,
    dr.created_at as detection_time,
    json_extract(dr.results, '$[0].name') as process_name,
    json_extract(dr.results, '$[0].path') as process_path,
    json_extract(dr.results, '$[0].pid') as process_id
FROM surveilr_osquery_ms_distributed_result dr
JOIN surveilr_osquery_ms_distributed_query dq ON dr.query_id = dq.query_id
JOIN surveilr_osquery_ms_node n ON dr.node_key = n.node_key
WHERE dq.query_name = 'Suspicious Process Detection'
    AND json_array_length(json_extract(dr.results, '$')) > 0
    AND dr.status_code = 0
    AND dr.created_at >= datetime('now', '-24 hours')
ORDER BY dr.created_at DESC;
```

### Network Connection Analysis
```sql
-- Investigate unusual network connections
SELECT 
    n.host_identifier,
    json_extract(dr.results, '$[0].remote_address') as remote_ip,
    json_extract(dr.results, '$[0].remote_port') as remote_port,
    json_extract(dr.results, '$[0].protocol') as protocol,
    json_extract(dr.results, '$[0].state') as connection_state,
    COUNT(*) as connection_count,
    dr.created_at as first_seen
FROM surveilr_osquery_ms_distributed_result dr
JOIN surveilr_osquery_ms_distributed_query dq ON dr.query_id = dq.query_id
JOIN surveilr_osquery_ms_node n ON dr.node_key = n.node_key
WHERE dq.query_name LIKE '%Network%Connection%'
    AND json_array_length(json_extract(dr.results, '$')) > 0
    AND dr.status_code = 0
GROUP BY n.host_identifier, remote_ip, remote_port
HAVING connection_count > 1
ORDER BY connection_count DESC, first_seen DESC;
```

### File System Investigation
```sql
-- Search for specific files or file modifications
SELECT 
    n.host_identifier,
    n.platform,
    json_extract(dr.results, '$[0].path') as file_path,
    json_extract(dr.results, '$[0].size') as file_size,
    json_extract(dr.results, '$[0].mtime') as modification_time,
    json_extract(dr.results, '$[0].sha256') as file_hash,
    dq.query_name as investigation_type,
    dr.created_at as discovered_at
FROM surveilr_osquery_ms_distributed_result dr
JOIN surveilr_osquery_ms_distributed_query dq ON dr.query_id = dq.query_id
JOIN surveilr_osquery_ms_node n ON dr.node_key = n.node_key
WHERE dq.query_name LIKE '%File%Search%'
    AND json_array_length(json_extract(dr.results, '$')) > 0
    AND dr.status_code = 0
    AND dr.created_at >= datetime('now', '-7 days')
ORDER BY dr.created_at DESC;
```

### Multi-Device Threat Correlation
```sql
-- Correlate threats across multiple endpoints
WITH threat_indicators AS (
    SELECT 
        json_extract(dr.results, '$[0].indicator_value') as indicator,
        json_extract(dr.results, '$[0].indicator_type') as indicator_type,
        COUNT(DISTINCT n.host_identifier) as affected_hosts,
        MIN(dr.created_at) as first_detection,
        MAX(dr.created_at) as latest_detection,
        GROUP_CONCAT(DISTINCT n.host_identifier) as host_list
    FROM surveilr_osquery_ms_distributed_result dr
    JOIN surveilr_osquery_ms_distributed_query dq ON dr.query_id = dq.query_id
    JOIN surveilr_osquery_ms_node n ON dr.node_key = n.node_key
    WHERE dq.query_name = 'Threat Indicator Hunt'
        AND json_array_length(json_extract(dr.results, '$')) > 0
        AND dr.status_code = 0
        AND dr.created_at >= datetime('now', '-24 hours')
    GROUP BY indicator, indicator_type
)
SELECT 
    indicator,
    indicator_type,
    affected_hosts,
    first_detection,
    latest_detection,
    ROUND((julianday(latest_detection) - julianday(first_detection)) * 24, 2) as spread_duration_hours,
    host_list,
    CASE 
        WHEN affected_hosts >= 10 THEN 'WIDESPREAD'
        WHEN affected_hosts >= 5 THEN 'MODERATE'
        WHEN affected_hosts >= 2 THEN 'LIMITED'
        ELSE 'ISOLATED'
    END as threat_scope
FROM threat_indicators
ORDER BY affected_hosts DESC, first_detection;
```

## Investigation Query Examples

### Malware Process Hunt
```sql
-- Query SQL for deployment to endpoints
SELECT 
    p.name,
    p.path,
    p.pid,
    p.parent,
    p.cmdline,
    p.on_disk,
    p.start_time,
    u.username,
    h.sha256
FROM processes p
JOIN users u ON p.uid = u.uid
LEFT JOIN hash h ON h.path = p.path
WHERE (
    p.name LIKE '%malware%' OR
    p.path LIKE '%tmp%' OR
    p.on_disk = 0 OR
    h.sha256 IN ('known_bad_hash_1', 'known_bad_hash_2')
)
AND p.start_time > (strftime('%s', 'now') - 86400);
```

### Network Reconnaissance Detection
```sql
-- Query SQL for unusual network activity
SELECT 
    ps.remote_address,
    ps.remote_port,
    ps.protocol,
    ps.state,
    p.name as process_name,
    p.path as process_path,
    p.cmdline
FROM process_open_sockets ps
JOIN processes p ON ps.pid = p.pid
WHERE ps.remote_address NOT LIKE '192.168.%'
    AND ps.remote_address NOT LIKE '10.%'
    AND ps.remote_address NOT LIKE '172.16.%'
    AND ps.remote_address != '127.0.0.1'
    AND ps.state = 'ESTABLISHED'
ORDER BY ps.remote_address;
```

### Persistence Mechanism Search
```sql
-- Query SQL for persistence indicators
SELECT 
    'registry' as source,
    r.key as location,
    r.name as entry_name,
    r.data as entry_value,
    r.mtime as last_modified
FROM registry r
WHERE r.key LIKE '%Run%' OR r.key LIKE '%Services%'

UNION ALL

SELECT 
    'startup_items' as source,
    s.path as location,
    s.name as entry_name,
    s.args as entry_value,
    NULL as last_modified
FROM startup_items s

UNION ALL

SELECT 
    'scheduled_tasks' as source,
    st.path as location,
    st.name as entry_name,
    st.action as entry_value,
    st.last_run_time as last_modified
FROM scheduled_tasks st
WHERE st.enabled = 1;
```

## Query Elaboration Examples

### Basic Investigation Query
```json
{
  "investigation_context": {
    "incident_id": "INC-2024-001",
    "incident_type": "malware_detection",
    "severity": "HIGH",
    "analyst": "security-analyst-001",
    "investigation_phase": "initial_triage"
  },
  "query_parameters": {
    "execution_timeout": 300,
    "result_limit": 1000,
    "priority": "urgent",
    "retry_on_failure": true,
    "max_retries": 3
  },
  "targeting_criteria": {
    "platforms": ["windows", "darwin"],
    "high_risk_hosts_only": true,
    "exclude_development_environments": true,
    "minimum_osquery_version": "5.0.0"
  },
  "result_processing": {
    "auto_alert_on_findings": true,
    "carve_suspicious_files": true,
    "correlation_rules": ["process_reputation", "file_hash_lookup"],
    "notification_channels": ["security-team", "incident-response"]
  }
}
```

### Advanced Threat Hunting
```json
{
  "hunting_campaign": {
    "campaign_id": "HUNT-APT-2024-001",
    "campaign_name": "Advanced Persistent Threat Detection",
    "hunting_hypothesis": "Lateral movement via WMI and PowerShell",
    "threat_actor": "APT29",
    "hunt_lead": "threat-hunter-001"
  },
  "detection_logic": {
    "indicators_of_compromise": [
      "powershell.exe with encoded commands",
      "wmic.exe with suspicious parameters",
      "unusual network connections to external IPs"
    ],
    "behavioral_patterns": [
      "process_hollowing",
      "credential_dumping",
      "lateral_movement"
    ],
    "time_correlation": "events_within_30_minutes"
  },
  "operational_parameters": {
    "stealth_mode": true,
    "resource_constraints": {
      "max_cpu_usage": 20,
      "max_memory_usage": "100MB",
      "execution_window": "business_hours_only"
    },
    "escalation_triggers": {
      "multiple_hosts_affected": 3,
      "high_confidence_indicators": true,
      "executive_systems_involved": true
    }
  }
}
```

### Incident Response Query
```json
{
  "incident_response": {
    "incident_number": "INC-2024-BREACH-001",
    "response_phase": "containment",
    "incident_commander": "ir-lead-001",
    "legal_hold": true,
    "evidence_preservation": true
  },
  "forensic_requirements": {
    "chain_of_custody": "mandatory",
    "evidence_integrity": "sha256_verification",
    "retention_period": "indefinite",
    "access_controls": ["ir-team", "legal-team"],
    "encryption_required": true
  },
  "urgency_parameters": {
    "business_impact": "critical",
    "affected_systems": ["production", "customer_data"],
    "regulatory_implications": ["gdpr", "hipaa"],
    "media_attention_risk": "high",
    "executive_awareness": true
  },
  "response_actions": {
    "isolate_affected_systems": false,
    "preserve_volatile_memory": true,
    "collect_network_logs": true,
    "notify_external_agencies": "if_required",
    "coordinate_with_legal": true
  }
}
```

## Query Management Operations

### Deploy Investigation Query
```sql
-- Deploy query to specific endpoints
INSERT INTO surveilr_osquery_ms_distributed_query (
    query_id,
    node_key,
    query_name,
    query_sql,
    discovery_query,
    status,
    elaboration,
    created_by
) VALUES (
    'QUERY-MALWARE-HUNT-001',
    'node-key-endpoint-001',
    'Malware Process Detection',
    'SELECT p.name, p.path, p.pid, p.cmdline, h.sha256 FROM processes p LEFT JOIN hash h ON h.path = p.path WHERE p.name LIKE ''%suspicious%'' OR p.on_disk = 0',
    'SELECT 1 FROM osquery_info WHERE version >= ''5.0.0''',
    'PENDING',
    '{
        "investigation_context": {
            "incident_id": "INC-2024-001",
            "severity": "HIGH",
            "analyst": "security-analyst-001"
        },
        "query_parameters": {
            "execution_timeout": 300,
            "priority": "urgent"
        }
    }',
    'incident-response-system'
);
```

### Update Query Status
```sql
-- Update query status during execution
UPDATE surveilr_osquery_ms_distributed_query 
SET status = 'EXECUTING',
    elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.execution_status.started_at', datetime('now'),
        '$.execution_status.endpoint_response', 'acknowledged',
        '$.execution_status.estimated_completion', datetime('now', '+5 minutes')
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'osquery-agent'
WHERE query_id = 'QUERY-MALWARE-HUNT-001'
    AND deleted_at IS NULL;
```

### Store Investigation Results
```sql
-- Store query results from endpoint
INSERT INTO surveilr_osquery_ms_distributed_result (
    surveilr_osquery_ms_distributed_result_id,
    query_id,
    node_key,
    results,
    status_code,
    elaboration,
    created_by
) VALUES (
    'RESULT-MALWARE-HUNT-001',
    'QUERY-MALWARE-HUNT-001',
    'node-key-endpoint-001',
    '[
        {
            "name": "suspicious_process.exe",
            "path": "/tmp/malware/process.exe",
            "pid": "12345",
            "cmdline": "suspicious_process.exe -c encrypted_payload",
            "sha256": "bad_hash_detected_12345"
        }
    ]',
    0,
    '{
        "execution_metadata": {
            "execution_time_ms": 1500,
            "rows_returned": 1,
            "memory_usage_mb": 45,
            "warnings": []
        },
        "result_analysis": {
            "threat_detected": true,
            "confidence_level": "high",
            "recommended_actions": ["isolate_endpoint", "carve_suspicious_file"]
        }
    }',
    'osquery-agent'
);
```

## Performance Optimization

### Recommended Indexes
```sql
-- Distributed query performance indexes
CREATE INDEX IF NOT EXISTS idx_dist_query_node_key ON surveilr_osquery_ms_distributed_query(node_key);
CREATE INDEX IF NOT EXISTS idx_dist_query_status ON surveilr_osquery_ms_distributed_query(status);
CREATE INDEX IF NOT EXISTS idx_dist_query_created ON surveilr_osquery_ms_distributed_query(created_at);
CREATE INDEX IF NOT EXISTS idx_dist_result_query_id ON surveilr_osquery_ms_distributed_result(query_id);
CREATE INDEX IF NOT EXISTS idx_dist_result_node_key ON surveilr_osquery_ms_distributed_result(node_key);
CREATE INDEX IF NOT EXISTS idx_dist_result_status_code ON surveilr_osquery_ms_distributed_result(status_code);
```

## AI Questions This Document Should Answer

### Investigation Capabilities
- How do I run security investigation queries across my endpoint fleet?
- What types of threat hunting queries can I deploy using distributed osQuery?
- How do I target specific endpoints or platforms for investigation?
- What happens when I deploy a query to multiple devices simultaneously?

### Query Management
- How do I track the status and progress of distributed queries?
- What happens if a query fails or times out on some endpoints?
- How do I manage query priorities and resource usage?
- What query optimization techniques exist for large-scale deployments?

### Result Analysis
- How do I analyze and correlate results from multiple endpoints?
- What capabilities exist for automated threat detection in query results?
- How do I identify patterns and indicators of compromise across the fleet?
- What export and integration options exist for investigation results?

### Incident Response
- How do distributed queries support incident response workflows?
- What real-time investigation capabilities are available during security incidents?
- How do I preserve evidence and maintain chain of custody for query results?
- What escalation and notification mechanisms exist for critical findings?

### Advanced Operations
- How do discovery queries work for conditional execution?
- What automation capabilities exist for routine threat hunting?
- How do I integrate distributed queries with other security tools?
- What compliance and audit considerations exist for investigation activities?

*(AI note: When answering questions about distributed queries, emphasize the real-time investigation capabilities and how this system enables rapid threat detection and incident response. Always consider the operational impact on endpoints when discussing query deployment strategies.)*