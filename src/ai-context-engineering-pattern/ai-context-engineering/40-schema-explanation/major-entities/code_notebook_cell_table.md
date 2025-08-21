---
title: "Schema: code_notebook_cell Table - Executable Code Units"
audience: ["Software Engineer", "DevOps Engineer", "Automation Specialist", "AI Assistant"]
domain: ["Automation", "Code Storage", "Version Control", "Governance"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This table stores individual units of executable code that form automation workflows.
  When users ask about "code cells", "automation scripts", "executable code", or 
  "notebook code", they're asking about code_notebook_cell.
ai_scope: |
  Covers executable code storage with version control and governance.
  Does NOT cover execution results or state management - see code_notebook_state.md.
related_tables: ["code_notebook_kernel", "code_notebook_state", "assurance_schema"]
---

## Purpose

The `code_notebook_cell` table stores individual units of executable code that form the building blocks of automated workflows, with complete version control and governance. Each cell represents a specific automation task or data processing operation that can be executed independently or as part of larger workflows.

*(AI note: When users ask about "automation code", "scripts", or "notebook cells", they're asking about the executable code stored in this table. Each cell is a self-contained piece of code with its own governance and execution policies.)*

Code cells provide content-based versioning, parameterization capabilities, and comprehensive governance controls, enabling reliable, auditable automation workflows across multiple programming languages.

*(AI note: Cells contain the actual executable code, while kernels (see code_notebook_kernel.md) define HOW to execute that code. Think of cells as "scripts" and kernels as "interpreters".)*

## Table Schema

```sql
CREATE TABLE "code_notebook_cell" (
    "code_notebook_cell_id" VARCHAR PRIMARY KEY NOT NULL,
    "notebook_kernel_id" VARCHAR NOT NULL,
    "notebook_name" TEXT NOT NULL,
    "cell_name" TEXT NOT NULL,
    "cell_governance" TEXT CHECK(json_valid(cell_governance) OR cell_governance IS NULL),
    "interpretable_code" TEXT NOT NULL,
    "interpretable_code_hash" TEXT NOT NULL,
    "description" TEXT,
    "arguments" TEXT CHECK(json_valid(arguments) OR arguments IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    
    FOREIGN KEY("notebook_kernel_id") REFERENCES "code_notebook_kernel"("code_notebook_kernel_id"),
    UNIQUE("notebook_name", "cell_name", "interpretable_code_hash")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `code_notebook_cell_id` | VARCHAR | Primary key for the cell | Use for execution tracking and state management |
| `notebook_kernel_id` | VARCHAR | Links to execution environment | Determines which language/kernel executes this code |
| `notebook_name` | TEXT | Logical grouping of related cells | "Workflow name" or "project name" for organization |
| `cell_name` | TEXT | Unique identifier within notebook | "Function name" or "step name" within workflow |
| `cell_governance` | TEXT | JSON execution policies and controls | Security, scheduling, and resource governance |
| `interpretable_code` | TEXT | The actual executable code | Source code in kernel's language (SQL, Python, etc.) |
| `interpretable_code_hash` | TEXT | Content-based version identifier | Automatic versioning - same code = same hash |
| `description` | TEXT | Human-readable cell purpose | What this automation step accomplishes |
| `arguments` | TEXT | JSON parameter schema and defaults | Input parameters for dynamic execution |
| `created_at` | TIMESTAMPTZ | When this cell version was created | Code versioning timestamp |
| `activity_log` | TEXT | Cell modification and usage history | Audit trail for code changes |

*(AI note: The interpretable_code_hash provides automatic version control. When code changes, a new hash is generated, creating a new version of the cell while preserving the old version.)*

## Code Organization Concepts

### Notebook-Based Organization
**Notebooks** group related cells into logical workflows:
- **Compliance Automation**: Cells for regulatory checks and reporting
- **Security Monitoring**: Cells for threat detection and response
- **Data Processing**: Cells for ETL and transformation workflows
- **System Administration**: Cells for maintenance and monitoring tasks

### Cell Naming Patterns
**Descriptive cell names** indicate purpose and execution order:
- `data_collection_filesystem` - Collect files from filesystem
- `validation_compliance_sox` - Validate SOX compliance requirements
- `transform_markdown_to_json` - Convert markdown to structured JSON
- `report_security_summary` - Generate security status report

*(AI note: When users ask about "finding specific automation", use notebook_name and cell_name to locate relevant code. The combination provides hierarchical organization.)*

## Cell Governance Configuration

### Basic Governance Structure
```json
{
  "execution_policy": {
    "execution_timeout": 300,
    "max_memory_mb": 1024,
    "max_cpu_percent": 80,
    "network_access": false,
    "file_write_access": false
  },
  "scheduling": {
    "interval": "daily",
    "time": "02:00",
    "timezone": "UTC",
    "retry_on_failure": true,
    "max_retries": 3
  },
  "dependencies": {
    "prerequisite_cells": ["data_collection", "validation_setup"],
    "required_resources": ["uniform_resource", "device"],
    "external_services": ["compliance_api"]
  },
  "compliance_requirements": {
    "audit_logging": true,
    "data_retention": "7_years",
    "encryption_required": true,
    "approval_required": false,
    "compliance_frameworks": ["SOX", "HIPAA"]
  }
}
```

### Security Governance Examples

#### High-Security Cell (Compliance)
```json
{
  "security_level": "high",
  "execution_timeout": 300,
  "max_memory_mb": 512,
  "dependencies": ["compliance_database_connection"],
  "idempotent": true,
  "parallel_execution": false,
  "retry_count": 3,
  "alert_on_failure": true,
  "audit_required": true,
  "allowed_targets": ["production"]
}
```

#### Development Cell (Testing)
```json
{
  "security_level": "low",
  "execution_timeout": 60,
  "max_memory_mb": 256,
  "parallel_execution": true,
  "cache_results": false,
  "allowed_targets": ["development", "testing"],
  "approval_required": false
}
```

## Parameter Schema and Examples

### Parameter Definition Structure
```json
{
  "parameters": {
    "table_name": {
      "type": "string",
      "required": true,
      "description": "Target table for analysis",
      "validation": "^[a-zA-Z_][a-zA-Z0-9_]*$"
    },
    "date_range_days": {
      "type": "integer",
      "required": false,
      "default": 30,
      "minimum": 1,
      "maximum": 365,
      "description": "Number of days to analyze"
    },
    "compliance_frameworks": {
      "type": "array",
      "items": {"type": "string", "enum": ["SOX", "HIPAA", "GDPR", "PCI"]},
      "required": false,
      "default": ["SOX"],
      "description": "Compliance frameworks to validate against"
    }
  }
}
```

### Parameter Usage in Code
```sql
-- SQL cell with parameterization
SELECT 
    COUNT(*) as total_records,
    COUNT(CASE WHEN encrypted = true THEN 1 END) as encrypted_records,
    ROUND(COUNT(CASE WHEN encrypted = true THEN 1 END) * 100.0 / COUNT(*), 2) as encryption_rate
FROM {table_name}
WHERE created_at >= date('now', '-{date_range_days} days')
    AND compliance_framework IN ({compliance_frameworks});
```

## Common Query Patterns

### Cell Discovery and Organization
```sql
-- Find cells by notebook and purpose
SELECT 
    cnc.notebook_name,
    cnc.cell_name,
    cnc.description,
    cnk.kernel_name,
    cnc.created_at,
    cnc.updated_at,
    json_extract(cnc.cell_governance, '$.security_level') as security_level
FROM code_notebook_cell cnc
JOIN code_notebook_kernel cnk ON cnc.notebook_kernel_id = cnk.code_notebook_kernel_id
WHERE cnc.notebook_name LIKE '%compliance%'
    AND cnc.deleted_at IS NULL
ORDER BY cnc.notebook_name, cnc.cell_name;
```

### Version Control Analysis
```sql
-- Track cell version history
SELECT 
    notebook_name,
    cell_name,
    interpretable_code_hash,
    COUNT(*) as version_count,
    MIN(created_at) as first_version,
    MAX(created_at) as latest_version,
    GROUP_CONCAT(DISTINCT created_by) as contributors
FROM code_notebook_cell
WHERE deleted_at IS NULL
GROUP BY notebook_name, cell_name
ORDER BY version_count DESC;
```

### Governance Policy Analysis
```sql
-- Analyze governance policies across cells
SELECT 
    json_extract(cell_governance, '$.security_level') as security_level,
    json_extract(cell_governance, '$.execution_timeout') as timeout_seconds,
    json_extract(cell_governance, '$.audit_required') as audit_required,
    COUNT(*) as cell_count,
    GROUP_CONCAT(DISTINCT notebook_name) as notebooks
FROM code_notebook_cell
WHERE cell_governance IS NOT NULL
    AND deleted_at IS NULL
GROUP BY security_level, timeout_seconds, audit_required
ORDER BY cell_count DESC;
```

### Parameter Usage Statistics
```sql
-- Find most parameterized cells
SELECT 
    cnc.notebook_name,
    cnc.cell_name,
    cnc.description,
    json_extract(cnc.arguments, '$.parameters') as parameter_schema,
    LENGTH(json_extract(cnc.arguments, '$.parameters')) as parameter_complexity,
    cnc.created_at
FROM code_notebook_cell cnc
WHERE cnc.arguments IS NOT NULL
    AND json_extract(cnc.arguments, '$.parameters') IS NOT NULL
    AND cnc.deleted_at IS NULL
ORDER BY parameter_complexity DESC;
```

## Code Examples by Kernel Type

### SQL Cell Example
```sql
-- Compliance: Disk Encryption Policy Check
SELECT 
  CASE 
    WHEN EXISTS (
      SELECT 1 FROM disk_encryption 
      WHERE user_uuid IS NOT '' AND filevault_status = 'on'
      LIMIT 1
    ) THEN 'COMPLIANT'
    ELSE 'NON_COMPLIANT'
  END AS encryption_policy_status,
  COUNT(*) as total_devices,
  COUNT(CASE WHEN filevault_status = 'on' THEN 1 END) as encrypted_devices
FROM disk_encryption;
```

### Python Cell Example
```python
# Data Analysis: Transaction Analysis
import pandas as pd
import numpy as np

# Process extracted transaction data
df = pd.read_sql("""
    SELECT transaction_id, amount, currency, timestamp 
    FROM financial_transactions 
    WHERE created_at >= date('now', '-{days} days')
""", connection)

# Perform analysis
analysis_result = df.groupby('currency').agg({
    'amount': ['sum', 'mean', 'count'],
    'transaction_id': 'nunique'
})

# Return results as JSON
print(analysis_result.to_json())
```

### Shell Cell Example
```bash
#!/bin/bash
# System Administration: Log Rotation and Cleanup

# Check disk space
DISK_USAGE=$(df /var/logs | tail -1 | awk '{print $5}' | sed 's/%//')

if [ $DISK_USAGE -gt 80 ]; then
    echo "High disk usage detected: ${DISK_USAGE}%"
    
    # Compress old logs
    find /var/logs -name "*.log" -mtime +7 -exec gzip {} \;
    
    # Remove compressed logs older than 30 days  
    find /var/logs -name "*.log.gz" -mtime +30 -delete
    
    echo "Log cleanup completed"
else
    echo "Disk usage normal: ${DISK_USAGE}%"
fi
```

## Cell Lifecycle Management

### Cell Creation
```sql
-- Create a new automation cell
INSERT INTO code_notebook_cell (
    code_notebook_cell_id,
    notebook_kernel_id,
    notebook_name,
    cell_name,
    interpretable_code,
    interpretable_code_hash,
    description,
    arguments,
    cell_governance
) VALUES (
    'cell-compliance-encryption-check',
    'kernel-sql',
    'Compliance Monitoring',
    'disk_encryption_check',
    'SELECT CASE WHEN EXISTS(...) THEN ''COMPLIANT'' ELSE ''NON_COMPLIANT'' END...',
    'sha256-hash-of-code',
    'Validates disk encryption compliance across all monitored devices',
    '{"parameters": {"compliance_threshold": {"type": "number", "default": 95.0}}}',
    '{"security_level": "high", "audit_required": true, "compliance_frameworks": ["SOX"]}'
);
```

### Cell Version Updates
```sql
-- Create new version when code changes
INSERT INTO code_notebook_cell (
    code_notebook_cell_id,
    notebook_kernel_id,
    notebook_name,
    cell_name,
    interpretable_code,
    interpretable_code_hash,
    description,
    arguments,
    cell_governance,
    created_by
) 
SELECT 
    'cell-compliance-encryption-check-v2',
    notebook_kernel_id,
    notebook_name,
    cell_name,
    'UPDATED_CODE_HERE',  -- New code version
    'new-sha256-hash',    -- New hash for new code
    description,
    arguments,
    cell_governance,
    'developer-name'
FROM code_notebook_cell 
WHERE cell_name = 'disk_encryption_check' 
    AND notebook_name = 'Compliance Monitoring'
    AND deleted_at IS NULL
ORDER BY created_at DESC LIMIT 1;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Core performance indexes for code_notebook_cell
CREATE INDEX IF NOT EXISTS idx_cnc_notebook_name ON code_notebook_cell(notebook_name);
CREATE INDEX IF NOT EXISTS idx_cnc_cell_name ON code_notebook_cell(cell_name);
CREATE INDEX IF NOT EXISTS idx_cnc_kernel_id ON code_notebook_cell(notebook_kernel_id);
CREATE INDEX IF NOT EXISTS idx_cnc_code_hash ON code_notebook_cell(interpretable_code_hash);
CREATE INDEX IF NOT EXISTS idx_cnc_created_at ON code_notebook_cell(created_at);
CREATE INDEX IF NOT EXISTS idx_cnc_notebook_cell ON code_notebook_cell(notebook_name, cell_name);
```

## Cell Discovery Views

### Latest Cell Versions
```sql
-- View showing most recent version of each cell
CREATE VIEW code_notebook_cell_latest AS
SELECT * FROM (
    SELECT *,
           ROW_NUMBER() OVER(PARTITION BY notebook_name, cell_name 
                            ORDER BY COALESCE(updated_at, created_at) DESC) as rn
    FROM code_notebook_cell
    WHERE deleted_at IS NULL
) WHERE rn = 1;
```

### Cell Version History
```sql
-- View showing all versions with counts
CREATE VIEW code_notebook_cell_versions AS
SELECT 
    notebook_name, 
    cell_name, 
    COUNT(*) OVER(PARTITION BY notebook_name, cell_name) as total_versions,
    ROW_NUMBER() OVER(PARTITION BY notebook_name, cell_name ORDER BY created_at) as version_number,
    interpretable_code_hash,
    created_at,
    updated_at,
    created_by
FROM code_notebook_cell
WHERE deleted_at IS NULL;
```

## AI Questions This Document Should Answer

### Cell Basics
- What is a code notebook cell and how is it used?
- How do cells relate to kernels and execution environments?
- What types of automation can be built with notebook cells?
- How are cells organized into notebooks and workflows?

### Code Management
- How does version control work for notebook cells?
- How do I find specific automation code or scripts?
- What happens when I modify existing cell code?
- How are cell dependencies and relationships managed?

### Governance and Security
- What governance policies can be applied to code cells?
- How are execution permissions and security controls managed?
- What compliance and audit capabilities exist for automation code?
- How do I configure resource limits and execution policies?

### Parameterization
- How do I create parameterized, reusable automation cells?
- What parameter types and validation are supported?
- How do parameters make cells dynamic and configurable?
- What are examples of effective parameter schemas?

### Integration and Execution
- How do cells integrate with other Surveilr systems?
- What execution tracking and monitoring is available?
- How do I troubleshoot cell execution issues?
- What performance considerations exist for complex cells?

*(AI note: When answering questions about automation or executable code, emphasize that cells are the "scripts" while kernels are the "interpreters". Cells can be versioned, parameterized, and governed independently while sharing common execution environments.)*