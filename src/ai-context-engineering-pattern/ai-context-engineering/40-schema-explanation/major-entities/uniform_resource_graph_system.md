---
title: "Uniform Resource Graph System - Organizational Context and Relationships"
audience: ["Data Engineer", "System Architect", "Content Manager", "AI Assistant"]
domain: ["Database", "Graph Relationships", "Organizational Context"]
expertise_level: "Technical"
document_type: "system_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW content relationships and organizational context work in Surveilr. 
  When users ask about "content relationships", "graphs", "how files are organized", 
  or "finding related content", they're asking about the graph system.
ai_scope: |
  Covers uniform_resource_graph and uniform_resource_edge tables for relationship management.
  Does NOT cover individual graph implementations (filesystem, IMAP, PLM) - those are separate docs.
related_docs: ["uniform_resource_table.md", "uniform_resource_processing_pipeline.md"]
---

## Purpose

The uniform resource graph system enables Surveilr to understand and query organizational relationships between content, creating contextual intelligence that goes beyond simple content similarity. This system allows the same content to participate in multiple organizational frameworks simultaneously.

*(AI note: When users ask "how does Surveilr organize content?" or "how can I find related documents?", explain that the graph system creates organizational contexts beyond just folder structures - like project relationships, email threads, and security policies.)*

The graph system transforms Surveilr from a simple content repository into an intelligent organizational memory that understands how content relates within business processes, project workflows, and system architectures.

*(AI note: Emphasize that content can exist in MULTIPLE graphs simultaneously. A document might be in both the "filesystem" graph (showing its folder location) AND the "plm" graph (showing its project relationship) AND the "security" graph (showing its compliance status).)*

## Core Graph Concepts

### Graph Definition
A **graph** in Surveilr represents an organizational framework or context that provides meaning to content relationships. Each graph defines a specific way of understanding how content connects.

### Edge Relationships  
An **edge** represents a specific relationship between a piece of content and a node in an organizational graph. Edges define the nature and context of the relationship.

### Multi-Graph Participation
Content can participate in multiple graphs simultaneously, enabling rich cross-contextual analysis and relationship discovery.

*(AI note: This is different from traditional file systems where content has only one location. In Surveilr, a document can be organized by filesystem location, project membership, email context, and security classification all at the same time.)*

## Schema Tables

### uniform_resource_graph - Graph Definitions

**Purpose**: Defines the organizational frameworks available for content relationships

```sql
CREATE TABLE "uniform_resource_graph" (
    "name" VARCHAR PRIMARY KEY NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL)
);
```

**Key Fields**:

| Field | Description | AI Usage Note |
|-------|-------------|---------------|
| `name` | Unique identifier for the graph type | Use this to filter relationships by organizational context |
| `elaboration` | JSON metadata describing the graph's purpose and structure | Contains graph configuration and usage guidelines |

**Standard Graph Types**:

#### filesystem
**Purpose**: File system hierarchy and directory relationships
**Example Context**: `/documents/legal/contracts/` → content organization by folders
```json
{
  "description": "File system directory hierarchy and path relationships",
  "relationship_types": ["parent_directory", "sibling_file", "subdirectory"],
  "node_id_format": "directory_path",
  "use_cases": ["file_organization", "access_control", "backup_strategies"]
}
```

#### imap  
**Purpose**: Email message threading and folder organization
**Example Context**: Email threads, folder hierarchies, conversation relationships
```json
{
  "description": "Email organization including threads, folders, and conversations",
  "relationship_types": ["email_thread", "folder_member", "conversation_reply"],
  "node_id_format": "thread_id|folder_path",
  "use_cases": ["email_discovery", "conversation_tracking", "communication_audit"]
}
```

#### plm
**Purpose**: Project lifecycle management and issue tracking relationships  
**Example Context**: GitHub issues, project milestones, task dependencies
```json
{
  "description": "Project management relationships including issues, milestones, and deliverables",
  "relationship_types": ["project_deliverable", "issue_attachment", "milestone_dependency"], 
  "node_id_format": "project_id|issue_id",
  "use_cases": ["project_tracking", "deliverable_management", "issue_resolution"]
}
```

#### osquery-ms
**Purpose**: System monitoring and security policy relationships
**Example Context**: Security policies, compliance frameworks, monitoring rules
```json
{
  "description": "Security and compliance relationships for content monitoring",
  "relationship_types": ["security_policy", "compliance_requirement", "monitoring_rule"],
  "node_id_format": "policy_id|rule_id", 
  "use_cases": ["security_audit", "compliance_reporting", "policy_enforcement"]
}
```

*(AI note: When users ask about specific organizational contexts, refer to these standard graph types. Custom graphs can be defined for organization-specific relationship models.)*

### uniform_resource_edge - Relationship Connections

