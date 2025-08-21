---
title: "UR Ingest Multi-Source Processing - Unified Content Discovery Across Platforms"
audience: ["Integration Specialist", "Data Engineer", "System Administrator", "AI Assistant"]
domain: ["Multi-Source Integration", "Content Discovery", "Platform Integration", "Data Processing"]
expertise_level: "Technical"
document_type: "integration_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW content is discovered and processed from different sources like files, email, and project management.
  When users ask about "file system ingestion", "email processing", "GitHub integration",
  or "multi-source content discovery", they're asking about multi-source processing.
ai_scope: |
  Covers filesystem, email (IMAP), and project lifecycle management (PLM) content sources.
  Does NOT cover session management or classification rules - see related documents.
related_docs: ["ur_ingest_session_management.md", "ur_ingest_content_classification.md"]
---

## Purpose

The UR Ingest multi-source processing system enables unified content discovery and intelligence extraction across diverse content platforms including file systems, email servers, and project management tools. This system provides comprehensive integration capabilities that transform scattered organizational content into centralized, searchable intelligence resources.

*(AI note: When users ask "how do I ingest content from different sources?" or "can Surveilr connect to my email/GitHub/file server?", they're asking about the multi-source processing capabilities that connect to various content platforms.)*

The system provides unified content processing, cross-platform integration, comprehensive metadata extraction, and intelligent content correlation, ensuring that organizational intelligence is captured regardless of where content originates or how it's structured.

*(AI note: This is about CONNECTING TO and PROCESSING content from specific sources like file systems, email servers, and project management platforms. It's the integration layer that handles platform-specific protocols and data formats.)*

## Core Multi-Source Concepts

### Content Source Architecture
**Unified approach to diverse content platforms**:
- **File System Sources** → Directory scanning with recursive discovery and path analysis
- **Email Sources** → IMAP connectivity with folder hierarchies and message processing
- **Project Management Sources** → API integration with GitHub, GitLab, JIRA, and similar platforms
- **Custom Sources** → Extensible framework for additional content platforms
- **Cross-Source Correlation** → Content relationship detection across platforms

### Content Processing Patterns
**Consistent processing across different source types**:
- **Discovery Phase** → Platform-specific content enumeration and cataloging
- **Extraction Phase** → Content retrieval with platform-appropriate protocols
- **Metadata Phase** → Source-specific and universal metadata extraction
- **Classification Phase** → Rule-based content categorization and processing decisions
- **Storage Phase** → Uniform resource creation with source attribution

*(AI note: When users ask about "how different sources are handled", explain that while each source type has specialized discovery methods, all content flows through the same classification and processing pipeline.)*

## File System Processing

### ur_ingest_session_fs_path - Scan Path Registry

**Purpose**: Defines the root paths or directories that will be scanned during filesystem ingestion sessions

```sql
CREATE TABLE "ur_ingest_session_fs_path" (
    "ur_ingest_session_fs_path_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "root_path" TEXT NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("ingest_session_id", "root_path", "created_at")
);
```

### ur_ingest_session_fs_path_entry - File Processing Records

**Purpose**: Detailed inventory of every file discovered during filesystem scans with complete processing status and diagnostics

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
    -- ... standard audit fields
    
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

## Email Processing (IMAP)

### ur_ingest_session_imap_account - Email Account Management

**Purpose**: Configuration and tracking for IMAP email account connections during ingestion sessions

```sql
CREATE TABLE "ur_ingest_session_imap_account" (
    "ur_ingest_session_imap_account_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "email" TEXT,
    "password" TEXT,
    "host" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("ingest_session_id", "email")
);
```

### ur_ingest_session_imap_acct_folder - Email Folder Discovery

**Purpose**: Tracks discovered email folders within IMAP accounts during ingestion

```sql
CREATE TABLE "ur_ingest_session_imap_acct_folder" (
    "ur_ingest_session_imap_acct_folder_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_account_id" VARCHAR NOT NULL,
    "folder_name" TEXT NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("ingest_account_id") REFERENCES "ur_ingest_session_imap_account"("ur_ingest_session_imap_account_id"),
    UNIQUE("ingest_account_id", "folder_name")
);
```

### ur_ingest_session_imap_acct_folder_message - Email Message Processing

**Purpose**: Individual email message discovery and processing tracking with complete metadata extraction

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
    -- ... standard audit fields
    
    FOREIGN KEY("ingest_imap_acct_folder_id") REFERENCES "ur_ingest_session_imap_acct_folder"("ur_ingest_session_imap_acct_folder_id"),
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id"),
    UNIQUE("ingest_imap_acct_folder_id", "message_id")
);
```

### ur_ingest_session_attachment - Email Attachment Processing

**Purpose**: Email attachment discovery, extraction, and processing into uniform resources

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
    -- ... standard audit fields
    
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id")
);
```

## Project Lifecycle Management (PLM) Processing

### ur_ingest_session_plm_account - PLM Organization Integration

**Purpose**: Configuration for integrating with project management platforms like GitHub, GitLab, JIRA, etc.

```sql
CREATE TABLE "ur_ingest_session_plm_account" (
    "ur_ingest_session_plm_account_id" VARCHAR PRIMARY KEY NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "provider" TEXT NOT NULL,
    "org_name" TEXT NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    UNIQUE("ingest_session_id", "org_name")
);
```

### ur_ingest_session_plm_acct_project - Project Discovery

**Purpose**: Tracks discovered projects within PLM organizations during ingestion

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
    -- ... standard audit fields
    
    FOREIGN KEY("ingest_account_id") REFERENCES "ur_ingest_session_plm_account"("ur_ingest_session_plm_account_id"),
    UNIQUE("ingest_account_id", "project_id")
);
```

### ur_ingest_session_plm_acct_project_issue - Issue and Task Processing

**Purpose**: Comprehensive tracking of issues, tasks, and tickets from project management systems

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
    -- ... standard audit fields
    
    FOREIGN KEY("ur_ingest_session_plm_acct_project_id") REFERENCES "ur_ingest_session_plm_acct_project"("ur_ingest_session_plm_acct_project_id"),
    UNIQUE("ur_ingest_session_plm_acct_project_id", "issue_id")
);
```

