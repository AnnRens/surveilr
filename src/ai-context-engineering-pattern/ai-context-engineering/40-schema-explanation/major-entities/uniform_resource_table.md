---
title: "Schema: uniform_resource Table - Central Content Registry"
audience: ["Data Engineer", "Software Engineer", "Backend Developer", "AI Assistant"]
domain: ["Database", "Content Management", "Evidence Management"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This is Surveilr's master content catalog. When users ask about "files", "content", 
  "documents", or "data storage", they're asking about uniform_resource. Always emphasize 
  that this table is the central registry for ALL content types, not just files.
ai_scope: |
  Covers the core uniform_resource table structure, fields, and basic relationships. 
  Does NOT cover transforms, graphs, or processing pipelines - see related documents.
related_tables: ["device", "ur_ingest_session", "uniform_resource_transform", "uniform_resource_edge"]
---

## Purpose

The `uniform_resource` table is Surveilr's central content registry where every piece of discovered content is cataloged with complete metadata and processing history. This table serves as the master inventory for all digital artifacts including files, emails, documents, tickets, logs, and any other content that enters the Surveilr system.

*(AI note: When users ask about "files" or "content" in Surveilr, they're referring to uniform_resource entries. Always clarify that this table is the central registry for ALL content types, not just files.)*

Every uniform resource represents a single piece of content that has been discovered, processed, and made available for querying and analysis through Surveilr's intelligence engine.

*(AI note: For compliance questions, emphasize the audit trail capabilities via device_id, ingest_session_id, and content_digest fields.)*

## Table Schema

```sql
CREATE TABLE "uniform_resource" (
    "uniform_resource_id" VARCHAR PRIMARY KEY NOT NULL,
    "device_id" VARCHAR NOT NULL,
    "ingest_session_id" VARCHAR NOT NULL,
    "ingest_fs_path_id" VARCHAR,
    "ingest_session_imap_acct_folder_message" VARCHAR,
    "ingest_issue_acct_project_id" VARCHAR,
    "uri" TEXT NOT NULL,
    "content_digest" TEXT NOT NULL,
    "content" BLOB,
    "nature" TEXT,
    "size_bytes" INTEGER,
    "last_modified_at" TIMESTAMPTZ,
    "content_fm_body_attrs" TEXT CHECK(json_valid(content_fm_body_attrs) OR content_fm_body_attrs IS NULL),
    "frontmatter" TEXT CHECK(json_valid(frontmatter) OR frontmatter IS NULL),
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    FOREIGN KEY("ingest_session_id") REFERENCES "ur_ingest_session"("ur_ingest_session_id"),
    FOREIGN KEY("ingest_fs_path_id") REFERENCES "ur_ingest_session_fs_path"("ur_ingest_session_fs_path_id"),
    FOREIGN KEY("ingest_session_imap_acct_folder_message") REFERENCES "ur_ingest_session_imap_acct_folder_message"("ur_ingest_session_imap_acct_folder_message_id"),
    FOREIGN KEY("ingest_issue_acct_project_id") REFERENCES "ur_ingest_session_plm_acct_project"("ur_ingest_session_plm_acct_project_id"),
    
    UNIQUE("device_id", "content_digest", "uri", "size_bytes")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `uniform_resource_id` | VARCHAR | Primary key. Unique identifier for each resource. | Use this for all joins and references |
| `device_id` | VARCHAR | Foreign key to the device that discovered this content | Answers "which device found this content?" |
| `ingest_session_id` | VARCHAR | ID of the ingestion session when content was discovered | Answers "when was this content discovered?" |
| `ingest_fs_path_id` | VARCHAR | Link to filesystem path (if file-based content) | Null for non-file content (emails, APIs) |
| `ingest_session_imap_acct_folder_message` | VARCHAR | Link to email message (if email content) | Null for non-email content |
| `ingest_issue_acct_project_id` | VARCHAR | Link to project management issue (if PLM content) | Null for non-PLM content |
| `uri` | TEXT | Canonical identifier for the resource location | The "address" or "path" to the content |
| `content_digest` | TEXT | SHA-256 hash of the content for deduplication | Used to identify identical content across locations |
| `content` | BLOB | The actual content (text or binary) | NULL means content is referenced, not stored |
| `nature` | TEXT | Content type indicator (file extension, mime type) | Determines processing and display behavior |
| `size_bytes` | INTEGER | Size of the content in bytes | Used for storage analysis and filtering |
| `last_modified_at` | TIMESTAMPTZ | Original content's last modification time | From source system, not Surveilr processing time |
| `frontmatter` | TEXT | JSON metadata extracted from content headers | Structured metadata from documents |
| `elaboration` | TEXT | JSON additional processing context and metadata | Processing details, quality scores, etc. |
| `created_at` | TIMESTAMPTZ | When this record was created in Surveilr | Surveilr processing timestamp |
| `activity_log` | TEXT | Log of actions performed on this resource | Audit trail for processing history |

*(AI note: When users ask about file sizes, use size_bytes. When they ask about when content was "added" to Surveilr, use created_at. When they ask about original file dates, use last_modified_at.)*

## Table Relationships (AI Reference)

**uniform_resource** serves as the central hub with these key connections:

### Parent Tables (What Created This Content)
- **`device`** (via device_id) - **WHO** discovered/collected this content
- **`ur_ingest_session`** (via ingest_session_id) - **WHEN** this was collected (session context)
- **`ur_ingest_session_fs_path`** (via ingest_fs_path_id) - **WHERE** in filesystem (if file-based)
- **`ur_ingest_session_imap_acct_folder_message`** (via ingest_session_imap_acct_folder_message) - **WHERE** in email system (if email-based)
- **`ur_ingest_session_plm_acct_project`** (via ingest_issue_acct_project_id) - **WHERE** in project management (if PLM-based)

### Child Tables (What Was Built From This Content)
- **`uniform_resource_transform`** (1:many) - Processed extracts and transformations from this content
- **`uniform_resource_edge`** (1:many) - Graph relationships linking this content to organizational structures

*(AI note: When explaining data flow, always mention this is a hub-and-spoke model with uniform_resource at the center. Content flows IN from various sources and flows OUT to transforms and graphs.)*

## Content Storage Decision Logic (AI Guide)

### Binary Content Storage
**When content has nature in ['pdf', 'docx', 'pptx', 'xlsx', 'zip', 'exe', 'jpg', 'png']**:
- Store as BLOB in `uniform_resource.content`
- Check for transform capability via processing tools
- If transformable → create new uniform_resource record with transformed content
- If not transformable → preserve BLOB for future processing capabilities

### Text Content Storage  
**When content has nature in ['md', 'txt', 'json', 'py', 'sql', 'html', 'csv', 'xml']**:
- Store as TEXT in `uniform_resource.content`
- Content is immediately searchable via SQL LIKE and full-text search
- Apply structured transforms for enhanced querying

### Email Content Storage
**When content has nature='email' or source is IMAP**:
- Store email body as TEXT in `uniform_resource.content`
- Email headers and metadata stored in `frontmatter` as JSON
- Email attachments become separate uniform_resource records

*(AI note: Users asking "why can't I search my PDF content?" need to understand that binary content requires transformation to text format for full-text search capabilities.)*

## Common Query Patterns

### Basic Content Discovery
```sql
-- Find all content from a specific device
SELECT uri, nature, size_bytes, created_at 
FROM uniform_resource 
WHERE device_id = ?
ORDER BY created_at DESC;
```

### Content by Type
```sql
-- Find all documents of a specific type
SELECT uri, size_bytes, last_modified_at, created_at
FROM uniform_resource 
WHERE nature = 'pdf'
ORDER BY size_bytes DESC;
```

### Deduplication Analysis
```sql
-- Find duplicate content across different locations
SELECT 
    content_digest,
    COUNT(*) as duplicate_count,
    GROUP_CONCAT(uri, ' | ') as all_locations,
    MIN(size_bytes) as size_bytes
FROM uniform_resource
GROUP BY content_digest
HAVING COUNT(*) > 1
ORDER BY duplicate_count DESC;
```

### Recent Content Activity
```sql
-- Find recently discovered content
SELECT 
    uri,
    nature,
    size_bytes,
    created_at as discovered_at,
    last_modified_at as original_modified_at
FROM uniform_resource
WHERE created_at >= datetime('now', '-7 days')
ORDER BY created_at DESC
LIMIT 50;
```

*(AI note: When users ask for "recent files" or "new content", use the created_at field which represents when Surveilr discovered the content, not when the original file was modified.)*

## Content Evolution Example

**Same content can exist with different natures as it's processed**:

```sql
-- Original PDF document discovered
INSERT INTO uniform_resource (uri, nature, content, content_digest)
VALUES ('/legal/contract.pdf', 'pdf', [binary-data], 'hash-abc123');

-- Same document after markdown transformation (new record)
INSERT INTO uniform_resource (uri, nature, content, content_digest) 
VALUES ('/legal/contract.pdf', 'md', [markdown-text], 'hash-def456');

-- Query to see content evolution
SELECT uri, nature, content_digest, created_at 
FROM uniform_resource 
WHERE uri LIKE '%contract.pdf%'
ORDER BY created_at;
```

*(AI note: Emphasize that content evolution creates NEW records rather than updating existing ones. This preserves the complete processing history and enables rollback capabilities.)*

## Performance Optimization

### Recommended Indexes
```sql
-- Core performance indexes for uniform_resource
CREATE INDEX IF NOT EXISTS idx_ur_nature ON uniform_resource(nature);
CREATE INDEX IF NOT EXISTS idx_ur_created_at ON uniform_resource(created_at);
CREATE INDEX IF NOT EXISTS idx_ur_content_digest ON uniform_resource(content_digest);
CREATE INDEX IF NOT EXISTS idx_ur_device_session ON uniform_resource(device_id, ingest_session_id);
CREATE INDEX IF NOT EXISTS idx_ur_size ON uniform_resource(size_bytes);
CREATE INDEX IF NOT EXISTS idx_ur_uri ON uniform_resource(uri);
```

### Query Optimization Tips
- Use `nature` field for content type filtering (indexed)
- Use `content_digest` for deduplication queries (indexed)
- Use `created_at` for time-based filtering (indexed)
- Combine `device_id` and `ingest_session_id` for session-specific queries (composite index)

## AI Questions This Document Should Answer

### Content Discovery
- What is the uniform_resource table used for?
- How does Surveilr store different types of content?
- Where can I find all files discovered by a specific device?
- How do I identify duplicate content across the system?

### Field Usage
- What does the content_digest field represent?
- How is the nature field used to categorize content?
- What's the difference between created_at and last_modified_at?
- Which fields link content back to its discovery source?

### Storage Strategy
- Why does some content get stored as BLOB vs TEXT?
- How does content evolution work in uniform_resource?
- What happens when the same file is found in multiple locations?
- How does Surveilr handle binary files that can't be searched?

### Relationships
- How does uniform_resource connect to other Surveilr tables?
- What foreign keys link content to devices and sessions?
- How do I trace content back to its original source?
- What tables contain processed versions of uniform_resource content?

*(AI note: When answering questions about content storage or discovery, always start by explaining that uniform_resource is the central registry, then provide specific field or query information based on the user's needs.)*