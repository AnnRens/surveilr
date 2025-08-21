---
title: "Uniform Resource Processing Pipeline - Content Intelligence Factory"
audience: ["Data Engineer", "Content Analyst", "System Administrator", "AI Assistant"]
domain: ["Content Processing", "Intelligence Extraction", "Data Pipeline"]
expertise_level: "Technical"
document_type: "process_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW content flows through Surveilr's intelligence system from discovery 
  to structured analysis. When users ask about "content processing", "how files are analyzed", 
  "document transformation workflow", they're asking about this pipeline.
ai_scope: |
  Covers the complete content processing workflow from ingestion to transform creation.
  Does NOT cover table schemas (see uniform_resource_table.md) or graph relationships.
related_docs: ["uniform_resource_table.md", "uniform_resource_transform_table.md"]
---

## Purpose

The uniform resource processing pipeline transforms raw discovered content into queryable intelligence through a systematic four-stage process. This pipeline enables Surveilr to convert any document, file, or digital artifact into structured, searchable, and analyzable data.

*(AI note: When users ask "how does Surveilr process files?" or "what happens when content is discovered?", explain this four-stage pipeline: Discovery → Transformation → Analysis → Relationship Mapping.)*

The pipeline operates on the principle that **every piece of content has intelligence potential** - from basic metadata to complex structural analysis and cross-content relationships.