## Custom Task Processing

### ur_ingest_session_task - Custom Ingestion Tasks

**Purpose**: Support for custom ingestion workflows and executable content processing beyond standard file/email/PLM sources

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
    -- ... standard audit fields
    
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id")
);
```

## Common Query Patterns

### Multi-Source Content Analysis
```sql
-- Track content discovery across different source types
SELECT 
    'filesystem' as source_type,
    COUNT(DISTINCT uisfpe.ur_ingest_session_fs_path_entry_id) as items_discovered,
    COUNT(DISTINCT uisfpe.uniform_resource_id) as resources_created,
    AVG(CASE WHEN ur.size_bytes IS NOT NULL THEN ur.size_bytes ELSE 0 END) as avg_size_bytes,
    COUNT(CASE WHEN uisfpe.ur_status = 'SUCCESS' THEN 1 END) as successful_items
FROM ur_ingest_session_fs_path_entry uisfpe
LEFT JOIN uniform_resource ur ON uisfpe.uniform_resource_id = ur.uniform_resource_id
WHERE uisfpe.created_at >= datetime('now', '-30 days')

UNION ALL

SELECT 
    'email' as source_type,
    COUNT(DISTINCT uisiafm.ur_ingest_session_imap_acct_folder_message_id) as items_discovered,
    COUNT(DISTINCT uisiafm.uniform_resource_id) as resources_created,
    AVG(CASE WHEN ur.size_bytes IS NOT NULL THEN ur.size_bytes ELSE 0 END) as avg_size_bytes,
    COUNT(CASE WHEN json_extract(uisiafm.status, '$.processing') = 'success' THEN 1 END) as successful_items
FROM ur_ingest_session_imap_acct_folder_message uisiafm
LEFT JOIN uniform_resource ur ON uisiafm.uniform_resource_id = ur.uniform_resource_id
WHERE uisiafm.created_at >= datetime('now', '-30 days')

UNION ALL

SELECT 
    'plm_issues' as source_type,
    COUNT(DISTINCT uispapi.ur_ingest_session_plm_acct_project_issue_id) as items_discovered,
    0 as resources_created,
    AVG(LENGTH(uispapi.body)) as avg_size_bytes,
    COUNT(CASE WHEN uispapi.state != 'error' THEN 1 END) as successful_items
FROM ur_ingest_session_plm_acct_project_issue uispapi
WHERE uispapi.created_at >= datetime('now', '-30 days')

