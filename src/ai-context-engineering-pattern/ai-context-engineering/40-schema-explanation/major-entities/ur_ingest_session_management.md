---
title: "UR Ingest Session Management - Content Discovery Mission Control"
audience: ["Data Engineer", "DevOps Engineer", "Content Manager", "AI Assistant"]
domain: ["Data Ingestion", "Session Management", "Content Discovery", "Process Orchestration"]
expertise_level: "Technical"
document_type: "process_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW content discovery and ingestion operations are coordinated and managed.
  When users ask about "ingestion sessions", "content discovery operations", "ingestion tracking",
  or "how content processing is managed", they're asking about session management.
ai_scope: |
  Covers ingestion session lifecycle, coordination, and operational management.
  Does NOT cover content classification rules or multi-source processing - see related documents.
related_docs: ["ur_ingest_content_classification.md", "ur_ingest_multi_source_processing.md"]
---

## Purpose

The UR Ingest session management system provides comprehensive coordination and lifecycle management for content discovery operations, enabling systematic tracking, monitoring, and optimization of complex multi-source ingestion workflows. This system ensures that all content acquisition activities are properly orchestrated, audited, and optimized across diverse content sources.

*(AI note: When users ask "how do I track my content ingestion?" or "what's the status of content discovery?", they're asking about the session management system that coordinates all ingestion activities.)*

The system provides session lifecycle management, performance monitoring, agent coordination, and comprehensive audit trails, ensuring that content discovery operations are reliable, traceable, and optimized for organizational intelligence requirements.

*(AI note: This is about MANAGING and COORDINATING ingestion operations, not about the specific rules or content sources being processed. It's the orchestration layer.)*

## Core Session Management Concepts

### Ingestion Mission Lifecycle
**Ingestion sessions follow a structured operational flow**:
- **Initiation** → Session created with device, behavior, and agent configuration
- **Discovery** → Content sources scanned and items catalogued for processing
- **Classification** → Content items matched against processing rules and flags
- **Processing** → Content transformed according to classification results
- **Completion** → Session finalized with comprehensive performance metrics
- **Analysis** → Results analyzed for optimization and intelligence extraction

### Session Coordination Architecture
**Central coordination enables complex workflows**:
- **Device Attribution** - Sessions linked to specific devices for distributed processing
- **Behavior Configuration** - Flexible processing parameters and rule sets
- **Agent Management** - Tool versioning and capability tracking
- **Performance Monitoring** - Real-time and historical processing analytics
- **Audit Compliance** - Complete operational trails for governance requirements

*(AI note: When users ask about "session coordination", explain how this system orchestrates all the moving parts of content discovery and ensures nothing is lost or duplicated.)*

## Schema Tables

### ur_ingest_session - Mission Control Center

**Purpose**: The central command center for content discovery operations where complex ingestion workflows are initiated, tracked, and completed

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
    -- ... standard audit fields
    
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    FOREIGN KEY("behavior_id") REFERENCES "behavior"("behavior_id"),
    UNIQUE("device_id", "created_at")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `ur_ingest_session_id` | VARCHAR | Unique identifier for ingestion mission | Primary key for tracking all session activities |
| `device_id` | VARCHAR | Device coordinating this ingestion operation | Shows WHERE content discovery is running |
| `behavior_id` | VARCHAR | Links to behavioral configuration for processing | Defines HOW content should be processed |
| `behavior_json` | TEXT | JSON override configuration for this session | Session-specific processing parameters |
| `ingest_started_at` | TIMESTAMPTZ | When content discovery mission began | Start time for performance tracking |
| `ingest_finished_at` | TIMESTAMPTZ | When content discovery mission completed | End time - NULL means still running |
| `session_agent` | TEXT | JSON metadata about ingestion tool/version | Agent attribution and capability tracking |
| `elaboration` | TEXT | JSON session context and configuration | Additional session-specific metadata |

## Session Status Determination

### Status Logic
```sql
-- Determine session operational status
CASE 
    WHEN ingest_finished_at IS NOT NULL THEN 'COMPLETED'
    WHEN ingest_started_at IS NOT NULL THEN 'RUNNING'
    ELSE 'PENDING'
END as session_status
```

### Duration Calculation
```sql
-- Calculate session execution time
CASE 
    WHEN ingest_finished_at IS NOT NULL AND ingest_started_at IS NOT NULL 
    THEN ROUND((julianday(ingest_finished_at) - julianday(ingest_started_at)) * 24 * 60, 2)
    ELSE NULL
END as duration_minutes
```

*(AI note: When users ask "how long did my ingestion take?", use this duration calculation. Only completed sessions have meaningful duration values.)*

## Common Query Patterns

### Session Performance Dashboard
```sql
-- Comprehensive session performance monitoring
SELECT 
    uis.ur_ingest_session_id,
    d.name as device_name,
    uis.ingest_started_at,
    uis.ingest_finished_at,
    CASE 
        WHEN uis.ingest_finished_at IS NOT NULL THEN 'COMPLETED'
        WHEN uis.ingest_started_at IS NOT NULL THEN 'RUNNING'
        ELSE 'PENDING'
    END as status,
    CASE 
        WHEN uis.ingest_finished_at IS NOT NULL 
        THEN ROUND((julianday(uis.ingest_finished_at) - julianday(uis.ingest_started_at)) * 24 * 60, 2)
        ELSE NULL
    END as duration_minutes,
    json_extract(uis.session_agent, '$.name') as agent_name,
    json_extract(uis.session_agent, '$.version') as agent_version,
    b.name as behavior_configuration
FROM ur_ingest_session uis
JOIN device d ON uis.device_id = d.device_id
LEFT JOIN behavior b ON uis.behavior_id = b.behavior_id
WHERE uis.deleted_at IS NULL
ORDER BY uis.ingest_started_at DESC;
```

### Active Session Monitoring
```sql
-- Monitor currently running ingestion sessions
SELECT 
    uis.ur_ingest_session_id,
    d.name as device_name,
    uis.ingest_started_at,
    ROUND((julianday('now') - julianday(uis.ingest_started_at)) * 24 * 60, 2) as minutes_running,
    json_extract(uis.session_agent, '$.name') as agent_name,
    json_extract(uis.elaboration, '$.estimated_completion_time') as estimated_completion,
    json_extract(uis.elaboration, '$.progress.percentage_complete') as progress_percent
FROM ur_ingest_session uis
JOIN device d ON uis.device_id = d.device_id
WHERE uis.ingest_finished_at IS NULL
    AND uis.ingest_started_at IS NOT NULL
    AND uis.deleted_at IS NULL
ORDER BY uis.ingest_started_at;
```

### Session Performance Analysis
```sql
-- Analyze session performance patterns and trends
SELECT 
    d.name as device_name,
    json_extract(uis.session_agent, '$.name') as agent_name,
    COUNT(*) as total_sessions,
    COUNT(CASE WHEN uis.ingest_finished_at IS NOT NULL THEN 1 END) as completed_sessions,
    ROUND(COUNT(CASE WHEN uis.ingest_finished_at IS NOT NULL THEN 1 END) * 100.0 / COUNT(*), 2) as completion_rate,
    AVG(
        CASE WHEN uis.ingest_finished_at IS NOT NULL 
        THEN (julianday(uis.ingest_finished_at) - julianday(uis.ingest_started_at)) * 24 * 60
        END
    ) as avg_duration_minutes,
    MIN(uis.ingest_started_at) as first_session,
    MAX(uis.ingest_started_at) as latest_session
FROM ur_ingest_session uis
JOIN device d ON uis.device_id = d.device_id
WHERE uis.ingest_started_at >= datetime('now', '-30 days')
    AND uis.deleted_at IS NULL
GROUP BY d.device_id, json_extract(uis.session_agent, '$.name')
ORDER BY total_sessions DESC;
```

### Agent Version Distribution
```sql
-- Track ingestion agent versions and capabilities
SELECT 
    json_extract(uis.session_agent, '$.name') as agent_name,
    json_extract(uis.session_agent, '$.version') as agent_version,
    json_extract(uis.session_agent, '$.capabilities') as agent_capabilities,
    COUNT(*) as session_count,
    COUNT(CASE WHEN uis.ingest_finished_at IS NOT NULL THEN 1 END) as successful_sessions,
    AVG(
        CASE WHEN uis.ingest_finished_at IS NOT NULL 
        THEN (julianday(uis.ingest_finished_at) - julianday(uis.ingest_started_at)) * 24 * 60
        END
    ) as avg_performance_minutes,
    MIN(uis.ingest_started_at) as first_usage,
    MAX(uis.ingest_started_at) as latest_usage
FROM ur_ingest_session uis
WHERE uis.deleted_at IS NULL
    AND uis.ingest_started_at >= datetime('now', '-90 days')
GROUP BY agent_name, agent_version
ORDER BY session_count DESC;
```

## Session Configuration Examples

### Basic Session Configuration
```json
{
  "session_configuration": {
    "max_processing_time_minutes": 120,
    "parallel_workers": 4,
    "batch_size": 100,
    "retry_attempts": 3,
    "timeout_per_item_seconds": 300
  },
  "content_discovery": {
    "max_file_size_mb": 100,
    "allowed_extensions": [".pdf", ".docx", ".txt", ".md", ".html"],
    "excluded_paths": ["/tmp", "/cache", "node_modules", ".git"],
    "depth_limit": 10,
    "follow_symlinks": false
  },
  "processing_options": {
    "enable_content_extraction": true,
    "enable_metadata_extraction": true,
    "enable_transformation": true,
    "quality_threshold": 0.8,
    "content_deduplication": true
  },
  "quality_controls": {
    "virus_scanning": true,
    "content_validation": true,
    "integrity_verification": true,
    "malware_detection": true
  }
}
```

### Enterprise Session Configuration
```json
{
  "organizational_context": {
    "business_unit": "Legal Department",
    "cost_center": "CC-LEGAL-001",
    "responsible_party": "PERSON-LEGAL-ADMIN-001",
    "project_code": "PROJ-COMPLIANCE-2024",
    "compliance_framework": "SOX"
  },
  "session_parameters": {
    "session_type": "compliance_audit",
    "urgency_level": "high",
    "business_criticality": "mission_critical",
    "data_sensitivity": "highly_confidential",
    "geographic_scope": "global"
  },
  "processing_constraints": {
    "business_hours_only": false,
    "resource_usage_limit": "medium",
    "network_bandwidth_limit": "75%",
    "storage_budget_gb": 1000,
    "processing_deadline": "2024-02-01T00:00:00Z"
  },
  "compliance_requirements": {
    "audit_logging": "comprehensive",
    "data_retention_years": 7,
    "encryption_at_rest": true,
    "encryption_in_transit": true,
    "access_controls": ["legal-team", "compliance-officers"],
    "privacy_protection": "gdpr_compliant"
  }
}
```

### Multi-Source Session Configuration
```json
{
  "source_configuration": {
    "filesystem_sources": {
      "enabled": true,
      "root_paths": ["/legal-docs", "/contracts", "/policies"],
      "recursive_scan": true,
      "include_hidden_files": false
    },
    "email_sources": {
      "enabled": true,
      "imap_accounts": ["legal@company.com", "compliance@company.com"],
      "folder_filters": ["INBOX", "Legal", "Compliance"],
      "date_range_days": 90
    },
    "plm_sources": {
      "enabled": true,
      "providers": ["github", "jira"],
      "organizations": ["company-legal", "compliance-team"],
      "project_filters": ["legal-*", "compliance-*"]
    }
  },
  "integration_settings": {
    "cross_source_deduplication": true,
    "content_correlation": true,
    "metadata_consolidation": true,
    "relationship_detection": true
  },
  "performance_optimization": {
    "source_prioritization": ["filesystem", "email", "plm"],
    "parallel_source_processing": true,
    "adaptive_throttling": true,
    "resource_monitoring": true
  }
}
```

## Session Agent Examples

### Standard File System Agent
```json
{
  "name": "surveilr-ingest-fs",
  "version": "2.1.0",
  "capabilities": [
    "filesystem_scanning",
    "content_extraction",
    "metadata_analysis",
    "content_transformation"
  ],
  "runtime_environment": {
    "platform": "linux",
    "python_version": "3.11.2",
    "dependencies": [
      "markitdown==1.2.0",
      "pypdf==3.0.0",
      "python-magic==0.4.27"
    ]
  },
  "configuration": {
    "max_concurrent_files": 10,
    "memory_limit_mb": 2048,
    "temp_directory": "/tmp/surveilr-ingest",
    "log_level": "INFO"
  }
}
```

### Multi-Source Integration Agent
```json
{
  "name": "surveilr-ingest-multi",
  "version": "2.1.0",
  "capabilities": [
    "filesystem_scanning",
    "imap_email_processing",
    "plm_integration",
    "content_correlation",
    "cross_source_deduplication"
  ],
  "runtime_environment": {
    "platform": "docker",
    "image": "surveilr/ingest-multi:2.1.0",
    "resource_limits": {
      "cpu_cores": 4,
      "memory_gb": 8,
      "storage_gb": 100
    }
  },
  "integration_modules": {
    "email_module": {
      "version": "1.5.0",
      "protocols": ["imap", "pop3"],
      "authentication": ["oauth2", "basic"]
    },
    "plm_module": {
      "version": "1.3.0",
      "providers": ["github", "gitlab", "jira", "azure-devops"],
      "api_versions": ["v4", "v3"]
    }
  }
}
```

## Session Management Operations

### Create New Session
```sql
-- Initialize new ingestion session
INSERT INTO ur_ingest_session (
    ur_ingest_session_id,
    device_id,
    behavior_id,
    behavior_json,
    ingest_started_at,
    session_agent,
    elaboration,
    created_by
) VALUES (
    'INGEST-SESSION-LEGAL-001',
    'DEVICE-LEGAL-SERVER-001',
    'BEHAVIOR-LEGAL-COMPLIANCE',
    '{
        "session_configuration": {
            "max_processing_time_minutes": 180,
            "parallel_workers": 6,
            "retry_attempts": 3
        },
        "content_discovery": {
            "max_file_size_mb": 200,
            "allowed_extensions": [".pdf", ".docx", ".txt", ".msg"]
        }
    }',
    CURRENT_TIMESTAMP,
    '{
        "name": "surveilr-ingest-legal",
        "version": "2.1.0",
        "capabilities": ["legal_document_processing", "compliance_analysis"]
    }',
    '{
        "organizational_context": {
            "business_unit": "Legal Department",
            "project_code": "PROJ-AUDIT-2024",
            "compliance_framework": "SOX"
        }
    }',
    'legal-administrator'
);
```

### Update Session Progress
```sql
-- Update session with progress information
UPDATE ur_ingest_session 
SET elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.progress.percentage_complete', 65,
        '$.progress.items_processed', 1500,
        '$.progress.items_remaining', 850,
        '$.progress.estimated_completion_time', datetime('now', '+30 minutes'),
        '$.performance.current_throughput_per_minute', 45
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'ingest-agent'
WHERE ur_ingest_session_id = 'INGEST-SESSION-LEGAL-001'
    AND deleted_at IS NULL;
```

### Complete Session
```sql
-- Mark session as completed with final metrics
UPDATE ur_ingest_session 
SET ingest_finished_at = CURRENT_TIMESTAMP,
    elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.completion_status.items_discovered', 2350,
        '$.completion_status.items_processed', 2280,
        '$.completion_status.items_skipped', 45,
        '$.completion_status.items_failed', 25,
        '$.completion_status.success_rate', 97.0,
        '$.performance_metrics.total_processing_time_minutes', 145,
        '$.performance_metrics.avg_throughput_per_minute', 16.1,
        '$.resource_usage.peak_memory_mb', 1850,
        '$.resource_usage.total_storage_mb', 5400
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'ingest-agent'
WHERE ur_ingest_session_id = 'INGEST-SESSION-LEGAL-001'
    AND deleted_at IS NULL;
```

## Session Analytics and Reporting

### Session Success Rate Analysis
```sql
-- Calculate session success rates across different configurations
SELECT 
    json_extract(uis.session_agent, '$.name') as agent_name,
    b.name as behavior_configuration,
    COUNT(*) as total_sessions,
    COUNT(CASE WHEN uis.ingest_finished_at IS NOT NULL THEN 1 END) as completed_sessions,
    ROUND(COUNT(CASE WHEN uis.ingest_finished_at IS NOT NULL THEN 1 END) * 100.0 / COUNT(*), 2) as completion_rate,
    AVG(CAST(json_extract(uis.elaboration, '$.completion_status.success_rate') AS REAL)) as avg_success_rate,
    AVG(
        CASE WHEN uis.ingest_finished_at IS NOT NULL 
        THEN (julianday(uis.ingest_finished_at) - julianday(uis.ingest_started_at)) * 24 * 60
        END
    ) as avg_duration_minutes
FROM ur_ingest_session uis
LEFT JOIN behavior b ON uis.behavior_id = b.behavior_id
WHERE uis.ingest_started_at >= datetime('now', '-60 days')
    AND uis.deleted_at IS NULL
GROUP BY agent_name, behavior_configuration
ORDER BY total_sessions DESC;
```

### Resource Utilization Trends
```sql
-- Analyze resource usage patterns across sessions
SELECT 
    DATE(uis.ingest_started_at) as session_date,
    COUNT(*) as sessions_per_day,
    AVG(CAST(json_extract(uis.elaboration, '$.resource_usage.peak_memory_mb') AS REAL)) as avg_memory_usage_mb,
    AVG(CAST(json_extract(uis.elaboration, '$.resource_usage.total_storage_mb') AS REAL)) as avg_storage_usage_mb,
    AVG(CAST(json_extract(uis.elaboration, '$.performance_metrics.avg_throughput_per_minute') AS REAL)) as avg_throughput,
    SUM(CAST(json_extract(uis.elaboration, '$.completion_status.items_processed') AS INTEGER)) as total_items_processed
FROM ur_ingest_session uis
WHERE uis.ingest_finished_at IS NOT NULL
    AND uis.ingest_started_at >= datetime('now', '-30 days')
    AND uis.deleted_at IS NULL
GROUP BY DATE(uis.ingest_started_at)
ORDER BY session_date DESC;
```

### Device Performance Comparison
```sql
-- Compare ingestion performance across different devices
SELECT 
    d.name as device_name,
    d.device_type,
    COUNT(*) as total_sessions,
    AVG(
        CASE WHEN uis.ingest_finished_at IS NOT NULL 
        THEN (julianday(uis.ingest_finished_at) - julianday(uis.ingest_started_at)) * 24 * 60
        END
    ) as avg_duration_minutes,
    AVG(CAST(json_extract(uis.elaboration, '$.performance_metrics.avg_throughput_per_minute') AS REAL)) as avg_throughput,
    AVG(CAST(json_extract(uis.elaboration, '$.completion_status.success_rate') AS REAL)) as avg_success_rate,
    MAX(uis.ingest_started_at) as latest_session
FROM ur_ingest_session uis
JOIN device d ON uis.device_id = d.device_id
WHERE uis.ingest_started_at >= datetime('now', '-30 days')
    AND uis.deleted_at IS NULL
GROUP BY d.device_id
ORDER BY avg_throughput DESC;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Session management performance indexes
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_device_started ON ur_ingest_session(device_id, ingest_started_at);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_finished ON ur_ingest_session(ingest_finished_at);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_agent ON ur_ingest_session(session_agent);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_behavior ON ur_ingest_session(behavior_id);
CREATE INDEX IF NOT EXISTS idx_ur_ingest_session_status ON ur_ingest_session(ingest_started_at, ingest_finished_at);
```

## AI Questions This Document Should Answer

### Session Management Basics
- How do I create and configure a new content ingestion session?
- What happens during the lifecycle of an ingestion session?
- How do I monitor the progress and status of running sessions?
- What session configuration options are available for different use cases?

### Performance Monitoring
- How do I track the performance of ingestion sessions?
- What metrics are available for analyzing session efficiency?
- How do I identify bottlenecks and optimization opportunities?
- What historical analysis capabilities exist for session performance?

### Agent Coordination
- How are ingestion agents managed and tracked?
- What capabilities and versions are available for different agents?
- How do I configure agent behavior for specific requirements?
- What happens when agents fail or encounter errors?

### Operational Management
- How do I troubleshoot failed or slow ingestion sessions?
- What diagnostic information is available for session analysis?
- How do I optimize resource usage across multiple sessions?
- What automation capabilities exist for session management?

### Integration and Compliance
- How do sessions integrate with device and behavior management?
- What audit and compliance capabilities exist for session tracking?
- How do I ensure data security and privacy during ingestion?
- What reporting capabilities exist for operational governance?

*(AI note: When answering questions about session management, emphasize the central coordination role and how sessions orchestrate all aspects of content discovery. Always connect session status back to the specific ingestion operations being performed.)*