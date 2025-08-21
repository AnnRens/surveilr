---
title: "Schema: code_notebook_kernel Table - Execution Environment Registry"
audience: ["Software Engineer", "DevOps Engineer", "Automation Specialist", "AI Assistant"]
domain: ["Automation", "Code Execution", "Multi-Language Processing"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This table defines computational engines that execute code in different programming languages.
  When users ask about "kernels", "execution environments", "programming languages", or 
  "what languages does Surveilr support", they're asking about code_notebook_kernel.
ai_scope: |
  Covers the kernel registry for multi-language code execution environments.
  Does NOT cover individual cells or execution results - see related documents.
related_tables: ["code_notebook_cell", "code_notebook_state"]
---

## Purpose

The `code_notebook_kernel` table defines computational engines that execute code contained in notebook cells, supporting multiple programming languages and execution environments. This table serves as the registry for all available execution backends in Surveilr's programmable automation system.

*(AI note: When users ask about "what programming languages are supported" or "execution environments", they're asking about the kernels registered in this table. Each kernel defines a specific language or execution capability.)*

Every kernel represents a specific execution environment with its own configuration, capabilities, and governance policies, enabling Surveilr to execute code in SQL, Python, Shell, Rhai, AI-Prompt, and other languages.

*(AI note: Kernels are the "execution engines" - they don't contain code themselves, but rather define HOW to execute code. The actual code lives in code_notebook_cell table.)*

## Table Schema

```sql
CREATE TABLE "code_notebook_kernel" (
    "code_notebook_kernel_id" VARCHAR PRIMARY KEY NOT NULL,
    "kernel_name" TEXT NOT NULL,
    "description" TEXT,
    "mime_type" TEXT,
    "file_extn" TEXT,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "governance" TEXT CHECK(json_valid(governance) OR governance IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    UNIQUE("kernel_name")
);
```

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `code_notebook_kernel_id` | VARCHAR | Primary key for the kernel | Use for joins with code_notebook_cell |
| `kernel_name` | TEXT | Human-readable kernel identifier | The "language name" users refer to (SQL, Python, Shell) |
| `description` | TEXT | Kernel purpose and capabilities | Explains what this kernel does |
| `mime_type` | TEXT | MIME type for content identification | Links to file types this kernel handles |
| `file_extn` | TEXT | File extension association | File extensions this kernel processes (.py, .sql, .sh) |
| `elaboration` | TEXT | JSON kernel configuration and features | Technical configuration and capability details |
| `governance` | TEXT | JSON execution policies and limits | Security controls and resource limits |
| `created_at` | TIMESTAMPTZ | When this kernel was registered | Kernel availability timestamp |
| `activity_log` | TEXT | Kernel lifecycle and usage logs | Audit trail for kernel management |

*(AI note: The kernel_name is what users see and reference. When they ask about "Python support" or "SQL execution", refer to kernels with those names.)*

## Common Kernel Types

### SQL Kernel
**Purpose**: Database queries and data manipulation
**Use Cases**:
- Data extraction and reporting
- Database administration
- Compliance queries and validation
- Cross-table analysis and joins

### Python Kernel  
**Purpose**: Advanced analytics, machine learning, API integration
**Use Cases**:
- Data science and machine learning workflows
- API integrations and web services
- Complex data transformations
- Statistical analysis and reporting

### Shell Kernel
**Purpose**: System commands, file operations, external tool integration
**Use Cases**:
- System administration tasks
- File operations and data movement
- External tool integration
- DevOps automation workflows

### Rhai Kernel
**Purpose**: Rhai scripting language execution
**Use Cases**:
- Lightweight scripting tasks
- Configuration processing
- Simple automation workflows
- Template processing

### AI-Prompt Kernel
**Purpose**: LLM prompt preparation and execution
**Use Cases**:
- AI-powered content analysis
- Natural language processing tasks
- Automated report generation
- Intelligent data classification

### Transform Kernel
**Purpose**: Data transformation engines
**Use Cases**:
- Content format conversions
- Data normalization and cleansing
- Schema transformations
- Content extraction workflows

*(AI note: When users ask about specific language capabilities, refer to these kernel types and their use cases. Each kernel has different strengths and limitations.)*

## Kernel Configuration Examples

### SQL Kernel Configuration
```json
{
  "features": {
    "transaction_support": true,
    "prepared_statements": true,
    "bulk_operations": true,
    "foreign_key_constraints": true
  },
  "security": {
    "read_only_mode": false,
    "allowed_schemas": ["main", "temp"],
    "forbidden_statements": ["DROP", "DELETE"],
    "query_timeout": 300
  },
  "performance": {
    "max_rows_returned": 10000,
    "result_caching": true,
    "parallel_execution": false
  }
}
```

### Python Kernel Configuration
```json
{
  "features": {
    "async_execution": true,
    "package_management": true,
    "virtual_environments": true,
    "gpu_support": false
  },
  "dependencies": {
    "required_packages": ["pandas", "numpy", "sqlalchemy"],
    "optional_packages": ["matplotlib", "seaborn", "scikit-learn"],
    "custom_modules": ["surveilr_utils", "compliance_checks"]
  },
  "execution_environment": {
    "python_version": "3.11",
    "virtual_env": "/opt/surveilr/venv",
    "working_directory": "/tmp/notebook_execution",
    "environment_variables": {
      "PYTHONPATH": "/opt/surveilr/lib",
      "SURVEILR_API_ENDPOINT": "http://localhost:8080"
    }
  },
  "security_configuration": {
    "sandbox_enabled": true,
    "network_access": "restricted",
    "file_system_access": "read_only",
    "allowed_modules": ["os", "sys", "json", "datetime"]
  }
}
```

## Governance Policies

### Execution Governance
```json
{
  "resource_limits": {
    "max_memory_mb": 1024,
    "max_cpu_percent": 80,
    "execution_timeout": 300,
    "max_file_size_mb": 100
  },
  "security_policies": {
    "network_access": "denied",
    "file_write_access": false,
    "system_call_restrictions": true,
    "user_privilege_escalation": false
  },
  "compliance_requirements": {
    "audit_logging": true,
    "result_retention": "7_years",
    "encryption_required": true,
    "approval_workflow": false
  }
}
```

## Common Query Patterns

### Available Kernels Discovery
```sql
-- List all available execution environments
SELECT 
    kernel_name,
    description,
    mime_type,
    file_extn,
    json_extract(elaboration, '$.features') as features,
    json_extract(governance, '$.resource_limits') as limits,
    created_at
FROM code_notebook_kernel
WHERE deleted_at IS NULL
ORDER BY kernel_name;
```

### Kernel Capability Analysis
```sql
-- Analyze kernel capabilities and configurations
SELECT 
    kernel_name,
    json_extract(elaboration, '$.features.async_execution') as supports_async,
    json_extract(elaboration, '$.security.sandbox_enabled') as sandboxed,
    json_extract(governance, '$.resource_limits.max_memory_mb') as memory_limit,
    json_extract(governance, '$.resource_limits.execution_timeout') as timeout_seconds,
    json_extract(elaboration, '$.dependencies.required_packages') as required_packages
FROM code_notebook_kernel
WHERE deleted_at IS NULL
ORDER BY kernel_name;
```

### Kernel Usage Statistics
```sql
-- Find most commonly used kernels
SELECT 
    cnk.kernel_name,
    cnk.description,
    COUNT(cnc.code_notebook_cell_id) as cell_count,
    COUNT(DISTINCT cnc.notebook_name) as notebook_count,
    MIN(cnc.created_at) as first_used,
    MAX(cnc.updated_at) as last_used
FROM code_notebook_kernel cnk
LEFT JOIN code_notebook_cell cnc ON cnk.code_notebook_kernel_id = cnc.notebook_kernel_id
    AND cnc.deleted_at IS NULL
WHERE cnk.deleted_at IS NULL
GROUP BY cnk.code_notebook_kernel_id
ORDER BY cell_count DESC;
```

### Security Policy Audit
```sql
-- Audit kernel security configurations
SELECT 
    kernel_name,
    json_extract(governance, '$.security_policies.network_access') as network_policy,
    json_extract(governance, '$.security_policies.file_write_access') as file_write_policy,
    json_extract(governance, '$.compliance_requirements.audit_logging') as audit_required,
    json_extract(elaboration, '$.security_configuration.sandbox_enabled') as sandbox_enabled,
    CASE 
        WHEN json_extract(governance, '$.security_policies.network_access') = 'denied' 
             AND json_extract(governance, '$.security_policies.file_write_access') = false
             AND json_extract(elaboration, '$.security_configuration.sandbox_enabled') = true
        THEN 'HIGH_SECURITY'
        WHEN json_extract(governance, '$.security_policies.network_access') = 'restricted'
        THEN 'MEDIUM_SECURITY'
        ELSE 'LOW_SECURITY'
    END as security_level
FROM code_notebook_kernel
WHERE deleted_at IS NULL
ORDER BY security_level DESC, kernel_name;
```

## Kernel Management Operations

### Kernel Registration
```sql
-- Register a new execution kernel
INSERT INTO code_notebook_kernel (
    code_notebook_kernel_id,
    kernel_name,
    description,
    mime_type,
    file_extn,
    elaboration,
    governance
) VALUES (
    'kernel-python-ml',
    'Python-ML',
    'Python kernel optimized for machine learning workflows',
    'text/x-python',
    'py',
    '{"features": {"gpu_support": true, "ml_libraries": true}, "dependencies": {"required_packages": ["tensorflow", "pytorch", "sklearn"]}}',
    '{"resource_limits": {"max_memory_mb": 4096, "execution_timeout": 1800}, "security_policies": {"network_access": "restricted"}}'
);
```

### Kernel Configuration Updates
```sql
-- Update kernel resource limits
UPDATE code_notebook_kernel 
SET governance = json_set(governance, '$.resource_limits.max_memory_mb', 2048),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'admin'
WHERE kernel_name = 'Python-ML'
    AND deleted_at IS NULL;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Core performance indexes for code_notebook_kernel
CREATE INDEX IF NOT EXISTS idx_cnk_kernel_name ON code_notebook_kernel(kernel_name);
CREATE INDEX IF NOT EXISTS idx_cnk_mime_type ON code_notebook_kernel(mime_type);
CREATE INDEX IF NOT EXISTS idx_cnk_file_extn ON code_notebook_kernel(file_extn);
CREATE INDEX IF NOT EXISTS idx_cnk_created_at ON code_notebook_kernel(created_at);
```

## Kernel Health Monitoring

### Kernel Status Check
```sql
-- Check kernel health and availability
SELECT 
    kernel_name,
    description,
    CASE 
        WHEN deleted_at IS NOT NULL THEN 'DISABLED'
        WHEN json_extract(elaboration, '$.health_check.status') = 'healthy' THEN 'HEALTHY'
        WHEN json_extract(elaboration, '$.health_check.status') = 'degraded' THEN 'DEGRADED'
        ELSE 'UNKNOWN'
    END as health_status,
    json_extract(elaboration, '$.health_check.last_check') as last_health_check,
    json_extract(elaboration, '$.version') as kernel_version,
    created_at as registered_at
FROM code_notebook_kernel
ORDER BY health_status, kernel_name;
```

## AI Questions This Document Should Answer

### Kernel Basics
- What execution environments are available in Surveilr?
- How do I find which programming languages are supported?
- What is the difference between kernels and notebook cells?
- How are execution environments configured and managed?

### Kernel Capabilities
- What features does each kernel type support?
- Which kernel should I use for data analysis tasks?
- What security restrictions exist for different kernels?
- How do resource limits work for code execution?

### Configuration Management  
- How do I configure kernel-specific settings?
- What governance policies can be applied to kernels?
- How are kernel dependencies managed?
- What security configurations are available?

### Performance and Monitoring
- How do I monitor kernel health and performance?
- Which kernels are most commonly used?
- What resource limits are configured for each kernel?
- How do I troubleshoot kernel execution issues?

### Integration
- How do kernels integrate with notebook cells?
- What file types are associated with each kernel?
- How do kernels connect to external systems and APIs?
- What audit and compliance capabilities exist for kernel usage?

*(AI note: When answering questions about code execution or programming language support, always start by explaining that kernels define the execution environments, then provide specific details about the relevant kernel types and their capabilities.)*