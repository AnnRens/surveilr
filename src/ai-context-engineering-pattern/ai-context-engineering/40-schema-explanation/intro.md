---
title: "Surveilr Schema Architecture: SQL-Centric Evidence Management"
audience: ["Data Engineer", "Backend Developer", "Technical Architect"]
domain: ["Database", "Architecture", "Compliance"]
expertise_level: "Technical"
document_type: "schema_overview"
retrieval_priority: high
version: "v1.0"
---

## Purpose

Surveilr's schema architecture implements a SQL-centric approach to evidence management, compliance tracking, and organizational governance. The schema is designed around core principles of evidence immutability, relationship transparency, and audit completeness.

All evidence and operational data is stored using standard SQLite schemas that can be queried, analyzed, and integrated using any SQL-compatible tool or programming language.

## Schema Design Philosophy

### Evidence-First Design
Every digital artifact becomes a `uniform_resource` with:
- **Immutable identification** via SHA-256 content digests
- **Rich metadata** preserving context and provenance  
- **Standardized categorization** by nature and processing state
- **Relationship mapping** connecting evidence across sources

### Orchestration-Driven Processing
All evidence processing follows orchestration patterns:
- **Session-based execution** with complete audit trails
- **State transition tracking** for debugging and compliance
- **Issue management** for systematic error handling
- **Multi-step workflows** with dependency management

### Party-Centric Identity
All entities use a unified party model:
- **Polymorphic design** supporting persons, organizations, systems
- **Flexible relationships** enabling complex organizational structures
- **Multi-tenant support** through party-based access control
- **Device attribution** linking evidence to collection sources

### Notebook-Enabled Automation
Programmable compliance through executable notebooks:
- **Multi-kernel support** for SQL, Python, Shell, AI prompts
- **Governance integration** with policy-driven execution
- **State management** for stateful operations
- **Parameter support** for dynamic, reusable automation

## Core Schema Domains

### Evidence Management (`uniform_resource` ecosystem)
- `uniform_resource` - Core evidence registry
- `uniform_resource_transform` - Evidence processing lineage
- `ur_ingest_session*` - Evidence collection coordination
- `device` - Evidence collection sources

### Process Orchestration (`orchestration_*` ecosystem)  
- `orchestration_session` - Workflow coordination
- `orchestration_session_entry` - Individual processing steps
- `orchestration_session_exec` - Execution tracking
- `orchestration_session_state` - State transitions
- `orchestration_session_issue` - Error management

### Identity & Organization (`party*`, `organization*`, `person*` ecosystem)
- `party` - Universal identity management
- `party_relation` - Relationship networks
- `organization` - Business entity details  
- `person` - Individual identity details
- `organization_role` - Role-based access control
- `device_party_relationship` - Multi-tenant device access

### Programmable Automation (`code_notebook*` ecosystem)
- `code_notebook_kernel` - Execution environments
- `code_notebook_cell` - Executable automation units
- `code_notebook_state` - Execution state tracking
- `assurance_schema` - Data quality validation

## Key Schema Patterns

### Elaboration Pattern
Most entities include an `elaboration` JSON field for:
```sql
"elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL)
```
This provides:
- **Extensible metadata** without schema changes
- **Context preservation** for AI and human analysis
- **Configuration storage** for operational parameters
- **Integration data** for external system connections

### Governance Pattern
Critical entities include `governance` JSON fields for:
```sql  
"governance" TEXT CHECK(json_valid(governance) OR governance IS NULL)
```
This enables:
- **Policy enforcement** through declarative rules
- **Access control** with permission specifications
- **Execution limits** for resource management
- **Compliance requirements** embedded in data

