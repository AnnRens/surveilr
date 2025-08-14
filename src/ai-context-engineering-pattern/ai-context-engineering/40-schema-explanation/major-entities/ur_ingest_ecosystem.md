---
title: "Schema: UR Ingest Ecosystem - Content Discovery and Processing Engine"
audience: ["Data Engineer", "DevOps Engineer", "Content Manager", "System Administrator", "Integration Specialist"]
domain: ["Data Strategy", "Content Management", "Automation", "Integration", "Processing"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
---

## Purpose

The UR Ingest ecosystem is Surveilr's data acquisition engine that discovers, classifies, and processes any content type into the uniform resource system. This comprehensive ingestion framework makes all content surveillance and intelligence possible by transforming chaotic, unstructured content from multiple sources into organized, queryable intelligence.

This ecosystem serves as Surveilr's "content hunting system" that systematically discovers, categorizes, and processes content from filesystems, email systems, project management platforms, and custom data sources.

## Core Ingestion Intelligence Concepts

### Central Processing Model
The ur_ingest system uses a **session-centric approach** where:
- **Sessions** = Content discovery expeditions with complete audit trails
- **Rules** = Classification and processing strategies that determine how content is handled
- **Entries** = Individual content items discovered and processed within sessions
- **Processing** = Transformation workflows that convert raw content into intelligence
- **Multi-Source Support** = Unified handling of files, emails, project data, and custom sources

### Key Design Principles
- **Everything starts with a session** and follows classification rules for processing
- **Processing flags determine transformation behavior** (storage, markdown conversion, metadata extraction)
- **Each source type has specialized workflows** (filesystem, IMAP, PLM, tasks)
- **Content flows from discovery → classification → processing → storage** with complete traceability
- **Diagnostics and status tracking** enable comprehensive troubleshooting and optimization

## Schema Entities

### ur_ingest_session - Central Command Center

**Purpose**: The mission control for content discovery operations where complex ingestion workflows are initiated, tracked, and completed.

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
    FOREIGN KEY("behavior_id") REFERENCES "behavior"("behavior_id"),
    UNIQUE("device_id", "created_at")
);
```

**Key Features**:
- **Mission Lifecycle**: Complete workflow execution tracking from start to finish
- **Agent Attribution**: JSON metadata about the tool/version performing ingestion
- **Behavior Configuration**: Flexible configuration for different ingestion scenarios
- **Device Context**: Links ingestion activities to specific devices or systems
- **Session Diagnostics**: Comprehensive logging for troubleshooting and optimization

### ur_ingest_resource_path_match_rule - Content Classification Engine

**Purpose**: The intelligent classification system that determines how content should be processed based on pattern matching and business rules.

```sql
CREATE TABLE "ur_ingest_resource_path_match_rule" (
    "ur_ingest_resource_path_match_rule_id" VARCHAR PRIMARY KEY NOT NULL,
    "namespace" TEXT NOT NULL,
    "regex" TEXT NOT NULL,
    "flags" TEXT NOT NULL,
    "nature" TEXT,
    "priority" TEXT,
    "description" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    UNIQUE("namespace", "regex")
);
```

**Key Features**:
- **Pattern-Based Classification**: Regex patterns match file paths, names, and extensions
- **Processing Flags**: Determine transformation behavior (storage, conversion, metadata extraction)
- **Priority System**: Higher priority rules override lower ones for complex scenarios
- **Namespace Organization**: Logical grouping of rules for different contexts
- **Flexible Configuration**: Support for complex business logic through elaboration

**Common Processing Flags**:
- `CONTENT_ACQUIRABLE` - Store file content in database
- `CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN` - Convert documents to markdown
- `CONTENT_ACQUIRABLE_METADATA` - Extract structured metadata
- `CAPTURABLE_EXECUTABLE` - Execute external tools/scripts
- `CAPTURABLE_EXECUTABLE_PYTHON` - Python-based processing

### ur_ingest_resource_path_rewrite_rule - Path Preprocessing

**Purpose**: Enables path transformation and normalization before classification and processing.

```sql
CREATE TABLE "ur_ingest_resource_path_rewrite_rule" (
    "ur_ingest_resource_path_rewrite_rule_id" VARCHAR PRIMARY KEY NOT NULL,
    "namespace" TEXT NOT NULL,
    "regex" TEXT NOT NULL,
    "replace" TEXT NOT NULL,
    "priority" TEXT,
    "description" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    UNIQUE("namespace", "regex", "replace")
);
```

## File System Ingestion Tables

### ur_ingest_session_fs_path - Scan Path Registry

**Purpose**: Defines the root paths or directories that will be scanned during filesystem ingestion sessions.

```sql
CREATE TABLE "ur_ingest_session_fs_path" (
    "ur_ingest_session_fs_path_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "root_path" TEXT NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("ingest_session_id", "root_path", "created_at")
);
```

### ur_ingest_session_fs_path_entry - File Processing Records

**Purpose**: Detailed inventory of every file discovered during filesystem scans with complete processing status and diagnostics.

```sql
CREATE TABLE "ur_ingest_session_fs_path_entry" (
    "ur_ingest_session_fs_path_entry_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "ingest_fs_path_id" VARCHAR NOT NULL,
    "uniform_resource_id" VARCHAR,
    "file_path_abs" TEXT NOT NULL,
    "file_path_rel_parent" TEXT NOT NULL,
    "file_path_rel" TEXT NOT NULL,
    "file_basename" TEXT NOT NULL,
    "file_extn" TEXT,
    "captured_executable" TEXT CHECK(json_valid(captured_executable) OR captured_executable IS NULL),
    "ur_status" TEXT,
    "ur_diagnostics" TEXT CHECK(json_valid(ur_diagnostics) OR ur_diagnostics IS NULL),
    "ur_transformations" TEXT CHECK(json_valid(ur_transformations) OR ur_transformations IS NULL),
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    FOREIGN KEY("ingest_fs_path_id") REFERENCES "ur_ingest_session_fs_path"("ur_ingest_session_fs_path_id"),
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id")
);
```

**Key Features**:
- **Granular File Tracking**: Individual file processing with complete path analysis
- **Processing Status**: SUCCESS, FAILED, SKIPPED tracking with detailed diagnostics
- **Transformation Metadata**: JSON tracking of applied transformations and results
- **Error Analysis**: Comprehensive diagnostics for troubleshooting processing failures
- **Link to Results**: Foreign key to uniform_resource for successful processing outcomes

## Email Ingestion Tables

### ur_ingest_session_imap_account - Email Account Management

**Purpose**: Configuration and tracking for IMAP email account connections during ingestion sessions.

```sql
CREATE TABLE "ur_ingest_session_imap_account" (
    "ur_ingest_session_imap_account_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "email" TEXT,
    "password" TEXT,
    "host" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("ingest_session_id", "email")
);
```

### ur_ingest_session_imap_acct_folder - Email Folder Discovery

**Purpose**: Tracks discovered email folders within IMAP accounts during ingestion.

```sql
CREATE TABLE "ur_ingest_session_imap_acct_folder" (
    "ur_ingest_session_imap_acct_folder_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_account_id" VARCHAR NOT NULL,
    "folder_name" TEXT NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_account_id") REFERENCES "ur_ingest_session_imap_account"("ur_ingest_session_imap_account_id"),
    UNIQUE("ingest_account_id", "folder_name")
);
```

### ur_ingest_session_imap_acct_folder_message - Email Message Processing

**Purpose**: Individual email message discovery and processing tracking with complete metadata extraction.

```sql
CREATE TABLE "ur_ingest_session_imap_acct_folder_message" (
    "ur_ingest_session_imap_acct_folder_message_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_imap_acct_folder_id" VARCHAR NOT NULL,
    "uniform_resource_id" VARCHAR,
    "message_id" TEXT NOT NULL,
    "subject" TEXT,
    "from_addr" TEXT,
    "from_name" TEXT,
    "to_addr" TEXT,
    "to_name" TEXT,
    "cc" TEXT,
    "bcc" TEXT,
    "email_date" TIMESTAMPTZ,
    "status" TEXT CHECK(json_valid(status) OR status IS NULL),
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_imap_acct_folder_id") REFERENCES "ur_ingest_session_imap_acct_folder"("ur_ingest_session_imap_acct_folder_id"),
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id"),
    UNIQUE("ingest_imap_acct_folder_id", "message_id")
);
```

### ur_ingest_session_attachment - Email Attachment Processing

**Purpose**: Email attachment discovery, extraction, and processing into uniform resources.

```sql
CREATE TABLE "ur_ingest_session_attachment" (
    "ur_ingest_session_attachment_id" VARCHAR PRIMARY KEY NOT NULL,
    "uniform_resource_id" VARCHAR,
    "name" TEXT NOT NULL,
    "uri" TEXT,
    "content_type" TEXT,
    "size_bytes" INTEGER,
    "checksum" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id")
);
```

## Project Lifecycle Management (PLM) Ingestion Tables

### ur_ingest_session_plm_account - PLM Organization Integration

**Purpose**: Configuration for integrating with project management platforms like GitHub, GitLab, JIRA, etc.

```sql
CREATE TABLE "ur_ingest_session_plm_account" (
    "ur_ingest_session_plm_account_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "provider" TEXT NOT NULL,
    "org_name" TEXT NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("ingest_session_id", "org_name")
);
```

### ur_ingest_session_plm_acct_project - Project Discovery

**Purpose**: Tracks discovered projects within PLM organizations during ingestion.

```sql
CREATE TABLE "ur_ingest_session_plm_acct_project" (
    "ur_ingest_session_plm_acct_project_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_account_id" VARCHAR NOT NULL,
    "project_id" TEXT NOT NULL,
    "name" TEXT NOT NULL,
    "description" TEXT,
    "forked_from" TEXT,
    "visibility" TEXT,
    "project_created_at" TIMESTAMPTZ,
    "project_updated_at" TIMESTAMPTZ,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ingest_account_id") REFERENCES "ur_ingest_session_plm_account"("ur_ingest_session_plm_account_id"),
    UNIQUE("ingest_account_id", "project_id")
);
```

### ur_ingest_session_plm_acct_project_issue - Issue and Task Processing

**Purpose**: Comprehensive tracking of issues, tasks, and tickets from project management systems.

```sql
CREATE TABLE "ur_ingest_session_plm_acct_project_issue" (
    "ur_ingest_session_plm_acct_project_issue_id" VARCHAR PRIMARY KEY NOT NULL,
    "ur_ingest_session_plm_acct_project_id" VARCHAR NOT NULL,
    "issue_id" TEXT NOT NULL,
    "issue_number" INTEGER,
    "title" TEXT NOT NULL,
    "body" TEXT,
    "state" TEXT,
    "issue_created_at" TIMESTAMPTZ,
    "issue_updated_at" TIMESTAMPTZ,
    "issue_closed_at" TIMESTAMPTZ,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("ur_ingest_session_plm_acct_project_id") REFERENCES "ur_ingest_session_plm_acct_project"("ur_ingest_session_plm_acct_project_id"),
    UNIQUE("ur_ingest_session_plm_acct_project_id", "issue_id")
);
```

## Custom Task Processing

### ur_ingest_session_task - Custom Ingestion Tasks

**Purpose**: Support for custom ingestion workflows and executable content processing beyond standard file/email/PLM sources.

```sql
CREATE TABLE "ur_ingest_session_task" (
    "ur_ingest_session_task_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "uniform_resource_id" VARCHAR,
    "captured_executable" TEXT CHECK(json_valid(captured_executable)) NOT NULL,
    "ur_status" TEXT,
    "ur_diagnostics" TEXT CHECK(json_valid(ur_diagnostics) OR ur_diagnostics IS NULL),
    "ur_transformations" TEXT CHECK(json_valid(ur_transformations) OR ur_transformations IS NULL),
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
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

## Relationships

- **🔗 Session to Device**: `ur_ingest_session.device_id` → `device.device_id`
- **🔗 Session to Behavior**: `ur_ingest_session.behavior_id` → `behavior.behavior_id`
- **🔗 Entry to Session**: `ur_ingest_session_fs_path_entry.ingest_session_id` → `ur_ingest_session.ur_ingest_session_id`
- **🔗 Entry to Uniform Resource**: `ur_ingest_session_fs_path_entry.uniform_resource_id` → `uniform_resource.uniform_resource_id`
- **🔗 IMAP Account to Session**: `ur_ingest_session_imap_account.ingest_session_id` → `ur_ingest_session.ur_ingest_session_id`
- **🔗 PLM Account to Session**: `ur_ingest_session_plm_account.ingest_session_id` → `ur_ingest_session.ur_ingest_session_id`

## Sample Queries

### Ingestion Session Performance Analysis
```sql
-- Comprehensive session performance overview
SELECT 
    uis.ur_ingest_session_id,
    uis.device_id,
    uis.ingest_started_at,
    uis.ingest_finished_at,
    ROUND((julianday(uis.ingest_finished_at) - julianday(uis.ingest_started_at)) * 24 * 60, 2) as duration_minutes,
    COUNT(DISTINCT uisfpe.ur_ingest_session_fs_path_entry_id) as files_processed,
    COUNT(DISTINCT ur.uniform_resource_id) as resources_created,
    json_extract(uis.session_agent, '$.name') as agent_name,
    json_extract(uis.session_agent, '$.version') as agent_version
FROM ur_ingest_session uis
LEFT JOIN ur_ingest_session_fs_path_entry uisfpe ON uis.ur_ingest_session_id = uisfpe.ingest_session_id
LEFT JOIN uniform_resource ur ON uisfpe.uniform_resource_id = ur.uniform_resource_id
GROUP BY uis.ur_ingest_session_id
ORDER BY uis.ingest_started_at DESC;
```

### Classification Rule Effectiveness
```sql
-- Analyze how well classification rules are performing
SELECT 
    uirpmr.namespace,
    uirpmr.regex,
    uirpmr.flags,
    uirpmr.nature,
    COUNT(uisfpe.ur_ingest_session_fs_path_entry_id) as files_matched,
    COUNT(ur.uniform_resource_id) as resources_created,
    ROUND(COUNT(ur.uniform_resource_id) * 100.0 / COUNT(uisfpe.ur_ingest_session_fs_path_entry_id), 2) as success_rate
FROM ur_ingest_resource_path_match_rule uirpmr
LEFT JOIN ur_ingest_session_fs_path_entry uisfpe ON uisfpe.file_path_abs REGEXP uirpmr.regex
LEFT JOIN uniform_resource ur ON uisfpe.uniform_resource_id = ur.uniform_resource_id
GROUP BY uirpmr.ur_ingest_resource_path_match_rule_id
ORDER BY files_matched DESC;
```

### Content Processing Status Analysis
```sql
-- Analyze processing outcomes by status
SELECT 
    uisfpe.ur_status,
    COUNT(*) as file_count,
    COUNT(DISTINCT uisfpe.uniform_resource_id) as unique_resources,
    AVG(CASE WHEN ur.size_bytes IS NOT NULL THEN ur.size_bytes ELSE 0 END) as avg_file_size,
    GROUP_CONCAT(DISTINCT ur.nature) as content_types
FROM ur_ingest_session_fs_path_entry uisfpe
LEFT JOIN uniform_resource ur ON uisfpe.uniform_resource_id = ur.uniform_resource_id
GROUP BY uisfpe.ur_status
ORDER BY file_count DESC;
```

### Multi-Source Content Integration
```sql
-- Track content discovery across different source types
SELECT 
    'filesystem' as source_type,
    COUNT(DISTINCT uisfpe.ur_ingest_session_fs_path_entry_id) as items_discovered,
    COUNT(DISTINCT uisfpe.uniform_resource_id) as resources_created,
    AVG(CASE WHEN ur.size_bytes IS NOT NULL THEN ur.size_bytes ELSE 0 END) as avg_size
FROM ur_ingest_session_fs_path_entry uisfpe
LEFT JOIN uniform_resource ur ON uisfpe.uniform_resource_id = ur.uniform_resource_id

UNION ALL

SELECT 
    'email' as source_type,
    COUNT(DISTINCT uisiafm.ur_ingest_session_imap_acct_folder_message_id) as items_discovered,
    COUNT(DISTINCT uisiafm.uniform_resource_id) as resources_created,
    AVG(CASE WHEN ur.size_bytes IS NOT NULL THEN ur.size_bytes ELSE 0 END) as avg_size
FROM ur_ingest_session_imap_acct_folder_message uisiafm
LEFT JOIN uniform_resource ur ON uisiafm.uniform_resource_id = ur.uniform_resource_id

UNION ALL

SELECT 
    'plm_issues' as source_type,
    COUNT(DISTINCT uispapi.ur_ingest_session_plm_acct_project_issue_id) as items_discovered,
    0 as resources_created,
    AVG(LENGTH(uispapi.body)) as avg_size
FROM ur_ingest_session_plm_acct_project_issue uispapi

ORDER BY items_discovered DESC;
```

### Email Intelligence Analysis
```sql
-- Comprehensive email ingestion analysis
SELECT 
    uisia.email,
    uisia.host,
    COUNT(DISTINCT uisiaf.ur_ingest_session_imap_acct_folder_id) as folder_count,
    COUNT(DISTINCT uisiafm.ur_ingest_session_imap_acct_folder_message_id) as total_messages,
    COUNT(CASE WHEN json_extract(uisiafm.status, '$[0]') = 'unread' THEN 1 END) as unread_messages,
    COUNT(DISTINCT uisa.ur_ingest_session_attachment_id) as total_attachments,
    MIN(uisiafm.email_date) as oldest_message,
    MAX(uisiafm.email_date) as newest_message
FROM ur_ingest_session_imap_account uisia
LEFT JOIN ur_ingest_session_imap_acct_folder uisiaf ON uisia.ur_ingest_session_imap_account_id = uisiaf.ingest_account_id
LEFT JOIN ur_ingest_session_imap_acct_folder_message uisiafm ON uisiaf.ur_ingest_session_imap_acct_folder_id = uisiafm.ingest_imap_acct_folder_id
LEFT JOIN ur_ingest_session_attachment uisa ON uisiafm.uniform_resource_id = uisa.uniform_resource_id
GROUP BY uisia.ur_ingest_session_imap_account_id
ORDER BY total_messages DESC;
```

## Integration Patterns

### Ingestion + Orchestration Intelligence
```sql
-- Link ingestion sessions to orchestration workflows
SELECT 
    uis.ur_ingest_session_id,
    uis.device_id,
    uis.ingest_started_at,
    os.orchestration_session_id,
    on.nature as orchestration_type,
    COUNT(DISTINCT uisfpe.uniform_resource_id) as resources_created,
    COUNT(DISTINCT urt.uniform_resource_transform_id) as transforms_created
FROM ur_ingest_session uis
LEFT JOIN orchestration_session os ON uis.device_id = os.device_id
    AND ABS(julianday(uis.ingest_started_at) - julianday(os.orch_started_at)) < 1
LEFT JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
LEFT JOIN ur_ingest_session_fs_path_entry uisfpe ON uis.ur_ingest_session_id = uisfpe.ingest_session_id
LEFT JOIN uniform_resource_transform urt ON uisfpe.uniform_resource_id = urt.uniform_resource_id
WHERE uis.ingest_started_at >= datetime('now', '-7 days')
GROUP BY uis.ur_ingest_session_id
ORDER BY uis.ingest_started_at DESC;
```

### Cross-Content Analysis
```sql
-- Find content that appears across multiple ingestion sources
SELECT 
    ur.content_digest,
    ur.uri,
    ur.nature,
    ur.size_bytes,
    COUNT(DISTINCT uis.device_id) as device_count,
    GROUP_CONCAT(DISTINCT uis.device_id) as devices,
    MIN(ur.created_at) as first_seen,
    MAX(ur.created_at) as last_seen
FROM uniform_resource ur
JOIN ur_ingest_session uis ON ur.ingest_session_id = uis.ur_ingest_session_id
GROUP BY ur.content_digest
HAVING device_count > 1
ORDER BY device_count DESC, ur.size_bytes DESC;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Core ingestion session indexes
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_device_started ON ur_ingest_session(device_id, ingest_started_at);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_finished ON ur_ingest_session(ingest_finished_at);

-- File system path indexes
CREATE INDEX IF NOT EXISTS idx_ur_ingest_fs_path_entry_session_path ON ur_ingest_session_fs_path_entry(ingest_session_id, file_path_abs);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_fs_path_entry_ur_id ON ur_ingest_session_fs_path_entry(uniform_resource_id);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_fs_path_entry_extension ON ur_ingest_session_fs_path_entry(file_extn);

-- Classification rule indexes
CREATE INDEX IF NOT EXISTS idx_ur_ingest_match_rule_namespace ON ur_ingest_resource_path_match_rule(namespace);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_match_rule_priority ON ur_ingest_resource_path_match_rule(priority);

-- Email-specific indexes
CREATE INDEX IF NOT EXISTS idx_ur_ingest_imap_message_date ON ur_ingest_session_imap_acct_folder_message(email_date);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_imap_message_subject ON ur_ingest_session_imap_acct_folder_message(subject);

-- PLM-specific indexes
CREATE INDEX IF NOT EXISTS idx_ur_ingest_plm_issue_state ON ur_ingest_session_plm_acct_project_issue(state);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_plm_issue_created ON ur_ingest_session_plm_acct_project_issue(issue_created_at);
```

## Elaboration Examples

### Ingestion Session Elaboration (Configuration Context)
```json
{
  "session_configuration": {
    "max_file_size": "100MB",
    "allowed_extensions": [".pdf", ".docx", ".txt", ".md"],
    "excluded_paths": ["/tmp", "/cache", "node_modules"],
    "depth_limit": 10,
    "follow_symlinks": false
  },
  "processing_options": {
    "parallel_workers": 4,
    "batch_size": 100,
    "retry_attempts": 3,
    "timeout_seconds": 300
  },
  "quality_controls": {
    "virus_scanning": true,
    "content_validation": true,
    "duplicate_detection": true,
    "metadata_extraction": true
  },
  "compliance_requirements": {
    "data_retention": "7_years",
    "encryption_at_rest": true,
    "audit_logging": true,
    "gdpr_compliance": true
  }
}
```

### Classification Rule Elaboration (Business Logic)
```json
{
  "rule_context": {
    "business_purpose": "Legal document processing",
    "compliance_framework": "SOX",
    "department": "legal",
    "priority_rationale": "high_value_content"
  },
  "processing_configuration": {
    "transformation_tools": ["markitdown", "transform-markdown"],
    "metadata_extractors": ["pdf-metadata", "ocr-engine"],
    "quality_thresholds": {
      "min_confidence": 0.8,
      "max_processing_time": "5_minutes"
    }
  },
  "routing_rules": {
    "success_destination": "legal_content_store",
    "failure_destination": "processing_queue",
    "notification_recipients": ["legal-team@company.com"]
  }
}
```

### File Entry Elaboration (Processing Details)
```json
{
  "file_analysis": {
    "mime_type": "application/pdf",
    "encoding": "UTF-8",
    "creation_date": "2024-01-15T10:30:00Z",
    "last_modified": "2024-01-16T14:22:00Z",
    "file_permissions": "644",
    "owner": "legal-user"
  },
  "processing_results": {
    "transformation_applied": "markitdown",
    "processing_time_ms": 2500,
    "output_size_reduction": 0.75,
    "quality_score": 0.95,
    "confidence_level": "high"
  },
  "business_classification": {
    "document_type": "contract",
    "sensitivity_level": "confidential",
    "retention_class": "legal_permanent",
    "access_restrictions": ["legal_team", "executives"]
  }
}
```

## AI Questions This Document Should Answer

- How does the UR Ingest ecosystem discover and classify content from multiple sources?
- What processing workflows exist for different content types and classification rules?
- How are ingestion sessions managed and tracked for audit and troubleshooting?
- What multi-source integration capabilities exist for files, email, and project management systems?
- How does content flow from discovery through classification to uniform resource creation?
- What performance optimization strategies exist for large-scale content ingestion?
- How are processing failures diagnosed and resolved through the diagnostics system?
- What business intelligence can be derived from ingestion session analysis?
- How does the ingestion ecosystem integrate with orchestration and transformation systems?
- What compliance and audit capabilities are built into the ingestion workflow?