**Purpose**: Establishes specific relationships between uniform resources and organizational graph nodes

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

**Key Fields**:

| Field | Description | AI Usage Note |
|-------|-------------|---------------|
| `graph_name` | Which organizational framework this relationship belongs to | Filter by graph type to focus on specific organizational contexts |
| `nature` | Type of relationship within the graph | Describes HOW the content relates (document, attachment, deliverable, etc.) |
| `node_id` | Identifier for the organizational entity | The "other side" of the relationship (folder, project, thread, etc.) |
| `uniform_resource_id` | The content participating in this relationship | Links back to the actual content |
| `elaboration` | JSON metadata about the specific relationship | Contains relationship strength, context, and additional attributes |

## Relationship Nature Types

### Filesystem Graph Nature Types
- **`document`** - Primary document in a directory
- **`configuration`** - Configuration files and settings
- **`backup`** - Backup copies and archived versions
- **`temporary`** - Temporary files and cache content
- **`executable`** - Programs and scripts

### IMAP Graph Nature Types  
- **`email_message`** - Individual email messages
- **`attachment`** - Email attachments and embedded content
- **`thread_starter`** - Messages that begin conversations
- **`thread_reply`** - Response messages in conversations
- **`folder_content`** - General folder membership

### PLM Graph Nature Types
- **`deliverable`** - Project outputs and completed work
- **`requirement`** - Requirements documents and specifications  
- **`issue_attachment`** - Files linked to specific issues or tickets
- **`milestone_dependency`** - Content blocking or enabling project milestones
- **`documentation`** - Project documentation and guides

### OSQuery-MS Graph Nature Types
- **`monitored_content`** - Content under security monitoring
- **`policy_violation`** - Content violating security policies
- **`compliance_evidence`** - Content supporting compliance requirements
- **`audit_target`** - Content requiring regular audit review
- **`security_exception`** - Content with approved security exceptions

*(AI note: The nature field is critical for understanding relationship semantics. Users asking "what's the relationship between content X and project Y?" need to know both the graph (plm) and nature (deliverable, requirement, etc.).)*

## Multi-Graph Relationship Examples

### Document with Multiple Organizational Contexts

**Scenario**: A security policy document that exists in multiple organizational contexts

```sql
-- Same document in filesystem graph
INSERT INTO uniform_resource_edge VALUES (
    'filesystem',
    'document',
    '/policies/security/',
    'ur-security-policy-123',
    '{"directory_role": "primary_location", "access_level": "restricted"}'
);

-- Same document in PLM graph (linked to compliance project)
INSERT INTO uniform_resource_edge VALUES (
    'plm', 
    'deliverable',
    'compliance-project-2024',
    'ur-security-policy-123',
    '{"project_phase": "documentation", "milestone": "policy_review", "status": "approved"}'
);

-- Same document in OSQuery-MS graph (security monitoring)
INSERT INTO uniform_resource_edge VALUES (
    'osquery-ms',
    'policy_definition', 
    'security-framework-sox',
    'ur-security-policy-123',
    '{"compliance_framework": "SOX", "policy_type": "access_control", "enforcement_level": "mandatory"}'
);
```

**Query Result**: This document can now be found through:
- **Filesystem queries**: "Show me all policies in the /policies/security/ directory"
- **Project queries**: "Show me all deliverables for the compliance project"  
- **Security queries**: "Show me all SOX compliance policy definitions"

*(AI note: This multi-graph approach means users can discover the same content through different organizational lenses depending on their current context and needs.)*

## Common Query Patterns

### Cross-Graph Content Discovery
```sql
-- Find content that exists in multiple organizational contexts
SELECT 
    ur.uri,
    ur.nature as content_type,
    GROUP_CONCAT(DISTINCT ure.graph_name) as participating_graphs,
    COUNT(DISTINCT ure.graph_name) as context_count,
    GROUP_CONCAT(DISTINCT ure.nature) as relationship_types
FROM uniform_resource ur
JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
GROUP BY ur.uniform_resource_id
HAVING context_count > 1
ORDER BY context_count DESC;
```

### Graph-Specific Content Analysis
```sql
-- Find all project deliverables with their filesystem locations
SELECT 
    ur.uri as content_location,
    plm_edge.node_id as project_id,
    plm_edge.elaboration as project_context,
    fs_edge.node_id as filesystem_location,
    ur.nature as content_type,
    ur.size_bytes
FROM uniform_resource ur
JOIN uniform_resource_edge plm_edge ON ur.uniform_resource_id = plm_edge.uniform_resource_id
LEFT JOIN uniform_resource_edge fs_edge ON ur.uniform_resource_id = fs_edge.uniform_resource_id 
    AND fs_edge.graph_name = 'filesystem'
WHERE plm_edge.graph_name = 'plm' 
    AND plm_edge.nature = 'deliverable'
ORDER BY plm_edge.node_id;
```

