---
title: "Schema: Surveilr Core Database Architecture - Cybersecurity and Compliance Intelligence Platform"
audience: ["Software Engineer", "Database Administrator", "Security Engineer", "Compliance Analyst", "System Architect"]
domain: ["Database", "Architecture", "Cybersecurity", "Compliance", "Evidence Management"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: critical
version: "v1.0"
---

## Purpose

Surveilr is a comprehensive SQLite-based cybersecurity and compliance data platform designed to store and analyze file system resources in an immutable, append-only architecture. The database enables sophisticated evidence management, compliance tracking, and security intelligence through a unified data model that supports revision control, historical tracking, and comprehensive audit trails.

This core schema provides the foundational structure for storing devices, resources, and ingestion sessions that power Surveilr's resource surveillance capabilities across cybersecurity, compliance, and business intelligence use cases.

## Core Architecture Principles

### Immutable Append-Only Design
The Surveilr database follows key architectural principles:
- **Immutable Records**: All tables are generally append-only and immutable
- **Historical Tracking**: Complete revision control and change history for all resources
- **Audit Trails**: Comprehensive tracking of who, what, when, and why for compliance
- **Evidence Management**: Forensic-grade data integrity for cybersecurity investigations
- **Resource-Centric Model**: Everything flows through the uniform_resource table as the central intelligence hub

### Core Entity Model
```
Device → Ingest Session → Uniform Resource
   ↓           ↓              ↓
Behavior → File System → Content Intelligence
   ↓           ↓              ↓
Rules   → Processing  → Business Intelligence
```

## Fundamental Schema Structure

### Device Management Foundation
Surveilr operates on a **device-centric model** where all content discovery and processing is attributed to specific devices or systems. This enables:
- **Multi-tenant surveillance** across different organizational units
- **Source attribution** for all discovered content and evidence
- **Device behavior configuration** for different processing scenarios
- **Fleet management** for large-scale deployments

### Resource Surveillance Core
The **uniform_resource table** serves as the immutable central repository where:
- **Every file becomes a tracked resource** with unique identification
- **Content evolution is preserved** through multiple processing stages
- **Deduplication occurs** based on content fingerprinting
- **Processing history is maintained** for complete audit trails

### Ingestion Session Workflow
**Ingestion sessions** provide the operational framework for:
- **Batch processing** of content discovery and transformation
- **Session-based auditing** of all processing activities
- **Error tracking and diagnostics** for operational intelligence
- **Performance monitoring** and optimization insights

## Core Schema Tables

### device - Device Registry and Fleet Management

**Purpose**: Central registry for all devices, systems, and sources participating in the Surveilr ecosystem.

```sql
CREATE TABLE "device" (
    "device_id" VARCHAR PRIMARY KEY NOT NULL,
    "device_name" TEXT NOT NULL,
    "state" TEXT CHECK(state IN ('SINGLETON', 'PAIR', 'CLUSTER', 'RETIRED')) NOT NULL DEFAULT 'SINGLETON',
    "boundary" TEXT NOT NULL DEFAULT 'UNKNOWN',
    "segmentation" TEXT,
    "governance" TEXT CHECK(json_valid(governance) OR governance IS NULL),
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    UNIQUE("device_name")
);
```

**Key Features**:
- **Fleet Management**: Support for singleton devices, paired systems, and clusters
- **Boundary Management**: Network and security boundary classification
- **Governance Integration**: JSON-based governance and compliance configuration
- **State Tracking**: Device lifecycle management (active, paired, clustered, retired)

### uniform_resource - Central Content Intelligence Hub

**Purpose**: The immutable central repository where every piece of discovered content becomes a tracked, versioned resource.

```sql
CREATE TABLE "uniform_resource" (
    "uniform_resource_id" VARCHAR PRIMARY KEY NOT NULL,
    "device_id" VARCHAR NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "uri" TEXT NOT NULL,
    "content_digest" TEXT NOT NULL,
    "content" BLOB,
    "nature" TEXT,
    "size_bytes" INTEGER,
    "last_modified_at" TIMESTAMPTZ,
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("device_id", "content_digest", "uri", "size_bytes")
);
```

**Key Features**:
- **Universal Content Identity**: Every file, email, document, or data source becomes a uniform resource
- **Content Fingerprinting**: SHA-based deduplication prevents duplicate storage
- **Source Attribution**: Complete traceability to originating device and ingestion session
- **Immutable Storage**: Append-only design preserves complete content history
- **Flexible Content Types**: Support for binary (BLOB) and text content storage

### ur_ingest_session - Operational Intelligence and Audit Framework

**Purpose**: Tracks all content discovery and processing operations with complete operational intelligence.

```sql
CREATE TABLE "ur_ingest_session" (
    "ur_ingest_session_id" VARCHAR PRIMARY KEY NOT NULL,
    "device_id" VARCHAR NOT NULL,
    "behavior_id" VARCHAR,
    "behavior_json" TEXT CHECK(json_valid(behavior_json) OR behavior_json IS NULL),
    "ingest_started_at" TIMESTAMPTZ NOT NULL,
    "ingest_finished_at" TIMESTAMPTZ,
    "session_agent" TEXT CHECK(json_valid(session_agent)) NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    UNIQUE("device_id", "created_at")
);
```

**Key Features**:
- **Session-Based Processing**: All content discovery occurs within tracked sessions
- **Tool Attribution**: JSON metadata about processing tools and versions
- **Behavior Configuration**: Flexible configuration for different ingestion scenarios
- **Performance Monitoring**: Start/end timestamps for operational intelligence
- **Audit Compliance**: Complete chain of custody for all processing activities

### ingest_session_fs_path_entry - File System Intelligence

**Purpose**: Detailed tracking of every discovered file with complete processing status and diagnostics.

```sql
CREATE TABLE "ingest_session_fs_path_entry" (
    "ingest_session_fs_path_entry_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "uniform_resource_id" VARCHAR,
    "file_path_abs" TEXT NOT NULL,
    "file_basename" TEXT NOT NULL,
    "file_extn" TEXT,
    "ur_status" TEXT,
    "ur_diagnostics" TEXT CHECK(json_valid(ur_diagnostics) OR ur_diagnostics IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id")
);
```

**Key Features**:
- **File-Level Tracking**: Individual file discovery and processing status
- **Processing Diagnostics**: JSON-based error tracking and performance metrics
- **Success/Failure Analysis**: Complete processing outcome tracking
- **Revision Control**: Historical tracking of file changes across sessions

## Data Flow Architecture

### Content Discovery Workflow
```sql
-- 1. Device Registration
INSERT INTO device (device_id, device_name, boundary)
VALUES ('dev-001', 'security-workstation', 'internal');

-- 2. Ingestion Session Creation
INSERT INTO ur_ingest_session (device_id, ingest_started_at, session_agent)
VALUES ('dev-001', NOW(), '{"tool": "surveilr", "version": "1.0.0"}');

-- 3. File Discovery and Processing
INSERT INTO ingest_session_fs_path_entry 
(ingest_session_id, file_path_abs, file_basename, file_extn, ur_status)
VALUES ('session-001', '/docs/policy.pdf', 'policy', 'pdf', 'DISCOVERED');

-- 4. Uniform Resource Creation
INSERT INTO uniform_resource 
(device_id, ingest_session_id, uri, content_digest, content, nature)
VALUES ('dev-001', 'session-001', '/docs/policy.pdf', 'sha256-hash', [content], 'pdf');

-- 5. Processing Success Linkage
UPDATE ingest_session_fs_path_entry 
SET uniform_resource_id = 'resource-001', ur_status = 'SUCCESS'
WHERE file_path_abs = '/docs/policy.pdf';
```

### Historical Tracking and Revision Control
```sql
-- View file change history across multiple sessions
SELECT 
    ur.uri,
    ur.content_digest,
    ur.size_bytes,
    uis.ingest_started_at,
    ur.created_at,
    d.device_name
FROM uniform_resource ur
JOIN ur_ingest_session uis ON ur.ingest_session_id = uis.ur_ingest_session_id
JOIN device d ON ur.device_id = d.device_id
WHERE ur.uri = '/important/document.pdf'
ORDER BY ur.created_at;
```

## Business Intelligence Applications

### Cybersecurity Intelligence
```sql
-- Identify file system changes for security monitoring
SELECT 
    ur.uri,
    COUNT(*) as version_count,
    GROUP_CONCAT(ur.content_digest) as content_hashes,
    MIN(ur.created_at) as first_seen,
    MAX(ur.created_at) as last_seen,
    COUNT(DISTINCT d.device_id) as device_count
FROM uniform_resource ur
JOIN device d ON ur.device_id = d.device_id
GROUP BY ur.uri
HAVING version_count > 1
ORDER BY version_count DESC;
```

### Compliance Reporting
```sql
-- Generate compliance audit trail for specific time period
SELECT 
    d.device_name,
    d.boundary,
    COUNT(DISTINCT uis.ur_ingest_session_id) as ingestion_sessions,
    COUNT(DISTINCT ur.uniform_resource_id) as resources_processed,
    SUM(ur.size_bytes) as total_data_bytes,
    MIN(uis.ingest_started_at) as first_activity,
    MAX(uis.ingest_started_at) as last_activity
FROM device d
LEFT JOIN ur_ingest_session uis ON d.device_id = uis.device_id
LEFT JOIN uniform_resource ur ON uis.ur_ingest_session_id = ur.ingest_session_id
WHERE uis.ingest_started_at >= datetime('now', '-30 days')
GROUP BY d.device_id
ORDER BY resources_processed DESC;
```

### Operational Intelligence
```sql
-- Performance monitoring and optimization insights
SELECT 
    DATE(uis.ingest_started_at) as processing_date,
    COUNT(DISTINCT uis.ur_ingest_session_id) as sessions,
    COUNT(DISTINCT ur.uniform_resource_id) as resources_created,
    AVG(CASE WHEN uis.ingest_finished_at IS NOT NULL 
        THEN (julianday(uis.ingest_finished_at) - julianday(uis.ingest_started_at)) * 24 * 60 
        END) as avg_session_minutes,
    SUM(ur.size_bytes) / 1024 / 1024 as total_mb_processed
FROM ur_ingest_session uis
LEFT JOIN uniform_resource ur ON uis.ur_ingest_session_id = ur.ingest_session_id
WHERE uis.ingest_started_at >= datetime('now', '-7 days')
GROUP BY DATE(uis.ingest_started_at)
ORDER BY processing_date DESC;
```

## Integration Architecture

### Ecosystem Integration Points
The core schema integrates with specialized Surveilr ecosystems:

- **🔗 Orchestration**: `orchestration_session` links to devices for automated workflows
- **🔗 Organization**: `party` and `organization` tables for identity management
- **🔗 OSQuery**: `surveilr_osquery_ms_node` links to devices for endpoint monitoring
- **🔗 Transforms**: `uniform_resource_transform` for content intelligence extraction
- **🔗 Graphs**: `uniform_resource_edge` for relationship modeling

### Multi-Ecosystem Intelligence
```sql
-- Cross-ecosystem intelligence correlation
SELECT 
    d.device_name,
    COUNT(DISTINCT ur.uniform_resource_id) as content_resources,
    COUNT(DISTINCT os.orchestration_session_id) as orchestration_sessions,
    COUNT(DISTINCT osq.surveilr_osquery_ms_node_id) as osquery_nodes,
    COUNT(DISTINCT urt.uniform_resource_transform_id) as content_transforms
FROM device d
LEFT JOIN uniform_resource ur ON d.device_id = ur.device_id
LEFT JOIN orchestration_session os ON d.device_id = os.device_id
LEFT JOIN surveilr_osquery_ms_node osq ON d.device_id = osq.device_id
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
WHERE d.deleted_at IS NULL
GROUP BY d.device_id
ORDER BY content_resources DESC;
```

## Advanced Use Cases

### Security Incident Investigation
```sql
-- Forensic analysis: Find all resources modified around a security incident
WITH incident_timeframe AS (
    SELECT datetime('2024-01-15 14:00:00') as start_time,
           datetime('2024-01-15 16:00:00') as end_time
)
SELECT 
    ur.uri,
    ur.content_digest,
    ur.size_bytes,
    ur.last_modified_at,
    d.device_name,
    d.boundary,
    uis.ingest_started_at,
    json_extract(uis.session_agent, '$.tool') as processing_tool
FROM uniform_resource ur
JOIN device d ON ur.device_id = d.device_id
JOIN ur_ingest_session uis ON ur.ingest_session_id = uis.ur_ingest_session_id
CROSS JOIN incident_timeframe it
WHERE ur.last_modified_at BETWEEN it.start_time AND it.end_time
    OR uis.ingest_started_at BETWEEN it.start_time AND it.end_time
ORDER BY ur.last_modified_at, ur.uri;
```

### Data Governance and Quality
```sql
-- Data quality assessment across the entire platform
SELECT 
    'Device Coverage' as metric,
    COUNT(DISTINCT d.device_id) as total_devices,
    COUNT(DISTINCT ur.device_id) as devices_with_content,
    ROUND(COUNT(DISTINCT ur.device_id) * 100.0 / COUNT(DISTINCT d.device_id), 2) as coverage_percent
FROM device d
LEFT JOIN uniform_resource ur ON d.device_id = ur.device_id

UNION ALL

SELECT 
    'Content Processing Success' as metric,
    COUNT(DISTINCT isfpe.ingest_session_fs_path_entry_id) as total_files,
    COUNT(DISTINCT isfpe.uniform_resource_id) as successfully_processed,
    ROUND(COUNT(DISTINCT isfpe.uniform_resource_id) * 100.0 / COUNT(DISTINCT isfpe.ingest_session_fs_path_entry_id), 2) as success_percent
FROM ingest_session_fs_path_entry isfpe

UNION ALL

SELECT 
    'Session Completion Rate' as metric,
    COUNT(DISTINCT uis.ur_ingest_session_id) as total_sessions,
    COUNT(CASE WHEN uis.ingest_finished_at IS NOT NULL THEN 1 END) as completed_sessions,
    ROUND(COUNT(CASE WHEN uis.ingest_finished_at IS NOT NULL THEN 1 END) * 100.0 / COUNT(*), 2) as completion_percent
FROM ur_ingest_session uis;
```

## Performance and Optimization

### Essential Indexes
```sql
-- Core performance indexes for the schema
CREATE INDEX IF NOT EXISTS idx_uniform_resource_device_session ON uniform_resource(device_id, ingest_session_id);
CREATE INDEX IF NOT EXISTS idx_uniform_resource_digest ON uniform_resource(content_digest);
CREATE INDEX IF NOT EXISTS idx_uniform_resource_uri ON uniform_resource(uri);
CREATE INDEX IF NOT EXISTS idx_uniform_resource_created ON uniform_resource(created_at);

CREATE INDEX IF NOT EXISTS idx_ingest_session_device_started ON ur_ingest_session(device_id, ingest_started_at);
CREATE INDEX IF NOT EXISTS idx_ingest_session_finished ON ur_ingest_session(ingest_finished_at);

CREATE INDEX IF NOT EXISTS idx_fs_path_entry_session ON ingest_session_fs_path_entry(ingest_session_id);
CREATE INDEX IF NOT EXISTS idx_fs_path_entry_resource ON ingest_session_fs_path_entry(uniform_resource_id);
CREATE INDEX IF NOT EXISTS idx_fs_path_entry_status ON ingest_session_fs_path_entry(ur_status);

CREATE INDEX IF NOT EXISTS idx_device_name ON device(device_name);
CREATE INDEX IF NOT EXISTS idx_device_boundary ON device(boundary);
```

### Database Maintenance
```sql
-- Regular maintenance queries for optimal performance
-- 1. Check database integrity
PRAGMA integrity_check;

-- 2. Analyze query performance
PRAGMA optimize;

-- 3. Monitor database size and growth
SELECT 
    'Database Size' as metric,
    ROUND(page_count * page_size / 1024.0 / 1024.0, 2) as size_mb
FROM pragma_page_count(), pragma_page_size()

UNION ALL

SELECT 
    'Uniform Resources' as metric,
    COUNT(*) as count
FROM uniform_resource

UNION ALL

SELECT 
    'Ingestion Sessions' as metric,
    COUNT(*) as count
FROM ur_ingest_session;
```

## AI Questions This Document Should Answer

- What is the core architecture of Surveilr's database and how does it support cybersecurity and compliance use cases?
- How does the immutable append-only design enable revision control and historical tracking?
- What is the relationship between devices, ingestion sessions, and uniform resources?
- How does Surveilr handle file system surveillance and change detection?
- What audit trail and compliance capabilities are built into the core schema?
- How does the uniform_resource table serve as the central intelligence hub?
- What performance optimization strategies exist for large-scale deployments?
- How does the core schema integrate with other Surveilr ecosystem components?
- What business intelligence and reporting capabilities can be derived from the core data model?
- How does Surveilr support multi-tenant and fleet management scenarios?