ORDER BY items_discovered DESC;
```

### File System Processing Analysis
```sql
-- Comprehensive filesystem ingestion analysis
SELECT 
    uisfp.root_path,
    COUNT(DISTINCT uisfpe.ur_ingest_session_fs_path_entry_id) as total_files,
    COUNT(CASE WHEN uisfpe.ur_status = 'SUCCESS' THEN 1 END) as successful_files,
    COUNT(CASE WHEN uisfpe.ur_status = 'FAILED' THEN 1 END) as failed_files,
    COUNT(CASE WHEN uisfpe.ur_status = 'SKIPPED' THEN 1 END) as skipped_files,
    ROUND(COUNT(CASE WHEN uisfpe.ur_status = 'SUCCESS' THEN 1 END) * 100.0 / COUNT(*), 2) as success_rate,
    GROUP_CONCAT(DISTINCT uisfpe.file_extn) as file_extensions,
    AVG(CASE WHEN ur.size_bytes IS NOT NULL THEN ur.size_bytes END) as avg_file_size
FROM ur_ingest_session_fs_path uisfp
JOIN ur_ingest_session_fs_path_entry uisfpe ON uisfp.ur_ingest_session_fs_path_id = uisfpe.ingest_fs_path_id
LEFT JOIN uniform_resource ur ON uisfpe.uniform_resource_id = ur.uniform_resource_id
WHERE uisfp.deleted_at IS NULL
    AND uisfpe.created_at >= datetime('now', '-30 days')
GROUP BY uisfp.ur_ingest_session_fs_path_id
ORDER BY total_files DESC;
```

### Email Intelligence Analysis
```sql
-- Comprehensive email ingestion analysis
SELECT 
    uisia.email,
    uisia.host,
    COUNT(DISTINCT uisiaf.ur_ingest_session_imap_acct_folder_id) as folder_count,
    COUNT(DISTINCT uisiafm.ur_ingest_session_imap_acct_folder_message_id) as total_messages,
    COUNT(CASE WHEN json_extract(uisiafm.status, '$.read_status') = 'unread' THEN 1 END) as unread_messages,
    COUNT(DISTINCT uisa.ur_ingest_session_attachment_id) as total_attachments,
    SUM(uisa.size_bytes) as total_attachment_size,
    MIN(uisiafm.email_date) as oldest_message,
    MAX(uisiafm.email_date) as newest_message,
    COUNT(DISTINCT DATE(uisiafm.email_date)) as active_days
FROM ur_ingest_session_imap_account uisia
LEFT JOIN ur_ingest_session_imap_acct_folder uisiaf ON uisia.ur_ingest_session_imap_account_id = uisiaf.ingest_account_id
LEFT JOIN ur_ingest_session_imap_acct_folder_message uisiafm ON uisiaf.ur_ingest_session_imap_acct_folder_id = uisiafm.ingest_imap_acct_folder_id
LEFT JOIN ur_ingest_session_attachment uisa ON uisiafm.uniform_resource_id = uisa.uniform_resource_id
WHERE uisia.deleted_at IS NULL
GROUP BY uisia.ur_ingest_session_imap_account_id
ORDER BY total_messages DESC;
```

### PLM Project Activity Analysis
```sql
-- Project management platform activity analysis
SELECT 
    uispaa.provider,
    uispaa.org_name,
    COUNT(DISTINCT uispap.ur_ingest_session_plm_acct_project_id) as project_count,
    COUNT(DISTINCT uispapi.ur_ingest_session_plm_acct_project_issue_id) as total_issues,
    COUNT(CASE WHEN uispapi.state = 'open' THEN 1 END) as open_issues,
    COUNT(CASE WHEN uispapi.state = 'closed' THEN 1 END) as closed_issues,
    AVG(LENGTH(uispapi.body)) as avg_issue_content_length,
    MIN(uispapi.issue_created_at) as oldest_issue,
    MAX(uispapi.issue_updated_at) as latest_activity,
    COUNT(CASE WHEN uispapi.issue_created_at >= datetime('now', '-30 days') THEN 1 END) as recent_issues