### Relationship Strength Analysis
```sql
-- Analyze relationship density for different content types
SELECT 
    ur.nature as content_type,
    ure.graph_name,
    COUNT(*) as relationship_count,
    COUNT(DISTINCT ure.node_id) as unique_nodes,
    COUNT(DISTINCT ur.uniform_resource_id) as unique_content,
    ROUND(COUNT(*) * 1.0 / COUNT(DISTINCT ur.uniform_resource_id), 2) as avg_relationships_per_content
FROM uniform_resource ur
JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
GROUP BY ur.nature, ure.graph_name
ORDER BY avg_relationships_per_content DESC;
```

### Organizational Context Navigation
```sql
-- Navigate from one piece of content to related content through graphs
WITH content_context AS (
    -- Start with a specific piece of content
    SELECT DISTINCT ure.graph_name, ure.node_id, ure.nature
    FROM uniform_resource_edge ure
    JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
    WHERE ur.uri = '/projects/docs/requirements.md'
)
SELECT 
    ur.uri as related_content,
    ur.nature as content_type,
    ure.graph_name as relationship_context,
    ure.nature as relationship_type,
    ure.node_id as shared_context,
    ur.size_bytes,
    ur.created_at
FROM content_context cc
JOIN uniform_resource_edge ure ON cc.graph_name = ure.graph_name AND cc.node_id = ure.node_id
JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
WHERE ur.uri != '/projects/docs/requirements.md'  -- Exclude the starting content
ORDER BY ure.graph_name, ure.nature;
```

*(AI note: This query pattern is useful when users ask "what's related to this document?" or "show me other content in the same project/folder/context".)*

## Graph Performance Views

### Filesystem Graph Navigation
```sql
CREATE VIEW "filesystem_graph_view" AS
SELECT
    ure.node_id as directory_path,
    ure.nature as file_relationship,
    ur.uniform_resource_id,
    ur.uri as file_path,
    ur.nature as file_type,
    ur.size_bytes,
    ur.last_modified_at,
    json_extract(ure.elaboration, '$.access_level') as access_level,
    json_extract(ure.elaboration, '$.directory_role') as directory_role
FROM uniform_resource_edge ure
JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
WHERE ure.graph_name = 'filesystem';
```

### Project Lifecycle Management Graph View
```sql
CREATE VIEW "plm_graph_view" AS
SELECT
    ure.node_id as project_or_issue_id,
    ure.nature as project_relationship,
    ur.uniform_resource_id,
    ur.uri as content_location,
    ur.nature as content_type,
    json_extract(ure.elaboration, '$.project_phase') as project_phase,
    json_extract(ure.elaboration, '$.milestone') as milestone,
    json_extract(ure.elaboration, '$.status') as status,
    ur.created_at as content_created,
    ur.size_bytes
FROM uniform_resource_edge ure
JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
WHERE ure.graph_name = 'plm';
```

### Cross-Graph Relationship Summary
```sql
CREATE VIEW "content_relationship_summary" AS
SELECT 
    ur.uniform_resource_id,
    ur.uri,
    ur.nature as content_type,
    COUNT(DISTINCT ure.graph_name) as graph_participation_count,
    GROUP_CONCAT(DISTINCT ure.graph_name) as participating_graphs,
    GROUP_CONCAT(DISTINCT ure.nature) as relationship_types,
    COUNT(*) as total_relationships,
    MAX(ure.elaboration) as sample_relationship_metadata
FROM uniform_resource ur
LEFT JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
GROUP BY ur.uniform_resource_id;
```

## Relationship Quality and Validation

### Relationship Integrity Monitoring
```sql
-- Check for orphaned relationships (edges without valid content)
SELECT 
    ure.graph_name,
    ure.nature,
    ure.node_id,
    COUNT(*) as orphaned_edges
FROM uniform_resource_edge ure
LEFT JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
WHERE ur.uniform_resource_id IS NULL
GROUP BY ure.graph_name, ure.nature, ure.node_id
ORDER BY orphaned_edges DESC;
```

### Graph Completeness Analysis
```sql
-- Analyze relationship coverage across content types
SELECT 
    ur.nature as content_type,
    COUNT(ur.uniform_resource_id) as total_content,
    COUNT(DISTINCT ure.uniform_resource_id) as content_with_relationships,
    ROUND(COUNT(DISTINCT ure.uniform_resource_id) * 100.0 / COUNT(ur.uniform_resource_id), 2) as relationship_coverage_percent,
    COUNT(DISTINCT ure.graph_name) as graphs_represented
FROM uniform_resource ur
LEFT JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
WHERE ur.created_at >= datetime('now', '-30 days')
GROUP BY ur.nature
ORDER BY relationship_coverage_percent DESC;
```

