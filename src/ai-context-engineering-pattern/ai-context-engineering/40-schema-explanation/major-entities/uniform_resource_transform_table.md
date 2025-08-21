---
title: "Schema: uniform_resource_transform Table - Content Intelligence Extraction"
audience: ["Data Engineer", "Software Engineer", "Content Analyst", "AI Assistant"]
domain: ["Database", "Content Processing", "Intelligence Extraction"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This table stores structured intelligence extracted from uniform_resource content. 
  When users ask about "extracted data", "document analysis", "headers", "links", or 
  "processed content", they're asking about uniform_resource_transform.
ai_scope: |
  Covers the uniform_resource_transform table for storing processed content extracts.
  Does NOT cover the processing pipeline or tools - see processing_pipeline.md.
related_tables: ["uniform_resource", "device", "ur_ingest_session"]
---

## Purpose

The `uniform_resource_transform` table stores structured intelligence extracted from uniform resources, creating focused, queryable data from complex content. This table enables granular analysis of document elements like headers, links, tables, and metadata without requiring full content parsing.

*(AI note: When users ask about "document analysis", "extracted headers", "links from documents", or "structured data from files", they're asking about uniform_resource_transform. This table contains the RESULTS of processing, not the original content.)*

Each transform record represents a specific extraction operation performed on a uniform resource, with results stored as structured data for precise querying and analysis.

*(AI note: Multiple transforms can exist for the same source document. For example, one transform might extract headers, another might extract links, and a third might extract tables - all from the same source document.)*

## Table Schema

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

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `uniform_resource_transform_id` | VARCHAR | Primary key for this transform record | Use for unique identification of extracts |
| `uniform_resource_id` | VARCHAR | Links to the source uniform_resource | Connects extract back to original content |
| `uri` | TEXT | Semantic URI describing the extraction type | Indicates WHAT was extracted (headers, links, etc.) |
| `content_digest` | TEXT | Hash of the extracted content | Used for deduplication of identical extracts |
| `content` | BLOB | The extracted structured data (usually JSON) | Contains the actual extracted intelligence |
| `nature` | TEXT | Format of the extracted content | Usually 'json' for structured extracts |
| `size_bytes` | INTEGER | Size of the extracted content | Useful for analysis performance planning |
| `elaboration` | TEXT | JSON metadata about the extraction process | Processing details, tool info, quality metrics |
| `created_at` | TIMESTAMPTZ | When this extraction was performed | Processing timestamp for audit trails |
| `activity_log` | TEXT | Log of processing activities | Debugging and audit information |

*(AI note: The 'uri' field uses semantic patterns to indicate extraction type. Look for patterns like '/source-file/md-select:headers' or '/source-file/metadata' to understand what was extracted.)*

## Transform URI Patterns (AI Reference)

Transform URIs follow semantic patterns that indicate the type of extraction performed:

### Markdown Content Extractions
- **`/source-file/md-select:headers`** - All headers (h1, h2, h3, etc.) extracted from markdown
- **`/source-file/md-select:paragraphs`** - All paragraph content as structured data
- **`/source-file/md-select:links`** - All links and references with URLs and text
- **`/source-file/md-select:tables`** - Structured table data with headers and rows
- **`/source-file/md-select:code`** - Code blocks with language indicators

### Document Metadata Extractions
- **`/source-file/metadata`** - File system metadata (dates, sizes, permissions)
- **`/source-file/frontmatter`** - YAML/JSON frontmatter from documents
- **`/source-file/properties`** - Document properties (author, title, keywords)

### Content Analysis Extractions
- **`/source-file/analysis:sentiment`** - Sentiment analysis results
- **`/source-file/analysis:keywords`** - Extracted keywords and terms
- **`/source-file/analysis:summary`** - Document summaries and abstracts

*(AI note: When users ask "what can be extracted from documents?", refer to these URI patterns as examples of available extraction types.)*

## Content Storage Strategy

### Structured Data Storage
**All transforms store content as JSON for structured querying**:
```sql
-- Example: Headers extraction stored as JSON
{
  "headers": [
    {"level": 1, "text": "Service Agreement", "id": "service-agreement"},
    {"level": 2, "text": "Payment Terms", "id": "payment-terms"},
    {"level": 3, "text": "Monthly Billing", "id": "monthly-billing"}
  ],
  "extraction_metadata": {
    "total_headers": 3,
    "max_depth": 3,
    "document_outline": true
  }
}
```

### Transform Quality Indicators
**Elaboration field contains processing quality metrics**:
```sql
-- Example: Transform elaboration with quality data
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
  }
}
```

*(AI note: When users ask about extraction quality or reliability, refer to the elaboration field which contains confidence scores and processing metadata.)*

## Common Query Patterns

### Find All Transforms for a Document
```sql
-- Get all processed extracts for a specific source document
SELECT 
    urt.uri as extraction_type,
    urt.nature as content_format,
    urt.size_bytes,
    urt.created_at as extracted_at,
    ur.uri as source_document
FROM uniform_resource_transform urt
JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
WHERE ur.uri = '/path/to/document.pdf'
ORDER BY urt.created_at;
```

### Extract Specific Content Types
```sql
-- Find all header extractions across all documents
SELECT 
    ur.uri as source_document,
    urt.content as extracted_headers,
    urt.created_at as extraction_date
FROM uniform_resource_transform urt
JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
WHERE urt.uri LIKE '%/md-select:headers'
ORDER BY urt.created_at DESC;
```

### Transform Success Analysis
```sql
-- Analyze transformation success rates by content type
SELECT 
    ur.nature as source_type,
    COUNT(ur.uniform_resource_id) as total_files,
    COUNT(urt.uniform_resource_transform_id) as transformed_files,
    ROUND(COUNT(urt.uniform_resource_transform_id) * 100.0 / COUNT(ur.uniform_resource_id), 2) as transform_rate,
    COUNT(DISTINCT urt.uri) as unique_transform_types
FROM uniform_resource ur
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
GROUP BY ur.nature
ORDER BY transform_rate DESC;
```

### Recent Processing Activity
```sql
-- Find recently processed transforms with quality indicators
SELECT 
    ur.uri as source_file,
    urt.uri as extraction_type,
    urt.created_at as processed_at,
    json_extract(urt.elaboration, '$.extraction_results.elements_found') as elements_found,
    json_extract(urt.elaboration, '$.extraction_results.extraction_success') as success_flag
FROM uniform_resource_transform urt
JOIN uniform_resource ur ON urt.uniform_resource_id = ur.uniform_resource_id
WHERE urt.created_at >= datetime('now', '-24 hours')
ORDER BY urt.created_at DESC;
```

*(AI note: When users ask about recent processing or "what's been analyzed lately", use queries that focus on the created_at timestamp in uniform_resource_transform.)*

## Transform Content Examples

### Headers Extraction Result
```json
{
  "headers": [
    {
      "level": 1,
      "text": "API Documentation",
      "id": "api-documentation",
      "line_number": 1
    },
    {
      "level": 2, 
      "text": "Authentication",
      "id": "authentication",
      "line_number": 15
    },
    {
      "level": 3,
      "text": "Bearer Tokens",
      "id": "bearer-tokens", 
      "line_number": 23
    }
  ],
  "extraction_metadata": {
    "total_headers": 3,
    "max_depth": 3,
    "toc_available": true,
    "cross_references": 2
  }
}
```

### Links Extraction Result
```json
{
  "links": [
    {
      "text": "Company Website",
      "url": "https://company.com",
      "type": "external",
      "line_number": 45
    },
    {
      "text": "Related Documentation", 
      "url": "/docs/related.md",
      "type": "internal",
      "line_number": 67
    }
  ],
  "extraction_metadata": {
    "total_links": 2,
    "external_links": 1,
    "internal_links": 1,
    "broken_links": 0
  }
}
```

*(AI note: When users ask for "links from documents" or "references in files", explain that this structured format makes it easy to filter by link type, validate URLs, and analyze document relationships.)*

## Processing Chain Tracking

### Transform Lineage Query
```sql
-- Track complete processing chain for content
WITH transform_chain AS (
    SELECT 
        ur.uri as source_uri,
        ur.nature as source_nature,
        ur.created_at as source_created,
        urt.uri as transform_uri,
        urt.nature as transform_nature,
        urt.created_at as transform_created,
        urt.size_bytes as extract_size
    FROM uniform_resource ur
    JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
)
SELECT 
    source_uri,
    source_nature,
    COUNT(*) as total_transforms,
    GROUP_CONCAT(DISTINCT transform_uri) as transform_types,
    MIN(transform_created) as first_transform,
    MAX(transform_created) as latest_transform,
    AVG(julianday(transform_created) - julianday(source_created)) * 24 * 60 as avg_processing_minutes
FROM transform_chain
GROUP BY source_uri, source_nature
ORDER BY total_transforms DESC;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Performance indexes for uniform_resource_transform
CREATE INDEX IF NOT EXISTS idx_urt_uniform_resource_id ON uniform_resource_transform(uniform_resource_id);
CREATE INDEX IF NOT EXISTS idx_urt_uri_pattern ON uniform_resource_transform(uri);
CREATE INDEX IF NOT EXISTS idx_urt_nature ON uniform_resource_transform(nature);
CREATE INDEX IF NOT EXISTS idx_urt_created_at ON uniform_resource_transform(created_at);
CREATE INDEX IF NOT EXISTS idx_urt_content_digest ON uniform_resource_transform(content_digest);
```

### Query Optimization Tips
- Use `uniform_resource_id` for efficient joins back to source content
- Filter by `uri` patterns to find specific extraction types
- Use `created_at` for time-based analysis of processing activity
- Join with `uniform_resource` to get source context for transforms

## Transform Quality Metrics

### Extraction Success Monitoring
```sql
-- Monitor extraction quality across different content types
SELECT 
    json_extract(urt.elaboration, '$.extraction_method.tool') as extraction_tool,
    COUNT(*) as total_extractions,
    COUNT(CASE WHEN json_extract(urt.elaboration, '$.extraction_results.extraction_success') = 'true' THEN 1 END) as successful_extractions,
    AVG(CAST(json_extract(urt.elaboration, '$.extraction_results.elements_found') AS INTEGER)) as avg_elements_found,
    AVG(CAST(json_extract(urt.elaboration, '$.extraction_method.processing_time_ms') AS REAL)) as avg_processing_time_ms
FROM uniform_resource_transform urt
WHERE urt.elaboration IS NOT NULL
GROUP BY json_extract(urt.elaboration, '$.extraction_method.tool')
ORDER BY successful_extractions DESC;
```

*(AI note: When users ask about processing performance or extraction reliability, use queries that analyze the elaboration field's quality metrics and processing times.)*

## AI Questions This Document Should Answer

### Transform Basics
- What is the uniform_resource_transform table used for?
- How does content transformation work in Surveilr?
- What types of structured data can be extracted from documents?
- How do I find processed versions of a specific document?

### Extraction Types
- What content can be extracted from markdown files?
- How are document headers, links, and tables processed?
- What URI patterns indicate different extraction types?
- How do I access extracted metadata from files?

### Processing Analysis
- How do I check if document processing was successful?
- What transforms are available for different file types?
- How can I monitor extraction quality and performance?
- Which documents have been processed recently?

### Content Structure
- How is extracted content structured in the database?
- What format are transform results stored in?
- How do I query specific elements from extracted content?
- What quality indicators are available for extractions?

### Relationships
- How do transforms link back to their source documents?
- Can multiple transforms exist for the same source file?
- How do I trace content from original to processed forms?
- What metadata is available about the extraction process?

*(AI note: When answering questions about document processing or structured extraction, always clarify that uniform_resource_transform contains the RESULTS of processing, while the original content remains in uniform_resource. Users often need both tables to get complete context.)*