FROM ur_ingest_session_plm_account uispaa
LEFT JOIN ur_ingest_session_plm_acct_project uispap ON uispaa.ur_ingest_session_plm_account_id = uispap.ingest_account_id
LEFT JOIN ur_ingest_session_plm_acct_project_issue uispapi ON uispap.ur_ingest_session_plm_acct_project_id = uispapi.ur_ingest_session_plm_acct_project_id
WHERE uispaa.deleted_at IS NULL
GROUP BY uispaa.ur_ingest_session_plm_account_id
ORDER BY total_issues DESC;
```

## Source-Specific Configuration Examples

### File System Configuration
```json
{
  "filesystem_config": {
    "scan_parameters": {
      "recursive_scan": true,
      "max_depth": 10,
      "follow_symlinks": false,
      "include_hidden_files": false,
      "parallel_processing": true
    },
    "filtering_rules": {
      "max_file_size_mb": 100,
      "allowed_extensions": [".pdf", ".docx", ".txt", ".md", ".html", ".xml"],
      "excluded_directories": [
        "node_modules", ".git", ".svn", "__pycache__", 
        "tmp", "temp", "cache", "logs"
      ],
      "excluded_file_patterns": ["*.log", "*.tmp", "*~", ".DS_Store"]
    },
    "performance_tuning": {
      "batch_size": 100,
      "worker_threads": 4,
      "memory_limit_mb": 1024,
      "timeout_per_file_seconds": 30
    }
  }
}
```

### Email (IMAP) Configuration
```json
{
  "imap_config": {
    "connection_settings": {
      "port": 993,
      "use_ssl": true,
      "timeout_seconds": 30,
      "connection_pooling": true,
      "max_connections": 5
    },
    "authentication": {
      "auth_method": "oauth2",
      "token_refresh": true,
      "fallback_to_basic": false
    },
    "folder_processing": {
      "folder_filters": ["INBOX", "Sent", "Legal", "Compliance"],
      "exclude_folders": ["Trash", "Spam", "Drafts"],
      "recursive_subfolder_scan": true
    },
    "message_filtering": {
      "date_range_days": 90,
      "max_message_size_mb": 25,
      "include_attachments": true,
      "max_attachment_size_mb": 10,
      "content_type_filters": ["text", "application"]
    },
    "processing_options": {
      "extract_headers": true,
      "process_html_content": true,
      "extract_links": true,
      "content_deduplication": true
    }
  }
}
```

### PLM Integration Configuration
```json
{
  "plm_config": {
    "github_integration": {
      "api_version": "v4",
      "authentication": "personal_access_token",
      "rate_limiting": {
        "requests_per_hour": 5000,
        "concurrent_requests": 10,
        "retry_on_limit": true
      },
      "scope_filters": {
        "organization_repositories": true,
        "include_forks": false,
        "include_private": true,
        "repository_types": ["source", "documentation"]
      },
      "content_extraction": {
        "issues": true,
        "pull_requests": true,
        "wiki_pages": false,
        "release_notes": true,
        "commit_messages": false
      }
    },
    "jira_integration": {
      "api_version": "3",
      "authentication": "api_token",
      "project_filters": ["LEGAL", "COMP", "AUDIT"],
      "issue_types": ["Story", "Bug", "Task", "Epic"],
      "status_filters": ["Open", "In Progress", "Resolved"],
      "date_range_days": 365,
      "custom_fields": ["priority", "components", "labels"]
    }
  }
}
```

## Cross-Source Content Correlation

### Content Relationship Detection
```sql
-- Find content that appears across multiple sources
SELECT 
    ur.content_digest,
    ur.uri,
    ur.nature,
    ur.size_bytes,
    COUNT(DISTINCT 
        CASE WHEN uisfpe.ur_ingest_session_fs_path_entry_id IS NOT NULL THEN 'filesystem' END ||
        CASE WHEN uisiafm.ur_ingest_session_imap_acct_folder_message_id IS NOT NULL THEN 'email' END ||
        CASE WHEN uist.ur_ingest_session_task_id IS NOT NULL THEN 'custom' END
    ) as source_count,
    GROUP_CONCAT(DISTINCT 
        CASE WHEN uisfpe.file_path_abs IS NOT NULL THEN 'FS:' || uisfpe.file_path_abs END ||
        CASE WHEN uisiafm.subject IS NOT NULL THEN 'EMAIL:' || uisiafm.subject END
    ) as source_locations,
    MIN(ur.created_at) as first_discovered,
    MAX(ur.created_at) as last_discovered
FROM uniform_resource ur
LEFT JOIN ur_ingest_session_fs_path_entry uisfpe ON ur.uniform_resource_id = uisfpe.uniform_resource_id
LEFT JOIN ur_ingest_session_imap_acct_folder_message uisiafm ON ur.uniform_resource_id = uisiafm.uniform_resource_id
LEFT JOIN ur_ingest_session_task uist ON ur.uniform_resource_id = uist.uniform_resource_id
WHERE ur.content_digest IS NOT NULL
GROUP BY ur.content_digest
HAVING source_count > 1
ORDER BY source_count DESC, ur.size_bytes DESC;
```

### Source Integration Analysis
```sql
-- Analyze integration effectiveness across source types
SELECT 
    uis.ur_ingest_session_id,
    COUNT(DISTINCT uisfpe.ur_ingest_session_fs_path_entry_id) as filesystem_items,
    COUNT(DISTINCT uisiafm.ur_ingest_session_imap_acct_folder_message_id) as email_items,
    COUNT(DISTINCT uispapi.ur_ingest_session_plm_acct_project_issue_id) as plm_items,
    COUNT(DISTINCT uist.ur_ingest_session_task_id) as custom_items,
    COUNT(DISTINCT ur.uniform_resource_id) as total_resources_created,
    ROUND(
        COUNT(DISTINCT ur.uniform_resource_id) * 100.0 / 
        (COUNT(DISTINCT uisfpe.ur_ingest_session_fs_path_entry_id) + 
         COUNT(DISTINCT uisiafm.ur_ingest_session_imap_acct_folder_message_id) + 
         COUNT(DISTINCT uispapi.ur_ingest_session_plm_acct_project_issue_id) + 
         COUNT(DISTINCT uist.ur_ingest_session_task_id)), 
        2
    ) as overall_success_rate
