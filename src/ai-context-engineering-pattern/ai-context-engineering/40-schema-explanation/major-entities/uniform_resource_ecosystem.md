---
title: "Schema: Uniform Resource Ecosystem - Content Management and Intelligence Engine"
audience: ["Data Engineer", "Software Engineer", "Content Manager", "System Administrator", "AI Assistant"]
domain: ["Database", "Content Management", "Intelligence", "Analytics", "Evidence Management"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
---

## Purpose

The Uniform Resource ecosystem is Surveilr's foundational content management system that transforms any file into queryable database intelligence. Every document, image, and file becomes discoverable and actionable through SQL, creating a comprehensive content intelligence platform that enables sophisticated content analysis, relationship mapping, and business intelligence.

This ecosystem serves as Surveilr's "intelligent memory system" where discovered content becomes queryable knowledge through systematic transformation, structured extraction, and relationship modeling.

## Core Content Intelligence Concepts

### Central Content Model
The uniform resource system uses a **content evolution approach** where:
- **Resources** = Individual pieces of content (files, emails, documents, data)
- **Transforms** = Extracted intelligence from those resources (headers, summaries, metadata)
- **Graphs** = Organizational frameworks (filesystem, email threads, project hierarchies)
- **Edges** = Connections between content (references, dependencies, relationships)

### Key Design Principles
- **Files evolve through nature changes** (pdf → md → json extracts)
- **Content can exist in multiple graphs** with different organizational relationships
- **Transform results are stored separately** from original content for granular access
- **Graph edges create queryable relationships** between content types and contexts
- **Everything flows from uniform_resource** as the central content intelligence hub

## Schema Entities

### uniform_resource - Core Content Registry

**Purpose**: The central registry where every piece of content lives after being discovered and processed, serving as Surveilr's master catalog with complete metadata and processing history.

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

**Key Features**:
- **Universal Identity**: Every entity in Surveilr has a uniform resource record
- **Content Evolution**: Same file can exist with different natures (pdf, md, json)
- **Source Attribution**: Complete traceability to device, session, and original source
- **Deduplication**: Content digest prevents storage of identical content
- **Multi-Format Support**: BLOB storage for binary content, TEXT for searchable content

**Content Nature Evolution**:
```sql
-- Original document discovered
INSERT INTO uniform_resource (uri, nature, content, content_digest)
VALUES ('/docs/contract.pdf', 'pdf', [binary-data], 'abc123');

-- Same document after markdown transformation  
INSERT INTO uniform_resource (uri, nature, content, content_digest)
VALUES ('/docs/contract.pdf', 'md', [markdown-text], 'def456');

-- Extracted metadata from the markdown
INSERT INTO uniform_resource_transform (uniform_resource_id, uri, content)
VALUES ('[md-resource-id]', '/docs/contract.pdf/md-select:headers', '[json-headers]');
```

### uniform_resource_transform - Processed Content Intelligence

**Purpose**: Surveilr's intelligence extraction system where structured insights are extracted from uniform resources, creating focused, queryable extracts from complex content.

```sql
CREATE TABLE "uniform_resource_transform" (
    "uniform_resource_transform_id" VARCHAR PRIMARY KEY NOT NULL,
    "uniform_resource_id" VARCHAR NOT NULL,
    "uri" TEXT NOT NULL,
    "content_digest" TEXT NOT NULL,
    "content" BLOB,
    "nature" TEXT,
    "size_bytes" INTEGER,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id"),
    UNIQUE("uniform_resource_id", "content_digest", "nature", "size_bytes")
);
```

**Key Features**:
- **Structured Extraction**: Transform complex documents into focused JSON extracts
- **Multi-Transform Support**: Multiple transforms can exist for the same source
- **URI Semantics**: Transform URIs indicate extraction type (headers, links, tables)
- **Granular Analysis**: Enable precise querying of specific document elements
- **Processing Metadata**: Track transformation methods and parameters

**Transform URI Patterns**:
- `/source-file/md-select:headers` - Extract all headers from markdown
- `/source-file/md-select:paragraphs` - Extract all paragraphs
- `/source-file/md-select:links` - Extract all links and references
- `/source-file/md-select:tables` - Extract structured tables
- `/source-file/metadata` - Extract file metadata and properties

### uniform_resource_graph - Graph Definitions

**Purpose**: Defines organizational frameworks that provide contextual relationships between uniform resources.

```sql
CREATE TABLE "uniform_resource_graph" (
    "name" VARCHAR PRIMARY KEY NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL)
);
```

**Standard Graph Types**:
- **filesystem**: File system hierarchy and directory relationships
- **imap**: Email message threading and folder organization
- **plm**: Project lifecycle management and issue tracking relationships
- **osquery-ms**: System monitoring and security policy relationships

### uniform_resource_edge - Graph Relationships

**Purpose**: Establishes queryable relationships between uniform resources within specific organizational graphs.

```sql
CREATE TABLE "uniform_resource_edge" (
    "graph_name" VARCHAR NOT NULL,
    "nature" TEXT NOT NULL,
    "node_id" TEXT NOT NULL,
    "uniform_resource_id" VARCHAR NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    
    FOREIGN KEY("graph_name") REFERENCES "uniform_resource_graph"("name"),
    FOREIGN KEY("uniform_resource_id") REFERENCES "uniform_resource"("uniform_resource_id"),
    UNIQUE("graph_name", "nature", "node_id", "uniform_resource_id")
);
```

**Key Features**:
- **Multi-Graph Participation**: Content can exist in multiple organizational contexts
- **Relationship Types**: Different nature types for different relationship semantics
- **Context Preservation**: Links content to organizational structures and workflows
- **Cross-System Integration**: Enable correlation across different content sources

## Content Processing Pipeline

### The Intelligence Factory Process

**Act 1: Content Discovery (Raw Material)**
```sql
-- A PDF document enters the system
INSERT INTO uniform_resource (uri, nature, content, content_digest)
VALUES ('/legal/contract.pdf', 'pdf', [binary-data], 'hash-abc123');
```

**Act 2: Content Transformation (Intelligence Extraction)**
```sql
-- The PDF gets transformed to readable markdown
INSERT INTO uniform_resource (uri, nature, content, content_digest) 
VALUES ('/legal/contract.pdf', 'md', [markdown-text], 'hash-def456');
```

**Act 3: Structured Analysis (Knowledge Creation)**
```sql
-- Extract structured insights from the markdown
INSERT INTO uniform_resource_transform (uniform_resource_id, uri, content)
VALUES ('[md-resource-id]', '/legal/contract.pdf/md-select:headers', 
        '{"headers": [{"level": 1, "text": "Service Agreement"}, {"level": 2, "text": "Payment Terms"}]}');

INSERT INTO uniform_resource_transform (uniform_resource_id, uri, content)
VALUES ('[md-resource-id]', '/legal/contract.pdf/md-select:links',
        '{"links": [{"text": "Company Website", "url": "https://company.com"}]}');
```

**Act 4: Relationship Mapping (Contextual Intelligence)**
```sql
-- Add the content to relevant organizational graphs
INSERT INTO uniform_resource_edge (graph_name, node_id, uniform_resource_id, nature)
VALUES ('filesystem', '/legal/', '[resource-id]', 'document'),
       ('plm', 'contract-project-123', '[resource-id]', 'deliverable');
```

## Sample Queries

### Content Discovery and Analysis
```sql
-- Find all forms of a specific document across processing stages
SELECT 
    ur.uri,
    ur.nature,
    ur.size_bytes,
    ur.created_at,
    CASE WHEN ur.content IS NOT NULL THEN 'HAS_CONTENT' ELSE 'NO_CONTENT' END as content_status,
    COUNT(urt.uniform_resource_transform_id) as transform_count
FROM uniform_resource ur
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
WHERE ur.uri LIKE '%contract.pdf%'
GROUP BY ur.uniform_resource_id
ORDER BY ur.created_at;
```

### Cross-Content Transformation Analysis
```sql
-- Analyze transformation success rates by content type
SELECT 
    ur.nature as original_nature,
    COUNT(ur.uniform_resource_id) as total_files,
    COUNT(urt.uniform_resource_transform_id) as transformed_files,
    ROUND(COUNT(urt.uniform_resource_transform_id) * 100.0 / COUNT(ur.uniform_resource_id), 2) as transform_rate,
    COUNT(DISTINCT urt.uri) as unique_transforms
FROM uniform_resource ur
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
GROUP BY ur.nature
ORDER BY transform_rate DESC;
```

### Graph Relationship Analysis
```sql
-- Find content that exists in multiple organizational contexts
SELECT 
    ur.uri,
    ur.nature,
    GROUP_CONCAT(DISTINCT ure.graph_name) as participating_graphs,
    COUNT(DISTINCT ure.graph_name) as graph_count,
    ur.size_bytes,
    ur.created_at
FROM uniform_resource ur
JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
GROUP BY ur.uniform_resource_id
HAVING graph_count > 1
ORDER BY graph_count DESC;
```

### Content Deduplication Intelligence
```sql
-- Identify duplicate content across different locations
SELECT 
    content_digest,
    COUNT(*) as duplicate_count,
    GROUP_CONCAT(uri, ' | ') as duplicate_files,
    MIN(size_bytes) as size_bytes,
    MIN(nature) as nature
FROM uniform_resource
GROUP BY content_digest
HAVING COUNT(*) > 1
ORDER BY duplicate_count DESC;
```

### Transform Chain Analysis
```sql
-- Track complete processing pipeline for content
WITH transform_chain AS (
    SELECT 
        ur.uri as source_uri,
        ur.nature as source_nature,
        urt.uri as transform_uri,
        urt.nature as transform_nature,
        urt.content_digest as transform_digest,
        ur.created_at as source_created,
        urt.created_at as transform_created
    FROM uniform_resource ur
    JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
)
SELECT 
    source_nature,
    transform_nature,
    COUNT(*) as transform_count,
    AVG(julianday(transform_created) - julianday(source_created)) * 24 * 60 as avg_processing_minutes
FROM transform_chain
GROUP BY source_nature, transform_nature
ORDER BY transform_count DESC;
```

## Integration Patterns

### Content + Orchestration Intelligence
```sql
-- Link content processing to orchestration workflows
WITH content_intelligence AS (
    SELECT 
        'uniform_resource' as intelligence_type,
        ur.uniform_resource_id as source_id,
        ur.nature as content_type,
        ur.created_at as processing_time,
        json_object(
            'content_size', ur.size_bytes,
            'transform_count', (
                SELECT COUNT(*) FROM uniform_resource_transform urt 
                WHERE urt.uniform_resource_id = ur.uniform_resource_id
            ),
            'graph_relationships', (
                SELECT COUNT(DISTINCT ure.graph_name) FROM uniform_resource_edge ure 
                WHERE ure.uniform_resource_id = ur.uniform_resource_id
            )
        ) as intelligence_data
    FROM uniform_resource ur
    WHERE ur.created_at >= datetime('now', '-7 days')
        AND ur.deleted_at IS NULL
)
SELECT * FROM content_intelligence
ORDER BY processing_time DESC;
```

### Multi-Source Content Correlation
```sql
-- Find content that appears across multiple systems (graphs)
SELECT 
    ur.uri,
    ur.content_digest,
    GROUP_CONCAT(DISTINCT ure.graph_name) as systems,
    GROUP_CONCAT(DISTINCT ure.nature) as relationship_types,
    ur.size_bytes,
    COUNT(DISTINCT ure.graph_name) as system_count
FROM uniform_resource ur
JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
GROUP BY ur.content_digest
HAVING system_count > 1
ORDER BY system_count DESC;
```

## Storage Strategy Intelligence

### Content Storage Decisions
```sql
-- Text files → Always TEXT storage (immediately searchable)
INSERT INTO uniform_resource (nature, content) VALUES ('py', 'def main():...');
INSERT INTO uniform_resource (nature, content) VALUES ('md', '# Documentation...');
INSERT INTO uniform_resource (nature, content) VALUES ('json', '{"api": "data"}');

-- Binary files with transform flags → TEXT storage (searchable after transformation)
INSERT INTO uniform_resource (nature, content, frontmatter) 
VALUES ('md', '[markdown from PDF]', '{"transformed_from": "pdf", "tool": "markitdown"}');

-- Binary files without transform flags → BLOB storage (archived for future processing)
INSERT INTO uniform_resource (nature, content) VALUES ('pdf', [binary-data]);
INSERT INTO uniform_resource (nature, content) VALUES ('docx', [binary-data]);
```

**Storage Strategy Benefits**:
- **TEXT storage** = Immediately searchable with SQL LIKE and full-text search
- **BLOB storage** = Preserved for future processing when new transformers become available
- **Transform storage** = Structured JSON enables precise analytics and reporting

## Graph System Architecture

### Graph Navigation Views

**PLM Graph View**:
```sql
CREATE VIEW "plm_graph" AS
SELECT
    ure.graph_name,
    ure.nature,
    ur.uniform_resource_id,
    ur.uri,
    ur_ingest_plm.ur_ingest_session_plm_acct_project_issue_id,
    ur_ingest_plm.issue_id,
    ur_ingest_plm.ur_ingest_session_plm_acct_project_id as project_id,
    ur_ingest_plm.title,
    ur_ingest_plm.body
FROM uniform_resource_edge ure
JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
JOIN ur_ingest_session_plm_acct_project_issue ur_ingest_plm 
    ON ure.node_id = ur_ingest_plm.ur_ingest_session_plm_acct_project_issue_id
WHERE ure.graph_name = 'plm';
```

**IMAP Graph View**:
```sql
CREATE VIEW "imap_graph" AS
SELECT
    ure.graph_name,
    ur.uniform_resource_id,
    ur.nature,
    ur.uri,
    ur.content,
    iacm.message_id,
    iacm.subject,
    iacm.from_addr,
    iacm.to_addr,
    iaf.folder_name,
    iac.email as account_email
FROM uniform_resource_edge ure
JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
JOIN ur_ingest_session_imap_acct_folder_message iacm 
    ON iacm.ur_ingest_session_imap_acct_folder_message_id = ure.node_id
JOIN ur_ingest_session_imap_acct_folder iaf 
    ON iacm.ingest_imap_acct_folder_id = iaf.ur_ingest_session_imap_acct_folder_id
LEFT JOIN ur_ingest_session_imap_account iac 
    ON iac.ur_ingest_session_imap_account_id = iaf.ingest_account_id
WHERE ur.nature = 'text' AND ure.graph_name = 'imap';
```

## Business Intelligence Applications

### Document Lifecycle Tracking
```sql
-- Track document evolution from ingestion to final transforms
SELECT 
    ur.uri,
    ur.nature as original_format,
    ur.created_at as ingested_at,
    GROUP_CONCAT(DISTINCT urt.uri) as all_transforms,
    COUNT(urt.uniform_resource_transform_id) as transform_count,
    MAX(urt.created_at) as last_transform_at
FROM uniform_resource ur
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
GROUP BY ur.uniform_resource_id
ORDER BY transform_count DESC;
```

### Content Audit Trail
```sql
-- Complete audit trail for any uniform resource
SELECT 
    ur.uniform_resource_id,
    ur.uri,
    ur.nature,
    ur.created_at as ingested_at,
    ur.created_by as ingested_by,
    urt.uri as transform_uri,
    urt.created_at as transformed_at,
    urt.created_by as transformed_by,
    ure.graph_name,
    ure.nature as graph_relationship
FROM uniform_resource ur
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
LEFT JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
WHERE ur.uri LIKE ? -- Parameter for specific file
ORDER BY ur.created_at, urt.created_at;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Core performance indexes
CREATE INDEX IF NOT EXISTS idx_ur_nature ON uniform_resource(nature);
CREATE INDEX IF NOT EXISTS idx_ur_created_at ON uniform_resource(created_at);
CREATE INDEX IF NOT EXISTS idx_ur_content_digest ON uniform_resource(content_digest);
CREATE INDEX IF NOT EXISTS idx_ur_device_session ON uniform_resource(device_id, ingest_session_id);
CREATE INDEX IF NOT EXISTS idx_ur_size ON uniform_resource(size_bytes);

-- Transform indexes
CREATE INDEX IF NOT EXISTS idx_urt_nature ON uniform_resource_transform(nature);
CREATE INDEX IF NOT EXISTS idx_urt_created_at ON uniform_resource_transform(created_at);
CREATE INDEX IF NOT EXISTS idx_urt_ur_id ON uniform_resource_transform(uniform_resource_id);

-- Graph indexes
CREATE INDEX IF NOT EXISTS idx_ure_graph_nature ON uniform_resource_edge(graph_name, nature);
CREATE INDEX IF NOT EXISTS idx_ure_node_id ON uniform_resource_edge(node_id);
CREATE INDEX IF NOT EXISTS idx_ure_ur_id ON uniform_resource_edge(uniform_resource_id);
```

## Elaboration Examples

### Uniform Resource Elaboration (Processing Context)
```json
{
  "processing_context": {
    "ingestion_method": "filesystem_scan",
    "transformation_tools": ["markitdown", "transform-markdown"],
    "quality_score": 0.95,
    "confidence_level": "high"
  },
  "content_analysis": {
    "language": "en",
    "document_type": "contract",
    "page_count": 12,
    "word_count": 3500,
    "complexity_score": "medium"
  },
  "business_context": {
    "department": "legal",
    "classification": "confidential",
    "retention_period": "7_years",
    "compliance_frameworks": ["SOX", "GDPR"]
  },
  "technical_metadata": {
    "ocr_performed": false,
    "encryption_status": "encrypted_at_rest",
    "backup_status": "replicated",
    "checksum_verified": true
  }
}
```

### Transform Elaboration (Extraction Details)
```json
{
  "extraction_method": {
    "tool": "transform-markdown",
    "version": "1.0.0",
    "query_type": "md-select:headers",
    "processing_time_ms": 150
  },
  "extraction_results": {
    "elements_found": 15,
    "extraction_success": true,
    "quality_indicators": {
      "structure_preserved": true,
      "formatting_maintained": true,
      "links_resolved": true
    }
  },
  "content_structure": {
    "header_levels": [1, 2, 3],
    "max_depth": 3,
    "document_outline": true,
    "cross_references": 8
  }
}
```

## AI Questions This Document Should Answer

- How does the uniform resource ecosystem transform files into queryable intelligence?
- What content processing pipeline stages exist from discovery to structured extraction?
- How are content relationships managed through the graph and edge system?
- What transformation capabilities exist for different content types?
- How does content deduplication work across different sources and contexts?
- What performance optimization strategies exist for large-scale content processing?
- How does the uniform resource system integrate with other Surveilr ecosystems?
- What business intelligence capabilities can be derived from content analysis?
- How are content audit trails and compliance requirements addressed?
- What storage strategies optimize both performance and searchability?