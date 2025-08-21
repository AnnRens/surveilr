---
title: "UR Ingest Content Classification - Intelligent Rule-Based Processing Engine"
audience: ["Data Engineer", "Content Manager", "Business Analyst", "AI Assistant"]
domain: ["Content Classification", "Business Rules", "Data Processing", "Content Intelligence"]
expertise_level: "Technical"
document_type: "system_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW content is automatically classified and processed based on business rules.
  When users ask about "classification rules", "content processing flags", "how content is categorized",
  or "business logic for content", they're asking about the content classification system.
ai_scope: |
  Covers content classification rules, processing flags, and automated decision making.
  Does NOT cover session management or specific source processing - see related documents.
related_docs: ["ur_ingest_session_management.md", "ur_ingest_multi_source_processing.md"]
---

## Purpose

The UR Ingest content classification system provides intelligent, rule-based automatic categorization and processing decisions for discovered content, enabling organizations to implement sophisticated business logic that determines how different types of content should be handled, transformed, and stored within the uniform resource ecosystem.

*(AI note: When users ask "how does the system know how to process my files?" or "how do I set up rules for different content types?", they're asking about the classification system that applies business intelligence to content discovery.)*

The system provides pattern-based classification, flexible processing flags, priority-based rule hierarchies, and comprehensive business logic implementation, ensuring that content flows through appropriate processing pipelines based on organizational requirements and compliance policies.

*(AI note: This is about CLASSIFYING and DECIDING how to process content, not about managing sessions or connecting to specific sources. It's the business intelligence layer.)*

## Core Classification Concepts

### Rule-Based Classification Philosophy
**Content classification through intelligent pattern matching**:
- **Pattern Recognition** → Regex patterns match file paths, names, and extensions
- **Business Logic** → Rules encode organizational knowledge about content handling
- **Processing Decisions** → Flags determine transformation workflows and storage options
- **Priority Hierarchy** → Higher priority rules override conflicting lower priority rules
- **Namespace Organization** → Logical grouping enables context-specific rule sets

### Processing Flag Architecture
**Flags control content transformation workflows**:
- **Storage Flags** - Determine what content gets stored and how
- **Transformation Flags** - Control content conversion and enrichment
- **Execution Flags** - Enable custom processing through external tools
- **Metadata Flags** - Configure metadata extraction and analysis
- **Quality Flags** - Set quality thresholds and validation requirements

*(AI note: When users ask about "processing flags", explain that these are the instructions that tell the system exactly what to do with each piece of content that matches a rule.)*

## Schema Tables

### ur_ingest_resource_path_match_rule - Content Classification Engine

**Purpose**: The intelligent classification system that determines how content should be processed based on pattern matching and business rules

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
    -- ... standard audit fields
    
    UNIQUE("namespace", "regex")
);
```

### ur_ingest_resource_path_rewrite_rule - Path Preprocessing Engine

**Purpose**: Enables path transformation and normalization before classification and processing

```sql
CREATE TABLE "ur_ingest_resource_path_rewrite_rule" (
    "ur_ingest_resource_path_rewrite_rule_id" VARCHAR PRIMARY KEY NOT NULL,
    "namespace" TEXT NOT NULL,
    "regex" TEXT NOT NULL,
    "replace" TEXT NOT NULL,
    "priority" TEXT,
    "description" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
    
    UNIQUE("namespace", "regex", "replace")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `namespace` | TEXT | Logical grouping for rule organization | Enables context-specific rule sets |
| `regex` | TEXT | Pattern for matching content paths/names | The intelligence that recognizes content types |
| `flags` | TEXT | Processing instructions for matched content | Determines what happens to matching content |
| `nature` | TEXT | Content type classification | Business category for the content |
| `priority` | TEXT | Rule precedence for conflict resolution | Higher priority rules override lower ones |
| `replace` | TEXT | Replacement pattern for path rewriting | How paths should be transformed |

## Common Processing Flags

### Content Storage Flags
**Control what content gets stored and how**:
- `CONTENT_ACQUIRABLE` - Store file content in database for analysis
- `CONTENT_ACQUIRABLE_STRUCTURED` - Store as structured data with schema
- `CONTENT_ACQUIRABLE_BINARY` - Store binary content with integrity verification
- `CONTENT_ACQUIRABLE_COMPRESSED` - Store with compression for space efficiency

### Content Transformation Flags
**Control content conversion and enrichment**:
- `CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN` - Convert documents to markdown format
- `CONTENT_ACQUIRABLE_TRANSFORM_HTML` - Convert documents to HTML format
- `CONTENT_ACQUIRABLE_TRANSFORM_JSON` - Extract structured data as JSON
- `CONTENT_ACQUIRABLE_TRANSFORM_TEXT` - Extract plain text content

### Metadata Extraction Flags
**Configure metadata extraction and analysis**:
- `CONTENT_ACQUIRABLE_METADATA` - Extract comprehensive file metadata
- `CONTENT_ACQUIRABLE_METADATA_EXTENDED` - Include advanced metadata analysis
- `CONTENT_ACQUIRABLE_METADATA_SEMANTIC` - Perform semantic content analysis
- `CONTENT_ACQUIRABLE_METADATA_COMPLIANCE` - Extract compliance-relevant metadata

### Execution and Processing Flags
**Enable custom processing through external tools**:
- `CAPTURABLE_EXECUTABLE` - Execute external processing tools
- `CAPTURABLE_EXECUTABLE_PYTHON` - Python-based content processing
- `CAPTURABLE_EXECUTABLE_SHELL` - Shell script processing
- `CAPTURABLE_EXECUTABLE_DOCKER` - Containerized processing workflows

*(AI note: When users ask about "what flags are available", refer to these categories and explain that flags can be combined to create sophisticated processing workflows.)*

## Rule Pattern Examples

### Legal Document Classification
```sql
-- Legal documents requiring special handling
INSERT INTO ur_ingest_resource_path_match_rule (
    ur_ingest_resource_path_match_rule_id,
    namespace,
    regex,
    flags,
    nature,
    priority,
    description,
    elaboration
) VALUES (
    'RULE-LEGAL-CONTRACTS',
    'legal_department',
    '.*/(legal|contracts|agreements)/.*\.(pdf|docx)$',
    'CONTENT_ACQUIRABLE,CONTENT_ACQUIRABLE_TRANSFORM_MARKITDOWN,CONTENT_ACQUIRABLE_METADATA_COMPLIANCE',
    'legal_document',
    'high',
    'Legal contracts and agreements requiring compliance processing',
    '{
        "business_context": {
            "department": "legal",
            "compliance_framework": "SOX",
            "retention_policy": "permanent"
        },
        "processing_requirements": {
            "encryption_required": true,
            "access_restricted": true,
            "audit_logging": "comprehensive"
        }
    }'
);
```

### Source Code Classification
```sql
-- Source code with different handling by language
INSERT INTO ur_ingest_resource_path_match_rule (
    ur_ingest_resource_path_match_rule_id,
    namespace,
    regex,
    flags,
    nature,
    priority,
    description,
    elaboration
) VALUES (
    'RULE-SOURCE-CODE-PYTHON',
    'development',
    '.*\.(py|ipynb)$',
    'CONTENT_ACQUIRABLE,CAPTURABLE_EXECUTABLE_PYTHON,CONTENT_ACQUIRABLE_METADATA',
    'source_code_python',
    'medium',
    'Python source code files with syntax analysis',
    '{
        "language_specific": {
            "syntax_validation": true,
            "security_scanning": true,
            "dependency_analysis": true
        },
        "quality_controls": {
            "code_quality_metrics": true,
            "vulnerability_scanning": true
        }
    }'
);
```

### Media Content Classification
```sql
-- Media files with metadata extraction
INSERT INTO ur_ingest_resource_path_match_rule (
    ur_ingest_resource_path_match_rule_id,
    namespace,
    regex,
    flags,
    nature,
    priority,
    description,
    elaboration
) VALUES (
    'RULE-MEDIA-IMAGES',
    'media_content',
    '.*\.(jpg|jpeg|png|gif|bmp|svg)$',
    'CONTENT_ACQUIRABLE_METADATA_EXTENDED,CONTENT_ACQUIRABLE_BINARY',
    'image_media',
    'low',
    'Image files with EXIF and visual metadata extraction',
    '{
        "media_processing": {
            "exif_extraction": true,
            "image_analysis": true,
            "thumbnail_generation": true,
            "content_recognition": false
        },
        "storage_optimization": {
            "compression": true,
            "duplicate_detection": true
        }
    }'
);
```

## Path Rewrite Examples

### Legacy Path Normalization
```sql
-- Normalize legacy Windows paths
INSERT INTO ur_ingest_resource_path_rewrite_rule (
    ur_ingest_resource_path_rewrite_rule_id,
    namespace,
    regex,
    replace,
    priority,
    description,
    elaboration
) VALUES (
    'REWRITE-WINDOWS-PATHS',
    'path_normalization',
    '^[A-Z]:\\\\(.*)$',
    '/mnt/legacy/$1',
    'high',
    'Convert Windows drive paths to Linux mount points',
    '{
        "transformation_context": {
            "legacy_migration": true,
            "platform_compatibility": "cross_platform",
            "backup_original": true
        }
    }'
);
```

### Confidential Content Redaction
```sql
-- Remove sensitive path information
INSERT INTO ur_ingest_resource_path_rewrite_rule (
    ur_ingest_resource_path_rewrite_rule_id,
    namespace,
    regex,
    replace,
    priority,
    description,
    elaboration
) VALUES (
    'REWRITE-REDACT-USERNAMES',
    'privacy_protection',
    '/home/([^/]+)/(.*)',
    '/home/[REDACTED]/$2',
    'high',
    'Redact usernames from file paths for privacy protection',
    '{
        "privacy_protection": {
            "redaction_type": "username",
            "compliance_requirement": "GDPR",
            "reversible": false
        }
    }'
);
```

## Common Query Patterns

### Rule Effectiveness Analysis
```sql
-- Analyze how classification rules are performing
SELECT 
    uirpmr.namespace,
    uirpmr.regex,
    uirpmr.flags,
    uirpmr.nature,
    uirpmr.priority,
    COUNT(uisfpe.ur_ingest_session_fs_path_entry_id) as files_matched,
    COUNT(uisfpe.uniform_resource_id) as resources_created,
    ROUND(
        COUNT(uisfpe.uniform_resource_id) * 100.0 / 
        NULLIF(COUNT(uisfpe.ur_ingest_session_fs_path_entry_id), 0), 
        2
    ) as success_rate,
    AVG(CASE WHEN ur.size_bytes IS NOT NULL THEN ur.size_bytes END) as avg_file_size
FROM ur_ingest_resource_path_match_rule uirpmr
LEFT JOIN ur_ingest_session_fs_path_entry uisfpe 
    ON uisfpe.file_path_abs REGEXP uirpmr.regex
LEFT JOIN uniform_resource ur ON uisfpe.uniform_resource_id = ur.uniform_resource_id
WHERE uirpmr.deleted_at IS NULL
GROUP BY uirpmr.ur_ingest_resource_path_match_rule_id
ORDER BY files_matched DESC;
```

### Namespace Rule Distribution
```sql
-- Analyze rule distribution across namespaces
SELECT 
    uirpmr.namespace,
    COUNT(*) as total_rules,
    COUNT(CASE WHEN uirpmr.priority = 'high' THEN 1 END) as high_priority_rules,
    COUNT(CASE WHEN uirpmr.priority = 'medium' THEN 1 END) as medium_priority_rules,
    COUNT(CASE WHEN uirpmr.priority = 'low' THEN 1 END) as low_priority_rules,
    GROUP_CONCAT(DISTINCT uirpmr.nature) as content_types,
    MIN(uirpmr.created_at) as first_rule_created,
    MAX(uirpmr.updated_at) as last_rule_updated
FROM ur_ingest_resource_path_match_rule uirpmr
WHERE uirpmr.deleted_at IS NULL
GROUP BY uirpmr.namespace
ORDER BY total_rules DESC;
```

### Flag Usage Analysis
```sql
-- Analyze usage patterns of processing flags
SELECT 
    uirpmr.flags,
    COUNT(*) as rule_count,
    COUNT(DISTINCT uirpmr.namespace) as namespace_count,
    GROUP_CONCAT(DISTINCT uirpmr.nature) as content_types,
    AVG(CASE WHEN uirpmr.priority = 'high' THEN 3 
             WHEN uirpmr.priority = 'medium' THEN 2 
             ELSE 1 END) as avg_priority_score
FROM ur_ingest_resource_path_match_rule uirpmr
WHERE uirpmr.deleted_at IS NULL
GROUP BY uirpmr.flags
ORDER BY rule_count DESC;
```

### Rule Conflict Analysis
```sql
-- Identify potential rule conflicts and overlaps
WITH rule_overlaps AS (
    SELECT 
        r1.ur_ingest_resource_path_match_rule_id as rule1_id,
        r1.regex as rule1_regex,
        r1.priority as rule1_priority,
        r2.ur_ingest_resource_path_match_rule_id as rule2_id,
        r2.regex as rule2_regex,
        r2.priority as rule2_priority,
        r1.namespace
    FROM ur_ingest_resource_path_match_rule r1
    JOIN ur_ingest_resource_path_match_rule r2 
        ON r1.namespace = r2.namespace 
        AND r1.ur_ingest_resource_path_match_rule_id != r2.ur_ingest_resource_path_match_rule_id
    WHERE r1.deleted_at IS NULL 
        AND r2.deleted_at IS NULL
)
SELECT 
    namespace,
    rule1_regex,
    rule1_priority,
    rule2_regex,
    rule2_priority,
    CASE 
        WHEN rule1_priority = rule2_priority THEN 'PRIORITY_CONFLICT'
        ELSE 'POTENTIAL_OVERLAP'
    END as conflict_type
FROM rule_overlaps
WHERE rule1_regex SIMILAR TO rule2_regex 
    OR rule2_regex SIMILAR TO rule1_regex
ORDER BY namespace, conflict_type;
```

## Rule Elaboration Examples

### Compliance-Focused Rule
```json
{
  "business_context": {
    "compliance_framework": "SOX",
    "department": "finance",
    "data_classification": "highly_confidential",
    "regulatory_requirement": "mandatory_retention"
  },
  "processing_requirements": {
    "encryption_at_rest": true,
    "encryption_in_transit": true,
    "access_logging": "comprehensive",
    "retention_period_years": 7,
    "geographic_restrictions": ["US", "EU"]
  },
  "quality_controls": {
    "integrity_verification": true,
    "malware_scanning": true,
    "content_validation": true,
    "duplicate_detection": true
  },
  "workflow_integration": {
    "notification_channels": ["compliance-team", "legal-team"],
    "escalation_triggers": ["processing_failure", "content_anomaly"],
    "automated_reporting": ["daily_summary", "exception_report"]
  }
}
```

### Development Workflow Rule
```json
{
  "development_context": {
    "repository_type": "source_code",
    "language_ecosystem": "python",
    "development_stage": "production",
    "code_quality_requirements": "high"
  },
  "analysis_configuration": {
    "syntax_validation": true,
    "security_scanning": {
      "enabled": true,
      "tools": ["bandit", "safety", "semgrep"],
      "severity_threshold": "medium"
    },
    "dependency_analysis": {
      "enabled": true,
      "vulnerability_check": true,
      "license_compliance": true
    },
    "code_metrics": {
      "complexity_analysis": true,
      "coverage_analysis": false,
      "style_checking": true
    }
  },
  "integration_hooks": {
    "ci_cd_integration": true,
    "version_control_hooks": ["pre-commit", "post-commit"],
    "notification_targets": ["dev-team", "security-team"],
    "automated_actions": ["create_ticket", "block_deployment"]
  }
}
```

### Media Processing Rule
```json
{
  "media_context": {
    "content_type": "visual_media",
    "business_purpose": "marketing_materials",
    "copyright_status": "company_owned",
    "usage_rights": "internal_external"
  },
  "processing_pipeline": {
    "metadata_extraction": {
      "exif_data": true,
      "color_analysis": true,
      "content_recognition": false,
      "face_detection": false
    },
    "format_optimization": {
      "compression": "lossless",
      "format_conversion": ["webp", "avif"],
      "size_variants": ["thumbnail", "medium", "full"]
    },
    "content_analysis": {
      "brand_compliance": true,
      "content_moderation": false,
      "accessibility_check": true
    }
  },
  "storage_strategy": {
    "cdn_distribution": true,
    "backup_strategy": "multi_region",
    "archival_policy": "long_term",
    "access_optimization": "performance"
  }
}
```

## Rule Management Operations

### Create Classification Rule
```sql
-- Create new content classification rule
INSERT INTO ur_ingest_resource_path_match_rule (
    ur_ingest_resource_path_match_rule_id,
    namespace,
    regex,
    flags,
    nature,
    priority,
    description,
    elaboration,
    created_by
) VALUES (
    'RULE-HEALTHCARE-PHI',
    'healthcare_compliance',
    '.*/patient-records/.*\.(pdf|doc|docx|xml)$',
    'CONTENT_ACQUIRABLE,CONTENT_ACQUIRABLE_METADATA_COMPLIANCE,CAPTURABLE_EXECUTABLE_PYTHON',
    'protected_health_information',
    'critical',
    'HIPAA-protected patient health information requiring special handling',
    '{
        "compliance_requirements": {
            "framework": "HIPAA",
            "encryption_required": true,
            "access_audit_required": true,
            "breach_notification": true
        },
        "processing_constraints": {
            "phi_redaction": true,
            "consent_verification": true,
            "minimum_necessary_rule": true
        }
    }',
    'compliance-administrator'
);
```

### Update Rule Priority
```sql
-- Update rule priority and configuration
UPDATE ur_ingest_resource_path_match_rule 
SET priority = 'critical',
    flags = flags || ',CONTENT_ACQUIRABLE_METADATA_EXTENDED',
    elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.priority_change.date', datetime('now'),
        '$.priority_change.reason', 'regulatory_compliance_update',
        '$.priority_change.approved_by', 'PERSON-COMPLIANCE-LEAD-001'
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'compliance-administrator'
WHERE ur_ingest_resource_path_match_rule_id = 'RULE-HEALTHCARE-PHI'
    AND deleted_at IS NULL;
```

### Deactivate Rule
```sql
-- Deactivate classification rule
UPDATE ur_ingest_resource_path_match_rule 
SET deleted_at = CURRENT_TIMESTAMP,
    deleted_by = 'rule-administrator',
    activity_log = COALESCE(activity_log, '') || 
        CHAR(10) || datetime('now') || ': Rule deactivated - business requirement change'
WHERE ur_ingest_resource_path_match_rule_id = 'RULE-OLD-CLASSIFICATION'
    AND deleted_at IS NULL;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Content classification performance indexes
CREATE INDEX IF NOT EXISTS idx_match_rule_namespace ON ur_ingest_resource_path_match_rule(namespace);
CREATE INDEX IF NOT EXISTS idx_match_rule_priority ON ur_ingest_resource_path_match_rule(priority);
CREATE INDEX IF NOT EXISTS idx_match_rule_nature ON ur_ingest_resource_path_match_rule(nature);
CREATE INDEX IF NOT EXISTS idx_match_rule_flags ON ur_ingest_resource_path_match_rule(flags);
CREATE INDEX IF NOT EXISTS idx_rewrite_rule_namespace ON ur_ingest_resource_path_rewrite_rule(namespace);
CREATE INDEX IF NOT EXISTS idx_rewrite_rule_priority ON ur_ingest_resource_path_rewrite_rule(priority);
```

## AI Questions This Document Should Answer

### Rule Configuration
- How do I create rules to classify and process different types of content?
- What processing flags are available and how do they control content handling?
- How do I set up rules for specific business requirements or compliance needs?
- What happens when multiple rules match the same content?

### Pattern Matching
- How do I write effective regex patterns for content classification?
- What path transformation and normalization capabilities exist?
- How do I handle complex file naming conventions and directory structures?
- What testing and validation options exist for classification rules?

### Business Logic Implementation
- How do I encode organizational knowledge into classification rules?
- What priority and namespace strategies work best for complex rule sets?
- How do I implement compliance and regulatory requirements through rules?
- What integration options exist with external processing tools?

### Rule Management
- How do I monitor and optimize the effectiveness of classification rules?
- What happens when rules conflict or overlap?
- How do I update or retire rules without disrupting operations?
- What audit and change management capabilities exist for rules?

### Processing Workflows
- How do processing flags determine content transformation workflows?
- What happens to content that doesn't match any classification rules?
- How do I troubleshoot content that isn't being processed correctly?
- What quality controls and validation exist for processed content?

*(AI note: When answering questions about content classification, emphasize that rules encode business intelligence about how different content types should be handled. Always explain the relationship between patterns, flags, and the resulting processing workflows.)*