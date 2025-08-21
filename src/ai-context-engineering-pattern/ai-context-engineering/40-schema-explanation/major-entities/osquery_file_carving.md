---
title: "OSQuery File Carving - Forensic File Extraction and Evidence Collection"
audience: ["Forensic Analyst", "Incident Response Specialist", "Security Engineer", "AI Assistant"]
domain: ["Digital Forensics", "Evidence Collection", "File Extraction", "Chain of Custody"]
expertise_level: "Technical"
document_type: "process_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW security teams extract files from remote endpoints for forensic analysis.
  When users ask about "file carving", "evidence collection", "extracting files", 
  or "forensic file retrieval", they're asking about the file carving system.
ai_scope: |
  Covers remote file extraction, forensic evidence handling, and archive management.
  Does NOT cover device management or distributed queries - see related documents.
related_docs: ["osquery_device_management.md", "osquery_distributed_queries.md"]
---

## Purpose

The OSQuery file carving system provides secure, forensically-sound file extraction capabilities that enable security teams to remotely collect files from endpoints for detailed analysis. This system supports incident response, forensic investigations, and compliance evidence collection with complete chain of custody and integrity verification.

*(AI note: When users ask "how do I get a file from a remote endpoint?" or "can I extract files for analysis?", they're asking about the file carving system that securely transfers files from endpoints to the management server.)*

The system provides progressive file transfer, integrity verification, archive handling, and comprehensive audit trails, ensuring that forensic evidence is collected and preserved according to legal and compliance requirements.

*(AI note: This is about EXTRACTING FILES from endpoints, not about querying data or managing devices. It's the forensic evidence collection capability.)*

## Core File Carving Concepts

### Forensic File Collection Workflow
**File carving follows a structured evidence collection process**:
- **Initiation** → Security analyst requests specific files from target endpoints
- **Carving** → Endpoint securely packages and compresses requested files
- **Transfer** → Files transmitted in blocks with integrity verification
- **Reconstruction** → Management server reassembles blocks into complete files
- **Extraction** → Archive contents extracted and catalogued for analysis
- **Preservation** → Files stored with forensic metadata and chain of custody

### Transfer Integrity and Security
**Robust mechanisms ensure evidence integrity**:
- **Block-Based Transfer** - Large files split into manageable blocks for reliable transmission
- **Progress Tracking** - Real-time monitoring of transfer completion status
- **Integrity Verification** - Checksums and hashes verify file integrity throughout process
- **Compression** - Automatic compression reduces bandwidth and storage requirements
- **Chain of Custody** - Complete audit trail from initiation to analysis

*(AI note: When users ask about "file integrity" in carving context, explain the block-based transfer system and how it ensures complete, unmodified evidence collection.)*

## Schema Tables

### surveilr_osquery_ms_carve - Carving Operation Management

**Purpose**: Secure file retrieval system for extracting files from remote endpoints during forensic investigations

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
    -- ... standard audit fields
    
    FOREIGN KEY("node_key") REFERENCES "surveilr_osquery_ms_node"("node_key"),
    UNIQUE("carve_guid")
);
```

### surveilr_osquery_ms_carved_extracted_file - File Evidence Inventory

**Purpose**: Detailed catalog of individual files extracted from carved archives, providing comprehensive forensic evidence inventory

```sql
CREATE TABLE "surveilr_osquery_ms_carved_extracted_file" (
    "surveilr_osquery_ms_carved_extracted_file_id" VARCHAR PRIMARY KEY NOT NULL,
    "carve_guid" TEXT NOT NULL,
    "path" TEXT NOT NULL,
    "size_bytes" INTEGER,
    "content_digest" TEXT,
    "extracted_at" TIMESTAMPTZ,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("carve_guid") REFERENCES "surveilr_osquery_ms_carve"("carve_guid"),
    UNIQUE("carve_guid", "path")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `carve_guid` | TEXT | Unique identifier for carving operation | Links carving operation to extracted files |
| `node_key` | TEXT | Source endpoint for file extraction | Identifies which device provided the files |
| `carve_size` | INTEGER | Total size of carved data in bytes | Transfer size and storage requirements |
| `block_count` | INTEGER | Total number of blocks to transfer | Progress tracking denominator |
| `received_blocks` | INTEGER | Number of blocks successfully received | Progress tracking numerator |
| `status` | TEXT | Carving operation status | STARTING → IN_PROGRESS → COMPLETED → FAILED |
| `carve_path` | TEXT | File path or pattern that was carved | What files or directories were extracted |
| `content_digest` | TEXT | File integrity verification hash | Ensures evidence integrity |

## Carving Status Progression

### Normal Carving Flow
**Successful file carving progression**:
1. **STARTING** → Carving operation initiated on endpoint
2. **COMPRESSING** → Files being packaged and compressed
3. **IN_PROGRESS** → Blocks being transmitted to management server
4. **VERIFYING** → Integrity verification of received blocks
5. **COMPLETED** → All blocks received and verified successfully
6. **EXTRACTED** → Archive contents extracted and catalogued

### Error Conditions
**Carving operation failure scenarios**:
- **TIMEOUT** → Transfer exceeded time limits or endpoint became unavailable
- **INTEGRITY_FAILURE** → Block verification failed, data corruption detected
- **PERMISSION_DENIED** → Insufficient permissions to access requested files
- **FILE_NOT_FOUND** → Requested files do not exist on target endpoint
- **DISK_FULL** → Insufficient storage space for carving operation

*(AI note: When users ask about "carving status", use these progression stages to explain the current state and expected next steps for file collection operations.)*

## Common Query Patterns

### Carving Operation Monitoring
```sql
-- Monitor active and recent file carving operations
SELECT 
    c.carve_guid,
    n.host_identifier,
    c.carve_path,
    c.carve_size,
    c.block_count,
    c.received_blocks,
    ROUND((c.received_blocks * 100.0 / NULLIF(c.block_count, 0)), 2) as progress_percent,
    c.status,
    c.start_time,
    c.completion_time,
    CASE 
        WHEN c.completion_time IS NOT NULL 
        THEN ROUND((julianday(c.completion_time) - julianday(c.start_time)) * 24 * 60, 2)
        ELSE NULL
    END as duration_minutes,
    COUNT(ef.surveilr_osquery_ms_carved_extracted_file_id) as extracted_files_count
FROM surveilr_osquery_ms_carve c
JOIN surveilr_osquery_ms_node n ON c.node_key = n.node_key
LEFT JOIN surveilr_osquery_ms_carved_extracted_file ef ON c.carve_guid = ef.carve_guid
WHERE c.deleted_at IS NULL
GROUP BY c.carve_guid
ORDER BY c.start_time DESC;
```

### Evidence File Inventory
```sql
-- Comprehensive inventory of carved evidence files
SELECT 
    c.carve_guid,
    n.host_identifier as source_endpoint,
    c.carve_path as original_location,
    ef.path as extracted_file_path,
    ef.size_bytes,
    ef.content_digest,
    ef.extracted_at,
    json_extract(ef.elaboration, '$.file_metadata.file_type') as file_type,
    json_extract(ef.elaboration, '$.file_metadata.permissions') as file_permissions,
    json_extract(c.elaboration, '$.forensic_context.case_number') as case_number,
    json_extract(c.elaboration, '$.forensic_context.evidence_tag') as evidence_tag
FROM surveilr_osquery_ms_carved_extracted_file ef
JOIN surveilr_osquery_ms_carve c ON ef.carve_guid = c.carve_guid
JOIN surveilr_osquery_ms_node n ON c.node_key = n.node_key
WHERE c.status = 'COMPLETED'
    AND ef.deleted_at IS NULL
ORDER BY ef.extracted_at DESC;
```

### Forensic Case Evidence Tracking
```sql
-- Track evidence files by forensic case
SELECT 
    json_extract(c.elaboration, '$.forensic_context.case_number') as case_number,
    json_extract(c.elaboration, '$.forensic_context.incident_id') as incident_id,
    COUNT(DISTINCT c.carve_guid) as carving_operations,
    COUNT(DISTINCT n.host_identifier) as source_endpoints,
    COUNT(ef.surveilr_osquery_ms_carved_extracted_file_id) as total_evidence_files,
    SUM(ef.size_bytes) as total_evidence_size_bytes,
    MIN(c.start_time) as evidence_collection_start,
    MAX(COALESCE(c.completion_time, c.start_time)) as evidence_collection_end,
    GROUP_CONCAT(DISTINCT n.host_identifier) as affected_endpoints
FROM surveilr_osquery_ms_carve c
JOIN surveilr_osquery_ms_node n ON c.node_key = n.node_key
LEFT JOIN surveilr_osquery_ms_carved_extracted_file ef ON c.carve_guid = ef.carve_guid
WHERE json_extract(c.elaboration, '$.forensic_context.case_number') IS NOT NULL
    AND c.deleted_at IS NULL
GROUP BY case_number, incident_id
ORDER BY evidence_collection_start DESC;
```

### Carving Performance Analysis
```sql
-- Analyze carving operation performance and success rates
SELECT 
    n.platform,
    COUNT(*) as total_operations,
    COUNT(CASE WHEN c.status = 'COMPLETED' THEN 1 END) as successful_operations,
    COUNT(CASE WHEN c.status IN ('TIMEOUT', 'INTEGRITY_FAILURE', 'FAILED') THEN 1 END) as failed_operations,
    ROUND(COUNT(CASE WHEN c.status = 'COMPLETED' THEN 1 END) * 100.0 / COUNT(*), 2) as success_rate,
    AVG(c.carve_size) as avg_carve_size_bytes,
    AVG(
        CASE WHEN c.completion_time IS NOT NULL 
        THEN (julianday(c.completion_time) - julianday(c.start_time)) * 24 * 60
        END
    ) as avg_duration_minutes,
    SUM(c.carve_size) as total_data_carved_bytes
FROM surveilr_osquery_ms_carve c
JOIN surveilr_osquery_ms_node n ON c.node_key = n.node_key
WHERE c.start_time >= datetime('now', '-30 days')
    AND c.deleted_at IS NULL
GROUP BY n.platform
ORDER BY total_operations DESC;
```

## File Carving Examples

### Log File Collection for Investigation
```sql
-- Example carving operation for security logs
INSERT INTO surveilr_osquery_ms_carve (
    surveilr_osquery_ms_carve_id,
    node_key,
    session_id,
    carve_guid,
    carve_path,
    status,
    start_time,
    elaboration,
    created_by
) VALUES (
    'CARVE-SECURITY-LOGS-001',
    'node-key-endpoint-001',
    'session-incident-response-001',
    'carve-guid-logs-20240115-001',
    '/var/log/security/*',
    'STARTING',
    CURRENT_TIMESTAMP,
    '{
        "forensic_context": {
            "case_number": "CASE-2024-001",
            "incident_id": "INC-2024-BREACH-001",
            "evidence_tag": "EVD-LOGS-001",
            "analyst": "forensic-analyst-001",
            "legal_hold": true
        },
        "carving_parameters": {
            "compression": "gzip",
            "encryption": "AES-256",
            "max_file_size": "500MB",
            "include_patterns": ["*.log", "*.audit"],
            "exclude_patterns": ["*.tmp", "*.lock"]
        },
        "preservation_requirements": {
            "retention_period": "7_years",
            "chain_of_custody": "mandatory",
            "access_controls": ["forensics-team", "legal-team"]
        }
    }',
    'incident-response-system'
);
```

### Suspicious File Extraction
```sql
-- Example carving operation for malware samples
INSERT INTO surveilr_osquery_ms_carve (
    surveilr_osquery_ms_carve_id,
    node_key,
    carve_guid,
    carve_path,
    status,
    elaboration
) VALUES (
    'CARVE-MALWARE-SAMPLE-001',
    'node-key-infected-endpoint',
    'carve-guid-malware-20240115-001',
    '/tmp/suspicious_files/*',
    'STARTING',
    '{
        "threat_context": {
            "threat_type": "malware_sample",
            "ioc_match": "suspicious_process_12345",
            "severity": "critical",
            "auto_triggered": true
        },
        "analysis_requirements": {
            "malware_analysis": true,
            "behavior_analysis": true,
            "network_analysis": true,
            "reverse_engineering": "if_required"
        },
        "safety_measures": {
            "sandbox_analysis_only": true,
            "network_isolation": true,
            "personnel_safety": "assume_hostile",
            "containment_protocols": "active"
        }
    }'
);
```

## Carving Elaboration Examples

### Standard Forensic Carving
```json
{
  "forensic_context": {
    "case_number": "CASE-2024-BREACH-001",
    "incident_id": "INC-2024-001",
    "evidence_tag": "EVD-FILES-001",
    "chain_of_custody_officer": "forensic-analyst-001",
    "legal_hold": true,
    "court_order_number": "CO-2024-001"
  },
  "carving_parameters": {
    "compression_algorithm": "gzip",
    "compression_level": 6,
    "encryption_algorithm": "AES-256-GCM",
    "block_size_bytes": 1048576,
    "max_total_size": "2GB",
    "integrity_verification": "SHA-256"
  },
  "target_specification": {
    "file_patterns": [
      "/home/*/Documents/*.pdf",
      "/home/*/Downloads/*",
      "/var/log/auth.log*",
      "/var/log/syslog*"
    ],
    "exclude_patterns": [
      "*.tmp",
      "*.cache",
      "*/.git/*"
    ],
    "date_range": {
      "start_date": "2024-01-01",
      "end_date": "2024-01-15"
    }
  },
  "preservation_requirements": {
    "retention_period": "indefinite",
    "storage_location": "evidence-vault-001",
    "backup_locations": ["evidence-vault-002", "offsite-storage"],
    "access_controls": ["forensics-team", "legal-counsel", "law-enforcement"],
    "audit_access": true
  }
}
```

### Incident Response Carving
```json
{
  "incident_response": {
    "incident_number": "INC-2024-RANSOMWARE-001",
    "response_phase": "containment",
    "incident_commander": "ir-lead-001",
    "urgency_level": "critical",
    "business_impact": "high"
  },
  "carving_scope": {
    "evidence_type": "ransomware_artifacts",
    "target_files": [
      "ransom notes",
      "encryption_keys",
      "malware_samples",
      "persistence_mechanisms"
    ],
    "system_areas": [
      "/tmp/*",
      "/var/tmp/*", 
      "/home/*/Desktop/*",
      "C:\\Users\\*\\Desktop\\*",
      "C:\\Temp\\*"
    ]
  },
  "operational_constraints": {
    "time_sensitivity": "immediate",
    "network_bandwidth_limit": "50% of available",
    "endpoint_impact_minimization": true,
    "business_hours_restriction": false,
    "coordination_required": ["it-operations", "business-continuity"]
  },
  "analysis_pipeline": {
    "immediate_analysis": ["file_signatures", "known_malware_hashes"],
    "sandbox_analysis": "automated",
    "threat_intelligence": "cross_reference",
    "attribution_analysis": "if_time_permits"
  }
}
```

### Compliance Evidence Collection
```json
{
  "compliance_context": {
    "regulation": "GDPR",
    "compliance_officer": "compliance-lead-001",
    "audit_period": "2024-Q1",
    "data_subject_request": "DSR-2024-001",
    "legal_basis": "article_6_legitimate_interest"
  },
  "data_classification": {
    "data_types": ["personal_data", "sensitive_personal_data"],
    "data_subjects": ["EU_residents"],
    "processing_purposes": ["security_monitoring", "incident_investigation"],
    "retention_justification": "legal_obligation"
  },
  "privacy_protection": {
    "data_minimization": "collect_only_necessary",
    "pseudonymization": "where_possible",
    "encryption_in_transit": "mandatory",
    "encryption_at_rest": "mandatory",
    "access_logging": "all_access_logged"
  },
  "regulatory_requirements": {
    "notification_requirements": ["data_protection_authority", "data_subjects"],
    "documentation_requirements": ["processing_record", "impact_assessment"],
    "technical_measures": ["encryption", "access_controls", "audit_logging"],
    "organizational_measures": ["staff_training", "incident_procedures"]
  }
}
```

## File Extraction Operations

### Complete Carving Operation
```sql
-- Update carving operation with completion details
UPDATE surveilr_osquery_ms_carve 
SET status = 'COMPLETED',
    completion_time = CURRENT_TIMESTAMP,
    received_blocks = block_count,
    elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.completion_status.total_files_carved', 15,
        '$.completion_status.integrity_verified', true,
        '$.completion_status.extraction_successful', true,
        '$.performance_metrics.transfer_rate_mbps', 12.5,
        '$.performance_metrics.compression_ratio', 0.68
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'osquery-carving-service'
WHERE carve_guid = 'carve-guid-logs-20240115-001'
    AND deleted_at IS NULL;
```

### Register Extracted Files
```sql
-- Register individual files extracted from carving operation
INSERT INTO surveilr_osquery_ms_carved_extracted_file (
    surveilr_osquery_ms_carved_extracted_file_id,
    carve_guid,
    path,
    size_bytes,
    content_digest,
    extracted_at,
    elaboration,
    created_by
) VALUES 
('EXTRACTED-FILE-001', 'carve-guid-logs-20240115-001', '/var/log/auth.log', 1048576, 'sha256-hash-auth-log', CURRENT_TIMESTAMP,
 '{"file_metadata": {"file_type": "system_log", "permissions": "640", "owner": "root"}, "analysis_status": "pending"}', 'carving-extraction-service'),
('EXTRACTED-FILE-002', 'carve-guid-logs-20240115-001', '/var/log/syslog', 2097152, 'sha256-hash-syslog', CURRENT_TIMESTAMP,
 '{"file_metadata": {"file_type": "system_log", "permissions": "644", "owner": "syslog"}, "analysis_status": "pending"}', 'carving-extraction-service'),
('EXTRACTED-FILE-003', 'carve-guid-logs-20240115-001', '/var/log/security.log', 524288, 'sha256-hash-security', CURRENT_TIMESTAMP,
 '{"file_metadata": {"file_type": "security_log", "permissions": "600", "owner": "root"}, "analysis_status": "pending"}', 'carving-extraction-service');
```

## Performance Optimization

### Recommended Indexes
```sql
-- File carving performance indexes
CREATE INDEX IF NOT EXISTS idx_carve_node_key ON surveilr_osquery_ms_carve(node_key);
CREATE INDEX IF NOT EXISTS idx_carve_status ON surveilr_osquery_ms_carve(status);
CREATE INDEX IF NOT EXISTS idx_carve_start_time ON surveilr_osquery_ms_carve(start_time);
CREATE INDEX IF NOT EXISTS idx_carve_guid ON surveilr_osquery_ms_carve(carve_guid);
CREATE INDEX IF NOT EXISTS idx_extracted_file_carve_guid ON surveilr_osquery_ms_carved_extracted_file(carve_guid);
CREATE INDEX IF NOT EXISTS idx_extracted_file_path ON surveilr_osquery_ms_carved_extracted_file(path);
CREATE INDEX IF NOT EXISTS idx_extracted_file_extracted_at ON surveilr_osquery_ms_carved_extracted_file(extracted_at);
```

## AI Questions This Document Should Answer

### File Carving Basics
- How do I extract files from remote endpoints for forensic analysis?
- What types of files can be carved from endpoints using osQuery?
- How does the file transfer process work and what security measures exist?
- What happens when a carving operation fails or is interrupted?

### Forensic Evidence Management
- How is chain of custody maintained during file carving operations?
- What integrity verification mechanisms ensure evidence authenticity?
- How are carved files organized and catalogued for analysis?
- What metadata is preserved with extracted files?

### Operational Management
- How do I monitor the progress of file carving operations?
- What performance considerations exist for large file extractions?
- How do I manage storage and retention for carved evidence files?
- What automation capabilities exist for routine evidence collection?

### Investigation Workflows
- How does file carving integrate with distributed query investigations?
- What triggers automatic file carving during security incidents?
- How do I prioritize and manage multiple carving operations?
- What analysis tools and workflows exist for carved files?

### Compliance and Legal
- How does file carving support legal and regulatory requirements?
- What privacy protection measures exist for sensitive data carving?
- How are access controls and permissions managed for evidence files?
- What documentation and audit capabilities exist for compliance reporting?

*(AI note: When answering questions about file carving, emphasize the forensic nature of the capability and the importance of evidence integrity. Always consider legal and compliance implications when discussing file extraction from endpoints.)*