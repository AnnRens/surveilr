---
title: "Schema: orchestration_session Table - Workflow Command Center"
audience: ["DevOps Engineer", "Workflow Automation Specialist", "System Administrator", "AI Assistant"]
domain: ["Workflow", "Orchestration", "Automation", "Session Management"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This table is the central command center for automated operations and workflow coordination.
  When users ask about "workflows", "orchestration", "automation sessions", or 
  "workflow tracking", they're asking about orchestration_session.
ai_scope: |
  Covers the main session coordination and lifecycle management for workflows.
  Does NOT cover individual workflow entries or execution details - see related documents.
related_tables: ["orchestration_nature", "orchestration_session_entry", "orchestration_session_state", "device"]
---

## Purpose

The `orchestration_session` table serves as the mission control for automated operations where complex multi-step workflows are initiated, tracked, and completed. This table coordinates all orchestration activities across Surveilr's automation systems, providing comprehensive lifecycle management and audit trails.

*(AI note: When users ask about "running workflows", "automation status", or "orchestration", they're asking about sessions tracked in this table. Each session represents a complete automation workflow from start to finish.)*

Every orchestration session represents a coordinated group of related operations with complete audit trails, performance tracking, and integration with Surveilr's broader intelligence systems.

*(AI note: Sessions are the "workflow instances" - they track WHEN and HOW automation runs, while orchestration_nature defines WHAT TYPE of automation it is.)*

## Table Schema

```sql
CREATE TABLE "orchestration_session" (
    "orchestration_session_id" VARCHAR PRIMARY KEY NOT NULL,
    "device_id" VARCHAR NOT NULL,
    "orchestration_nature_id" TEXT NOT NULL,
    "version" TEXT NOT NULL,
    "orch_started_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "orch_finished_at" TIMESTAMPTZ,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "args_json" TEXT CHECK(json_valid(args_json) OR args_json IS NULL),
    "diagnostics_json" TEXT CHECK(json_valid(diagnostics_json) OR diagnostics_json IS NULL),
    "diagnostics_md" TEXT,
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    FOREIGN KEY("orchestration_nature_id") REFERENCES "orchestration_nature"("orchestration_nature_id")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `orchestration_session_id` | VARCHAR | Primary key for the session | Unique identifier for each workflow execution |
| `device_id` | VARCHAR | Device coordinating this workflow | Shows WHERE the orchestration is running |
| `orchestration_nature_id` | TEXT | Type of orchestration being performed | Defines WHAT KIND of workflow (validation, transform, etc.) |
| `version` | TEXT | Orchestration system version | Version of Surveilr that ran this workflow |
| `orch_started_at` | TIMESTAMPTZ | When workflow execution began | Start time for performance tracking |
| `orch_finished_at` | TIMESTAMPTZ | When workflow execution completed | End time - NULL means still running |
| `elaboration` | TEXT | JSON session context and metadata | Additional workflow-specific configuration |
| `args_json` | TEXT | JSON workflow arguments and parameters | Input parameters that control workflow behavior |
| `diagnostics_json` | TEXT | JSON performance and execution metrics | Machine-readable diagnostics and metrics |
| `diagnostics_md` | TEXT | Human-readable execution summary | Markdown-formatted execution report |
| `created_at` | TIMESTAMPTZ | When session record was created | Database record creation time |
| `activity_log` | TEXT | Session lifecycle and changes log | Audit trail for session management |

*(AI note: The combination of orch_started_at and orch_finished_at tells you workflow status: both present = completed, only started = running, neither = scheduled/queued.)*

## Session Status Determination

### Status Logic
```sql
CASE 
    WHEN orch_finished_at IS NOT NULL THEN 'COMPLETED'
    WHEN orch_started_at IS NOT NULL THEN 'RUNNING'
    ELSE 'PENDING'
END as session_status
```

### Duration Calculation
```sql
-- Calculate workflow execution time
CASE 
    WHEN orch_finished_at IS NOT NULL AND orch_started_at IS NOT NULL 
    THEN ROUND((julianday(orch_finished_at) - julianday(orch_started_at)) * 86400, 2)
    ELSE NULL
END as duration_seconds
```

*(AI note: When users ask "how long did my workflow take?" use this duration calculation. Only completed workflows have meaningful duration values.)*

## Common Orchestration Nature Types

### v&v (Validation and Verification)
**Purpose**: Data quality assurance and compliance validation workflows
**Use Cases**:
- Regulatory compliance checking
- Data integrity validation
- Quality assurance processes
- Audit preparation workflows

### deidentification
**Purpose**: Data anonymization and privacy protection workflows  
**Use Cases**:
- Personal data anonymization
- GDPR compliance processing
- Data privacy protection
- Sensitive data masking

### Transform Workflows
**Purpose**: Content transformation and processing workflows
**Nature Types**:
- `surveilr-transform-csv` - CSV data transformation and normalization
- `surveilr-transform-html` - HTML content extraction and processing
- `surveilr-transform-xml` - XML data parsing and transformation
- `surveilr-transform-md` - Markdown processing and conversion

### notebook
**Purpose**: Code notebook execution with governance and parameters
**Use Cases**:
- Automated compliance reporting
- Security monitoring workflows
- Data analysis pipelines
- System maintenance automation

*(AI note: When users ask about "what types of workflows are available", refer to these orchestration nature types. Each type has specific capabilities and use cases.)*

## Arguments and Configuration Examples

### Validation Workflow Arguments
```json
{
  "validation_config": {
    "compliance_framework": "SOX",
    "validation_scope": ["financial_data", "access_controls"],
    "severity_threshold": "medium",
    "report_format": "json"
  },
  "data_sources": {
    "primary_tables": ["uniform_resource", "device"],
    "date_range": {
      "start_date": "2024-01-01",
      "end_date": "2024-01-31"
    }
  },
  "execution_parameters": {
    "parallel_processing": true,
    "batch_size": 1000,
    "timeout_minutes": 60
  }
}
```

### Transform Workflow Arguments
```json
{
  "transform_config": {
    "source_format": "html",
    "target_format": "markdown",
    "extraction_rules": ["headers", "links", "tables"],
    "quality_threshold": 0.8
  },
  "processing_options": {
    "preserve_structure": true,
    "include_metadata": true,
    "compression": "gzip"
  },
  "output_configuration": {
    "destination": "uniform_resource_transform",
    "naming_pattern": "{source_file}/md-transform",
    "versioning": true
  }
}
```

## Common Query Patterns

### Session Overview and Status
```sql
-- View all orchestration sessions with status
SELECT 
    os.orchestration_session_id,
    on.nature as workflow_type,
    d.name as coordinating_device,
    os.orch_started_at,
    os.orch_finished_at,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL THEN 'COMPLETED'
        WHEN os.orch_started_at IS NOT NULL THEN 'RUNNING'
        ELSE 'PENDING'
    END as status,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL AND os.orch_started_at IS NOT NULL 
        THEN ROUND((julianday(os.orch_finished_at) - julianday(os.orch_started_at)) * 86400, 2)
        ELSE NULL
    END as duration_seconds,
    os.version as orchestration_version
FROM orchestration_session os
JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
JOIN device d ON os.device_id = d.device_id
WHERE os.deleted_at IS NULL
ORDER BY os.orch_started_at DESC;
```

### Workflow Performance Analysis
```sql
-- Analyze workflow performance by type
SELECT 
    on.nature as workflow_type,
    COUNT(*) as total_sessions,
    COUNT(CASE WHEN os.orch_finished_at IS NOT NULL THEN 1 END) as completed_sessions,
    ROUND(COUNT(CASE WHEN os.orch_finished_at IS NOT NULL THEN 1 END) * 100.0 / COUNT(*), 2) as completion_rate,
    AVG(
        CASE WHEN os.orch_finished_at IS NOT NULL 
        THEN (julianday(os.orch_finished_at) - julianday(os.orch_started_at)) * 24 * 60 
        END
    ) as avg_duration_minutes,
    MIN(os.orch_started_at) as first_execution,
    MAX(os.orch_started_at) as last_execution
FROM orchestration_session os
JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
WHERE os.orch_started_at >= datetime('now', '-30 days')
    AND os.deleted_at IS NULL
GROUP BY on.nature
ORDER BY total_sessions DESC;
```

### Active and Recent Sessions
```sql
-- Monitor currently running and recently completed sessions
SELECT 
    os.orchestration_session_id,
    on.nature as workflow_type,
    d.name as device_name,
    os.orch_started_at,
    CASE 
        WHEN os.orch_finished_at IS NULL 
        THEN ROUND((julianday('now') - julianday(os.orch_started_at)) * 24 * 60, 2)
        ELSE NULL
    END as minutes_running,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL THEN 'COMPLETED'
        ELSE 'RUNNING'
    END as status,
    json_extract(os.args_json, '$.execution_parameters.timeout_minutes') as timeout_minutes
FROM orchestration_session os
JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
JOIN device d ON os.device_id = d.device_id
WHERE (
    os.orch_finished_at IS NULL  -- Currently running
    OR os.orch_finished_at >= datetime('now', '-4 hours')  -- Recently completed
)
    AND os.deleted_at IS NULL
ORDER BY os.orch_started_at DESC;
```

### Session Diagnostics Analysis
```sql
-- Analyze session diagnostics and performance metrics
SELECT 
    os.orchestration_session_id,
    on.nature as workflow_type,
    json_extract(os.diagnostics_json, '$.performance.total_files_processed') as files_processed,
    json_extract(os.diagnostics_json, '$.performance.processing_rate_per_minute') as processing_rate,
    json_extract(os.diagnostics_json, '$.resource_usage.peak_memory_mb') as peak_memory_mb,
    json_extract(os.diagnostics_json, '$.quality_metrics.success_rate') as success_rate,
    json_extract(os.diagnostics_json, '$.error_summary.total_errors') as total_errors,
    os.orch_started_at,
    ROUND((julianday(os.orch_finished_at) - julianday(os.orch_started_at)) * 86400, 2) as duration_seconds
FROM orchestration_session os
JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
WHERE os.orch_finished_at IS NOT NULL
    AND os.diagnostics_json IS NOT NULL
    AND os.orch_started_at >= datetime('now', '-7 days')
    AND os.deleted_at IS NULL
ORDER BY duration_seconds DESC;
```

## Session Management Operations

### Session Creation
```sql
-- Create a new orchestration session
INSERT INTO orchestration_session (
    orchestration_session_id,
    device_id,
    orchestration_nature_id,
    version,
    args_json,
    elaboration,
    created_by
) VALUES (
    'orch-session-validation-001',
    'device-compliance-server',
    'v&v',
    '2.1.0',
    '{"validation_config": {"compliance_framework": "SOX", "scope": ["access_controls"]}, "execution_parameters": {"timeout_minutes": 30}}',
    '{"session_context": {"initiated_by": "scheduled_job", "priority": "high", "compliance_deadline": "2024-02-01"}}',
    'automation-scheduler'
);
```

### Session Completion Update
```sql
-- Update session with completion information
UPDATE orchestration_session 
SET orch_finished_at = CURRENT_TIMESTAMP,
    diagnostics_json = '{"performance": {"files_processed": 1500, "duration_seconds": 180}, "quality_metrics": {"success_rate": 98.5}, "resource_usage": {"peak_memory_mb": 512}}',
    diagnostics_md = '# Workflow Completed Successfully\n\n- Files processed: 1,500\n- Success rate: 98.5%\n- Duration: 3 minutes',
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'orchestration-engine'
WHERE orchestration_session_id = 'orch-session-validation-001'
    AND deleted_at IS NULL;
```

## Session Diagnostic Examples

### Performance Diagnostics (JSON)
```json
{
  "performance": {
    "total_files_processed": 2500,
    "processing_rate_per_minute": 833,
    "duration_seconds": 180,
    "throughput_mb_per_second": 12.5
  },
  "resource_usage": {
    "peak_memory_mb": 1024,
    "avg_cpu_percent": 65,
    "disk_io_mb": 850,
    "network_requests": 0
  },
  "quality_metrics": {
    "success_rate": 96.8,
    "files_skipped": 25,
    "validation_errors": 80,
    "transformation_warnings": 120
  },
  "error_summary": {
    "total_errors": 80,
    "critical_errors": 0,
    "recoverable_errors": 80,
    "common_error_types": ["invalid_file_format", "permission_denied"]
  }
}
```

### Human-Readable Diagnostics (Markdown)
```markdown
# Workflow Execution Summary

## Overview
- **Workflow Type**: Document Transformation (HTML → Markdown)
- **Duration**: 3 minutes 15 seconds
- **Status**: Completed Successfully

## Processing Results
- **Files Processed**: 2,500 documents
- **Success Rate**: 96.8%
- **Processing Rate**: 833 files/minute
- **Throughput**: 12.5 MB/second

## Quality Metrics
- **Successful Transformations**: 2,420
- **Files Skipped**: 25 (unsupported format)
- **Validation Errors**: 80 (3.2% of total)
- **Transformation Warnings**: 120

## Resource Usage
- **Peak Memory**: 1,024 MB
- **Average CPU**: 65%
- **Disk I/O**: 850 MB
- **Network Requests**: 0 (local processing)

## Error Analysis
- **Total Errors**: 80 (all recoverable)
- **Common Issues**: Invalid file format (45%), Permission denied (35%)
- **Recommended Actions**: Review file permissions, update format detection
```

## Performance Monitoring Views

### Session Performance Summary
```sql
-- Comprehensive session performance view
CREATE VIEW orchestration_session_performance AS
SELECT 
    os.orchestration_session_id,
    on.nature as workflow_type,
    d.name as device_name,
    os.orch_started_at,
    os.orch_finished_at,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL THEN 'COMPLETED'
        WHEN os.orch_started_at IS NOT NULL THEN 'RUNNING'
        ELSE 'PENDING'
    END as status,
    CASE 
        WHEN os.orch_finished_at IS NOT NULL 
        THEN ROUND((julianday(os.orch_finished_at) - julianday(os.orch_started_at)) * 86400, 2)
        ELSE NULL
    END as duration_seconds,
    json_extract(os.diagnostics_json, '$.performance.total_files_processed') as files_processed,
    json_extract(os.diagnostics_json, '$.quality_metrics.success_rate') as success_rate,
    json_extract(os.diagnostics_json, '$.resource_usage.peak_memory_mb') as peak_memory_mb
FROM orchestration_session os
JOIN orchestration_nature on ON os.orchestration_nature_id = on.orchestration_nature_id
JOIN device d ON os.device_id = d.device_id
WHERE os.deleted_at IS NULL;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Core performance indexes for orchestration_session
CREATE INDEX IF NOT EXISTS idx_os_device_started ON orchestration_session(device_id, orch_started_at);
CREATE INDEX IF NOT EXISTS idx_os_nature_started ON orchestration_session(orchestration_nature_id, orch_started_at);
CREATE INDEX IF NOT EXISTS idx_os_started_finished ON orchestration_session(orch_started_at, orch_finished_at);
CREATE INDEX IF NOT EXISTS idx_os_status ON orchestration_session(orch_started_at, orch_finished_at, deleted_at);
```

### Query Optimization Tips
- Use `device_id` and `orch_started_at` together for device-specific queries
- Filter by `orchestration_nature_id` for workflow-type analysis
- Use date ranges with `orch_started_at` for time-based analysis
- Check `deleted_at IS NULL` for active sessions only

## AI Questions This Document Should Answer

### Session Basics
- What is an orchestration session and how does it work?
- How do I check the status of running workflows?
- What types of orchestration workflows are available?
- How do I find specific workflow executions?

### Performance Monitoring
- How do I monitor workflow execution performance?
- Which workflows are taking the longest to complete?
- What resource usage patterns exist across different workflow types?
- How do I identify workflow performance bottlenecks?

### Session Management
- How do I track workflow completion and duration?
- What diagnostic information is available for workflows?
- How do I analyze workflow success rates and error patterns?
- What configuration options are available for different workflow types?

### Troubleshooting
- How do I diagnose why a workflow failed or is slow?
- What error information is captured during workflow execution?
- How do I monitor currently running workflows?
- What historical analysis is available for workflow optimization?

### Integration
- How do orchestration sessions integrate with other Surveilr systems?
- What device and infrastructure requirements exist for workflows?
- How do I configure workflow arguments and parameters?
- What audit and compliance information is available for workflow execution?

*(AI note: When answering questions about workflows, always clarify whether they're asking about session status (this table), workflow configuration (orchestration_nature), or individual workflow steps (orchestration_session_entry). Sessions are the "workflow instances" that coordinate everything else.)*