FROM ur_ingest_session uis
LEFT JOIN ur_ingest_session_fs_path_entry uisfpe ON uis.ur_ingest_session_id = uisfpe.ingest_session_id
LEFT JOIN ur_ingest_session_imap_acct_folder_message uisiafm ON uis.ur_ingest_session_id = uisiafm.ur_ingest_session_imap_acct_folder_message_id
LEFT JOIN ur_ingest_session_plm_acct_project_issue uispapi ON uis.ur_ingest_session_id = uispapi.ur_ingest_session_plm_acct_project_issue_id
LEFT JOIN ur_ingest_session_task uist ON uis.ur_ingest_session_id = uist.ingest_session_id
LEFT JOIN uniform_resource ur ON ur.ingest_session_id = uis.ur_ingest_session_id
WHERE uis.ingest_finished_at IS NOT NULL
    AND uis.created_at >= datetime('now', '-30 days')
GROUP BY uis.ur_ingest_session_id
ORDER BY total_resources_created DESC;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Multi-source processing performance indexes
-- File system indexes
CREATE INDEX IF NOT EXISTS idx_fs_path_entry_session_path ON ur_ingest_session_fs_path_entry(ingest_session_id, file_path_abs);
CREATE INDEX IF NOT EXISTS idx_fs_path_entry_extension ON ur_ingest_session_fs_path_entry(file_extn);
CREATE INDEX IF NOT EXISTS idx_fs_path_entry_status ON ur_ingest_session_fs_path_entry(ur_status);

-- Email indexes
CREATE INDEX IF NOT EXISTS idx_imap_message_date ON ur_ingest_session_imap_acct_folder_message(email_date);
CREATE INDEX IF NOT EXISTS idx_imap_message_subject ON ur_ingest_session_imap_acct_folder_message(subject);
CREATE INDEX IF NOT EXISTS idx_attachment_size ON ur_ingest_session_attachment(size_bytes);

-- PLM indexes
CREATE INDEX IF NOT EXISTS idx_plm_issue_state ON ur_ingest_session_plm_acct_project_issue(state);
CREATE INDEX IF NOT EXISTS idx_plm_issue_created ON ur_ingest_session_plm_acct_project_issue(issue_created_at);
CREATE INDEX IF NOT EXISTS idx_plm_project_provider ON ur_ingest_session_plm_account(provider);
```

## AI Questions This Document Should Answer

### Multi-Source Integration
- How do I connect Surveilr to different content sources like file systems, email, and GitHub?
- What source types are supported and how do I configure them?
- How does content processing work across different platforms?
- What happens when the same content exists in multiple sources?

### File System Processing
- How do I set up file system scanning for content discovery?
- What file types and directory structures are supported?
- How do I handle large directory trees and performance optimization?
- What diagnostic information is available for file processing issues?

### Email Integration
- How do I connect to IMAP email servers for content ingestion?
- What email content (messages, attachments, folders) can be processed?
- How are email security and authentication handled?
- What metadata is extracted from email messages and attachments?

### Project Management Integration
- What project management platforms can Surveilr integrate with?
- How do I connect to GitHub, GitLab, JIRA, and similar systems?
- What project content (issues, repositories, wiki) can be ingested?
- How are API rate limits and authentication managed?

### Cross-Source Analytics
- How do I analyze content discovery across multiple source types?
- What correlation capabilities exist for content from different sources?
- How do I identify duplicate content across platforms?
- What reporting and analytics are available for multi-source ingestion?

*(AI note: When answering questions about multi-source processing, emphasize the unified approach that allows different content sources to flow through the same classification and processing pipeline while respecting source-specific protocols and formats.)*