*(AI note: Emphasize that this is an automated pipeline. Users don't need to manually trigger processing - it happens automatically during ingestion based on content type and available processing capabilities.)*

## The Four-Stage Intelligence Factory

### Stage 1: Content Discovery (Raw Material Intake)

**What Happens**: Surveilr discovers and catalogs raw content from various sources

**Process Flow**:
```sql
-- A document enters the system during filesystem scan
INSERT INTO uniform_resource (
    device_id, 
    ingest_session_id, 
    uri, 
    nature, 
    content, 
    content_digest,
    size_bytes,
    last_modified_at
) VALUES (
    'device-123',
    'session-456', 
    '/documents/contract.pdf',
    'pdf',
    [binary-pdf-data],
    'hash-abc123',
    2048576,
    '2024-01-15 10:30:00'
);
```

**Key Characteristics**:
- **Nature Preservation**: Original file format preserved (`pdf`, `docx`, `jpg`, etc.)
- **Content Storage**: Binary files stored as BLOB, text files as TEXT
- **Metadata Capture**: File system metadata (size, dates, permissions) recorded
- **Deduplication**: Content digest prevents duplicate storage
- **Source Attribution**: Complete traceability to device and ingestion session

*(AI note: At this stage, content is "raw" - stored but not yet processed for intelligence extraction. Binary files aren't yet searchable beyond metadata.)*

### Stage 2: Content Transformation (Format Evolution) 

**What Happens**: Raw content is converted to analysis-friendly formats

**Process Flow**:
```sql
-- PDF gets transformed to readable markdown (new uniform_resource record)
INSERT INTO uniform_resource (
    device_id,
    ingest_session_id, 
    uri,
    nature,
    content,
    content_digest,
    frontmatter
) VALUES (
    'device-123',
    'session-456',
    '/documents/contract.pdf',  -- Same URI, different nature
    'md',                       -- New format
    '[markdown-text-content]',  -- Transformed content
    'hash-def456',             -- New digest for transformed content
    '{"transformed_from": "pdf", "tool": "markitdown", "confidence": 0.95}'
);
```

**Transformation Decision Logic**:

#### Binary Content → Text Conversion
```
IF content.nature IN ['pdf', 'docx', 'pptx', 'xlsx'] 
   AND transformation_tools_available(content.nature)
THEN
   CREATE new uniform_resource WITH nature='md' OR nature='txt'
   SET frontmatter = transformation_metadata
   PRESERVE original binary uniform_resource
```

#### Text Content → Enhanced Processing
```
IF content.nature IN ['md', 'txt', 'html', 'json']
THEN
   PROCEED directly to Stage 3 (Analysis)
   NO format transformation needed
```

**Key Features**:
- **Format Evolution**: Same content exists in multiple formats (pdf → md → structured extracts)
- **History Preservation**: Original content always preserved alongside transformed versions
- **Quality Tracking**: Transformation confidence and tool metadata recorded
- **Conditional Processing**: Only transform when tools are available and content is suitable

*(AI note: Users asking "why can't I search my PDF?" need to understand that searchability requires transformation to text format. The original PDF is preserved, but a searchable markdown version is created.)*

### Stage 3: Structured Analysis (Intelligence Extraction)

**What Happens**: Text content is analyzed to extract structured intelligence

**Process Flow**:
```sql
-- Extract headers from the markdown version
INSERT INTO uniform_resource_transform (
    uniform_resource_id,
    uri,
    content,
    content_digest,
    nature,
    elaboration
) VALUES (
    '[md-resource-id]',
    '/documents/contract.pdf/md-select:headers',
    '{"headers": [{"level": 1, "text": "Service Agreement"}, {"level": 2, "text": "Payment Terms"}]}',
    'hash-ghi789',
    'json',
    '{"extraction_method": {"tool": "transform-markdown", "query": "md-select:headers", "elements_found": 2}}'
);

-- Extract links from the same document
INSERT INTO uniform_resource_transform (
    uniform_resource_id,
    uri, 
    content,
    content_digest,
    nature,
    elaboration
) VALUES (
    '[md-resource-id]',
    '/documents/contract.pdf/md-select:links',
    '{"links": [{"text": "Company Website", "url": "https://company.com"}]}',
    'hash-jkl012',
    'json',
    '{"extraction_method": {"tool": "transform-markdown", "query": "md-select:links", "elements_found": 1}}'
);
```

**Analysis Types Performed**:

#### Document Structure Analysis
- **Headers Extraction**: Document outline and hierarchy
- **Table Extraction**: Structured tabular data with headers and rows
- **List Extraction**: Ordered and unordered lists with nesting
- **Code Block Extraction**: Programming code with language identification

#### Content Analysis
- **Link Analysis**: Internal and external references with validation
- **Metadata Extraction**: Frontmatter, document properties, author information  
- **Keyword Extraction**: Important terms and phrases identification
- **Summary Generation**: Document abstracts and key points

#### Quality Assessment
- **Structure Quality**: Document organization and readability scores
- **Content Completeness**: Missing sections or incomplete information
- **Reference Validity**: Broken links, missing references identification

*(AI note: Each analysis creates a separate uniform_resource_transform record. One source document can have multiple transforms - headers, links, tables, metadata, etc. - each stored as structured JSON.)*

### Stage 4: Relationship Mapping (Contextual Intelligence)

**What Happens**: Content is connected to organizational structures and other content

**Process Flow**:
```sql
-- Link content to filesystem graph
INSERT INTO uniform_resource_edge (
    graph_name,
    nature,
    node_id,
    uniform_resource_id,
    elaboration
) VALUES (
    'filesystem',
    'document', 
    '/documents/',           -- Directory context
    '[resource-id]',
    '{"path_depth": 2, "directory_type": "legal_documents"}'
);

-- Link content to project management context  
INSERT INTO uniform_resource_edge (
    graph_name,
    nature,
    node_id,
    uniform_resource_id,
    elaboration
) VALUES (
    'plm',
    'deliverable',
    'project-contract-2024', -- Project context
    '[resource-id]',
    '{"project_phase": "legal_review", "milestone": "contract_approval"}'
);
```

**Graph Types and Relationships**:

#### Filesystem Graph
- **Directory Relationships**: Parent/child folder structures
- **File Type Groupings**: Similar content types and patterns
- **Access Pattern Analysis**: Frequently accessed content relationships

#### Project Lifecycle Management (PLM) Graph  
- **Issue Relationships**: Content linked to tickets, tasks, projects
- **Milestone Tracking**: Deliverables and project phase connections
- **Team Collaboration**: Content shared across project teams

#### Email (IMAP) Graph
- **Thread Relationships**: Email conversations and reply chains
- **Attachment Connections**: Email attachments linked to parent messages
- **Folder Organization**: Email folder hierarchies and rules

#### System Monitoring (OSQuery) Graph
- **Security Relationships**: Content flagged by security policies
- **Compliance Connections**: Content meeting regulatory requirements  
- **Audit Trails**: Content access and modification tracking

*(AI note: The graph system enables questions like "show me all documents related to project X" or "find content similar to this file" by leveraging relationship mapping rather than just content similarity.)*

## Pipeline Processing Examples

### Complete Processing Chain: PDF Document

**Step 1: Discovery**
```sql
-- Original PDF discovered during filesystem scan
uniform_resource: {
    uri: '/legal/service_agreement.pdf',
    nature: 'pdf',
    content: [binary-data],
    content_digest: 'pdf-hash-123',
    size_bytes: 2048576
}
```

**Step 2: Transformation** 
```sql
-- PDF converted to searchable markdown
uniform_resource: {
    uri: '/legal/service_agreement.pdf',
    nature: 'md', 
    content: '# Service Agreement\n## Payment Terms\n...',
    content_digest: 'md-hash-456',
    frontmatter: '{"transformed_from": "pdf", "tool": "markitdown"}'
}
```

**Step 3: Analysis (Multiple Extracts)**
```sql
-- Headers extracted
uniform_resource_transform: {
    uri: '/legal/service_agreement.pdf/md-select:headers',
    content: '{"headers": [{"level": 1, "text": "Service Agreement"}, ...]}'
}

-- Links extracted  
uniform_resource_transform: {
    uri: '/legal/service_agreement.pdf/md-select:links', 
    content: '{"links": [{"text": "Company Policy", "url": "/policies/company.md"}]}'
}

-- Tables extracted
uniform_resource_transform: {
    uri: '/legal/service_agreement.pdf/md-select:tables',
    content: '{"tables": [{"headers": ["Service", "Rate"], "rows": [...]}]}'
}
```

**Step 4: Relationship Mapping**
```sql
-- Filesystem relationship
uniform_resource_edge: {
    graph_name: 'filesystem',
    node_id: '/legal/',
    nature: 'legal_document'
}

-- Project relationship (if linked to PLM)
uniform_resource_edge: {
    graph_name: 'plm', 
    node_id: 'contract-project-2024',
    nature: 'deliverable'
}
```

### Email Processing Chain

**Step 1: Discovery**
```sql
-- Email message discovered during IMAP ingestion
uniform_resource: {
    uri: 'imap://user@company.com/INBOX/msg-12345',
    nature: 'email',
    content: 'Subject: Project Update\nFrom: manager@company.com\n...',
    frontmatter: '{"from": "manager@company.com", "subject": "Project Update"}'
}
```

**Step 2: Transformation**
```
-- Email content is already text, no transformation needed
-- Proceed directly to analysis
```

**Step 3: Analysis**
```sql
-- Extract email metadata
uniform_resource_transform: {
    uri: 'imap://user@company.com/INBOX/msg-12345/email-metadata',
    content: '{"from": "manager@company.com", "to": ["team@company.com"], "cc": [...], "attachments": [...]}'
}

-- Extract mentioned links/documents
uniform_resource_transform: {
    uri: 'imap://user@company.com/INBOX/msg-12345/email-links',
    content: '{"links": [{"text": "Project Dashboard", "url": "https://company.com/dashboard"}]}'
}
```

**Step 4: Relationship Mapping**
```sql
-- Email thread relationship
uniform_resource_edge: {
    graph_name: 'imap',
    node_id: 'thread-project-update-2024',
    nature: 'email_message'
}
```

*(AI note: Email processing is faster because emails are already text format, skipping the transformation stage. However, they still benefit from structured analysis and relationship mapping.)*

## Processing Performance and Quality

### Processing Time Estimates

| Content Type | Discovery | Transformation | Analysis | Relationship Mapping | Total Pipeline |
|--------------|-----------|----------------|----------|---------------------|----------------|
| Text files (md, txt) | <1s | N/A | 1-5s | <1s | 2-6s |
| PDFs (<10MB) | <1s | 5-30s | 2-10s | <1s | 8-41s |
| Office docs (<5MB) | <1s | 3-15s | 1-8s | <1s | 5-24s |
| Emails | <1s | N/A | 1-3s | <1s | 2-4s |
| Images | <1s | OCR: 10-60s | 2-5s | <1s | 13-66s |

*(AI note: Processing time varies based on content size, complexity, and available system resources. Users should expect near-instant results for text files but longer processing for complex binary documents.)*

### Quality Indicators

**Transformation Quality**:
- **Confidence Score**: 0.0-1.0 indicating transformation accuracy
- **Content Preservation**: Percentage of original content successfully converted
- **Structure Retention**: Whether document hierarchy was maintained

**Analysis Quality**:
- **Elements Found**: Count of successfully extracted elements (headers, links, etc.)
- **Extraction Success**: Boolean indicating successful analysis completion
- **Processing Completeness**: Percentage of expected analysis types completed

**Relationship Quality**:
- **Graph Connections**: Number of organizational contexts linked
- **Relationship Strength**: Quality score for graph edge connections
- **Context Accuracy**: Correctness of organizational relationship assignments

## Pipeline Monitoring and Diagnostics

### Processing Status Monitoring
```sql
-- Monitor processing pipeline completion rates
WITH processing_stats AS (
    SELECT 
        ur.nature as content_type,
        COUNT(ur.uniform_resource_id) as total_content,
        COUNT(urt.uniform_resource_transform_id) as analyzed_content,
        COUNT(ure.uniform_resource_id) as mapped_content,
        AVG(julianday(urt.created_at) - julianday(ur.created_at)) * 24 * 60 as avg_processing_minutes
    FROM uniform_resource ur
    LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
    LEFT JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
    WHERE ur.created_at >= datetime('now', '-24 hours')
    GROUP BY ur.nature
)
SELECT 
    content_type,
    total_content,
    analyzed_content,
    mapped_content,
    ROUND(analyzed_content * 100.0 / total_content, 1) as analysis_completion_rate,
    ROUND(mapped_content * 100.0 / total_content, 1) as mapping_completion_rate,
    ROUND(avg_processing_minutes, 2) as avg_processing_minutes
FROM processing_stats
ORDER BY total_content DESC;
```

### Pipeline Troubleshooting
```sql
-- Find content that failed processing
SELECT 
    ur.uri,
    ur.nature,
    ur.created_at as discovered_at,
    COUNT(urt.uniform_resource_transform_id) as transform_count,
    COUNT(ure.uniform_resource_id) as relationship_count,
    CASE 
        WHEN COUNT(urt.uniform_resource_transform_id) = 0 THEN 'Analysis Failed'
        WHEN COUNT(ure.uniform_resource_id) = 0 THEN 'Mapping Failed' 
        ELSE 'Processing Complete'
    END as pipeline_status
FROM uniform_resource ur
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
LEFT JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
WHERE ur.created_at >= datetime('now', '-24 hours')
GROUP BY ur.uniform_resource_id
HAVING pipeline_status != 'Processing Complete'
ORDER BY ur.created_at DESC;
```

*(AI note: When users report "my files aren't being processed" or "content isn't searchable", use these monitoring queries to identify where in the pipeline processing failed.)*

## AI Questions This Document Should Answer

### Pipeline Overview
- How does Surveilr process discovered content?
- What are the four stages of content processing?
- How long does it take to process different types of files?
- What happens when content is first discovered?

### Processing Stages
- What is content transformation and when does it happen?
- How does analysis extract structured data from documents?
- How are relationships between content established?
- Why do some files process faster than others?

### Content Evolution
- How does the same file exist in multiple formats?
- What's the difference between original and transformed content?
- How does PDF content become searchable?
- Can I access both original and processed versions?

### Quality and Monitoring  
- How do I know if content processing was successful?
- What quality indicators are available for processed content?
- How can I monitor processing performance?
- What happens when processing fails?

### Troubleshooting
- Why isn't my content searchable after ingestion?
- How do I check if a file has been fully processed?
- What types of content can't be processed?
- How do I retry failed processing?

*(AI note: When answering pipeline questions, always emphasize that this is an automated process that happens during ingestion. Users don't need to manually trigger processing steps - they happen automatically based on content type and available tools.)*