### Relationship Strength Assessment
```sql
-- Evaluate relationship quality through elaboration completeness
SELECT 
    ure.graph_name,
    ure.nature,
    COUNT(*) as total_relationships,
    COUNT(CASE WHEN ure.elaboration IS NOT NULL THEN 1 END) as relationships_with_metadata,
    ROUND(COUNT(CASE WHEN ure.elaboration IS NOT NULL THEN 1 END) * 100.0 / COUNT(*), 2) as metadata_completeness_percent,
    AVG(LENGTH(ure.elaboration)) as avg_metadata_length
FROM uniform_resource_edge ure
GROUP BY ure.graph_name, ure.nature
ORDER BY metadata_completeness_percent DESC;
```

*(AI note: Relationship quality is important for reliable content discovery. High-quality relationships have complete elaboration metadata and strong connections to organizational contexts.)*

## Business Intelligence Applications

### Content Collaboration Analysis
```sql
-- Identify content with the richest organizational context
SELECT 
    ur.uri,
    ur.nature as content_type,
    COUNT(DISTINCT ure.graph_name) as organizational_contexts,
    COUNT(*) as total_relationships,
    GROUP_CONCAT(DISTINCT ure.graph_name || ':' || ure.nature) as relationship_summary,
    ur.size_bytes,
    ur.created_at
FROM uniform_resource ur
JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
GROUP BY ur.uniform_resource_id
HAVING organizational_contexts >= 2  -- Content in multiple contexts
ORDER BY organizational_contexts DESC, total_relationships DESC;
```

### Organizational Network Analysis
```sql
-- Find highly connected organizational nodes across graphs
SELECT 
    ure.graph_name,
    ure.node_id as organizational_entity,
    COUNT(DISTINCT ur.uniform_resource_id) as connected_content_count,
    COUNT(DISTINCT ur.nature) as content_type_diversity,
    SUM(ur.size_bytes) as total_content_size,
    GROUP_CONCAT(DISTINCT ur.nature) as content_types
FROM uniform_resource_edge ure
JOIN uniform_resource ur ON ure.uniform_resource_id = ur.uniform_resource_id
GROUP BY ure.graph_name, ure.node_id
HAVING connected_content_count >= 5  -- Nodes with significant content
ORDER BY connected_content_count DESC;
```

### Cross-Context Content Discovery
```sql
-- Find content that bridges different organizational contexts
WITH cross_context_content AS (
    SELECT 
        ur.uniform_resource_id,
        ur.uri,
        COUNT(DISTINCT ure.graph_name) as context_count,
        GROUP_CONCAT(DISTINCT ure.graph_name) as contexts
    FROM uniform_resource ur
    JOIN uniform_resource_edge ure ON ur.uniform_resource_id = ure.uniform_resource_id
    GROUP BY ur.uniform_resource_id
    HAVING context_count > 1
)
SELECT 
    ccc.uri,
    ccc.contexts as organizational_contexts,
    ur.nature as content_type,
    ur.size_bytes,
    ur.created_at,
    COUNT(urt.uniform_resource_transform_id) as processing_extracts
FROM cross_context_content ccc
JOIN uniform_resource ur ON ccc.uniform_resource_id = ur.uniform_resource_id
LEFT JOIN uniform_resource_transform urt ON ur.uniform_resource_id = urt.uniform_resource_id
GROUP BY ccc.uniform_resource_id
ORDER BY ccc.context_count DESC, processing_extracts DESC;
```

## AI Questions This Document Should Answer

### Graph System Basics
- How does Surveilr organize content relationships?
- What is the difference between graphs and edges?
- How can content exist in multiple organizational contexts?
- What types of graphs are available in Surveilr?

### Relationship Management
- How do I find content related to a specific project?
- What content exists in multiple organizational contexts?
- How are filesystem relationships different from project relationships?
- How do I discover content through organizational connections?

### Graph Navigation
- How do I query content by organizational context?
- What's the difference between content similarity and relationship similarity?
- How do I find all deliverables for a project?
- How do I navigate from one piece of content to related content?

### Business Intelligence
- Which content has the richest organizational relationships?
- How do I analyze collaboration patterns through content relationships?
- What organizational entities have the most connected content?
- How do I identify content that bridges different business contexts?

### System Design
- How does the graph system scale with large content volumes?
- What performance considerations exist for relationship queries?
- How are relationship quality and integrity maintained?
- What indexing strategies optimize graph navigation performance?

*(AI note: When answering graph-related questions, emphasize that this system enables discovery of content through organizational meaning rather than just content similarity. Users can find documents through project membership, email context, security policies, and other business relationships.)*