### Audit Pattern
All entities include standard audit fields:
```sql
"created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
"created_by" TEXT DEFAULT 'UNKNOWN',
"updated_at" TIMESTAMPTZ,
"updated_by" TEXT,
"deleted_at" TIMESTAMPTZ,
"deleted_by" TEXT,
"activity_log" TEXT
```
This provides:
- **Complete change tracking** for compliance requirements
- **User attribution** for accountability
- **Soft deletion** preserving audit history
- **Activity logging** for operational intelligence

### Relationship Pattern
Foreign key relationships use consistent patterns:
```sql
FOREIGN KEY("parent_id") REFERENCES "parent_table"("parent_id")
```
With supporting indexes:
```sql
CREATE INDEX "idx_table__parent_id" ON "table"("parent_id")
```
This ensures:
- **Referential integrity** across all evidence
- **Query performance** for relationship traversals
- **Cascading operations** where appropriate
- **Join optimization** for analytical queries

## Schema Integration Points

### Evidence to Identity
```sql
-- Link evidence to collecting parties
SELECT ur.uri, p.party_name 
FROM uniform_resource ur
JOIN device d ON ur.device_id = d.device_id
JOIN device_party_relationship dpr ON d.device_id = dpr.device_id
JOIN party p ON dpr.party_id = p.party_id;
```

### Orchestration to Evidence
```sql
-- Track evidence processing workflows
SELECT ur.uri, os.orchestration_session_id, ose.ingest_src
FROM uniform_resource ur
JOIN orchestration_session_entry ose ON ur.uri LIKE '%' || ose.ingest_src || '%'
JOIN orchestration_session os ON ose.session_id = os.orchestration_session_id;
```

### Automation to Compliance
```sql
-- Link notebook executions to compliance outcomes
SELECT cnc.notebook_name, cns.to_state, 
       json_extract(cns.transition_result, '$.compliance_status') as status
FROM code_notebook_cell cnc
JOIN code_notebook_state cns ON cnc.code_notebook_cell_id = cns.code_notebook_cell_id
WHERE cnc.notebook_name LIKE '%Compliance%';
```

## Schema Evolution and Extensibility

### JSON Field Usage
Extensible metadata through JSON fields:
- **Schema validation** using `json_valid()` constraints
- **Structured queries** with `json_extract()` functions
- **Array operations** with `json_each()` for collections
- **Merge operations** for configuration updates

### ULID Primary Keys
Universally Unique Lexicographically Sortable Identifiers:
- **Time-ordered** for natural chronological sorting
- **Globally unique** supporting distributed deployments
- **Base32 encoded** for URL and filename safety
- **126-bit randomness** preventing collision attacks

### Soft Deletion Pattern
Logical deletion preserving audit trails:
- **deleted_at** timestamp marking deletion time
- **deleted_by** user attribution for deletion
- **Query filtering** excluding deleted records by default
- **Recovery capability** through deleted_at reset

## Performance Considerations

### Indexing Strategy
- **Primary keys** on all entity identifiers
- **Foreign key indexes** for relationship traversals
- **Composite indexes** for common query patterns
- **JSON indexes** for frequently queried metadata

### Query Optimization
- **Selective queries** using nature and device filters
- **Time-range filtering** using created_at constraints
- **Join optimization** through proper foreign key usage
- **Aggregation efficiency** with appropriate grouping

### Storage Efficiency
- **Content deduplication** via content digest uniqueness
- **Metadata compression** through JSON field usage
- **Archive strategies** for historical evidence
- **Partitioning options** for large-scale deployments

## AI Questions This Document Should Answer

- How does Surveilr's schema support evidence immutability and audit trails?
- What are the core schema domains and their relationships?
- How does the elaboration pattern provide schema extensibility?
- What indexing strategies optimize Surveilr query performance?
- How do foreign key relationships enable evidence correlation?
- What role does the party model play in multi-tenant architecture?
- How are orchestration workflows tracked through schema entities?
- What patterns support programmable compliance through notebooks?
- How does the governance pattern enable policy enforcement?
- What makes Surveilr's schema AI-native and analysis-friendly?