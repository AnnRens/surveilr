---
title: "Surveilr Patterns: Reusable Intelligence Templates for Compliance and Security"
audience: ["Compliance Engineer", "Security Analyst", "Data Engineer"]
domain: ["Patterns", "Compliance", "Security", "Analytics"]
expertise_level: "Technical"
document_type: "pattern_overview"
retrieval_priority: high
version: "v1.0"
---

## What are Surveilr Patterns?

Surveilr Patterns are reusable intelligence templates that encode proven approaches for extracting insights from evidence collections. Each pattern combines SQL queries, data analysis techniques, and domain expertise to solve specific compliance, security, or operational challenges.

Patterns serve as building blocks for organizational intelligence, enabling teams to rapidly implement sophisticated analysis capabilities without developing custom solutions from scratch. They represent best practices distilled from real-world implementations across diverse regulatory environments and security contexts.

## Pattern Categories

### Compliance Patterns
Automated frameworks for demonstrating adherence to regulatory requirements:
- **Data Retention Validation**: Ensuring evidence lifecycle management meets regulatory requirements
- **Access Control Verification**: Validating role-based access controls and segregation of duties
- **Change Management Audit**: Tracking and validating configuration and code changes
- **Financial Controls Monitoring**: SOX compliance through transaction and approval tracking

### Security Patterns  
Threat detection and security monitoring templates:
- **Sensitive File Discovery**: Identifying PII, credentials, and sensitive data across systems
- **Anomalous Access Detection**: Unusual user behavior and potential insider threats
- **Privilege Escalation Monitoring**: Tracking elevation of system and application privileges
- **Data Exfiltration Analysis**: Detecting unusual data transfer patterns and volumes

### Operational Intelligence Patterns
System performance and operational insight templates:
- **Performance Baseline Analysis**: Establishing normal operational parameters
- **Capacity Planning Intelligence**: Predicting resource requirements based on usage trends
- **Incident Correlation Analysis**: Linking events across systems to identify root causes
- **Service Dependency Mapping**: Understanding system interdependencies through evidence

### Data Quality Patterns
Evidence integrity and quality assurance templates:
- **Evidence Completeness Validation**: Ensuring comprehensive coverage across required sources
- **Data Consistency Verification**: Identifying discrepancies across related evidence sources
- **Metadata Quality Assessment**: Validating evidence classification and enrichment
- **Chain of Custody Verification**: Ensuring evidence integrity throughout collection and processing

## Pattern Structure

### Core Components
Every Surveilr Pattern includes standardized components:

#### Pattern Metadata
```yaml
pattern_id: "sensitive-file-audit-v1.0"
pattern_name: "Sensitive File Audit Trail"
category: "security"
compliance_frameworks: ["SOX", "HIPAA", "GDPR"]
complexity_level: "intermediate"
execution_time: "5-15 minutes"
prerequisites: ["file_system_ingestion", "content_analysis"]
```

#### Evidence Requirements
```sql
-- Required evidence types and sources
SELECT DISTINCT nature, COUNT(*) as evidence_count
FROM uniform_resource 
WHERE nature IN ('file', 'database_record', 'api_response')
  AND created_at >= datetime('now', '-30 days')
GROUP BY nature;
```

#### Analysis Logic
```sql
-- Core pattern SQL implementation
WITH sensitive_indicators AS (
  SELECT 
    uri,
    content_digest,
    size_bytes,
    CASE 
      WHEN uri LIKE '%.env%' THEN 'environment_config'
      WHEN uri LIKE '%.key%' OR uri LIKE '%.pem%' THEN 'cryptographic_key'
      WHEN uri LIKE '%password%' OR uri LIKE '%secret%' THEN 'credential_file'
      ELSE NULL
    END as sensitivity_type
  FROM uniform_resource
  WHERE nature = 'file' AND sensitivity_type IS NOT NULL
)
SELECT * FROM sensitive_indicators;
```

#### Output Schema
```json
{
  "pattern_execution_id": "exec-12345",
  "execution_timestamp": "2024-01-15T10:30:00Z",
  "evidence_period": {
    "start": "2024-01-01T00:00:00Z", 
    "end": "2024-01-15T23:59:59Z"
  },
  "findings": [
    {
      "finding_type": "sensitive_file_discovered",
      "severity": "high",
      "evidence_uri": "/app/config/.env.production",
      "sensitivity_classification": "environment_config",
      "recommended_action": "relocate_to_secure_storage"
    }
  ],
  "summary_metrics": {
    "total_files_analyzed": 15420,
    "sensitive_files_found": 23,
    "high_risk_findings": 8,
    "compliance_score": 92.5
  }
}
```

### Execution Context
```yaml
execution_parameters:
  time_range:
    default: "30d"
    options: ["7d", "30d", "90d", "custom"]
  device_scope:
    default: "all"
    options: ["production", "development", "specific_device"]
  sensitivity_threshold:
    default: "medium"
    options: ["low", "medium", "high"]
```

## Pattern Implementation Examples

### Financial Transaction Monitoring Pattern
```sql
-- SOX compliance pattern for financial transaction validation
WITH transaction_analysis AS (
  SELECT 
    json_extract(content, '$.transaction_id') as transaction_id,
    json_extract(content, '$.amount') as amount,
    json_extract(content, '$.approver_id') as approver_id,
    json_extract(content, '$.submitter_id') as submitter_id,
    json_extract(frontmatter, '$.business_date') as business_date,
    device_id,
    created_at
  FROM uniform_resource
  WHERE nature = 'database_record'
    AND json_extract(content, '$.table_name') = 'financial_transactions'
    AND created_at >= datetime('now', '-30 days')
),
segregation_violations AS (
  SELECT *
  FROM transaction_analysis
  WHERE approver_id = submitter_id  -- Self-approval violation
    AND CAST(amount AS REAL) > 10000  -- Above threshold requiring dual approval
)
SELECT 
  'segregation_of_duties_violation' as finding_type,
  'high' as severity,
  transaction_id,
  amount,
  submitter_id as violating_user,
  business_date,
  'Self-approval of high-value transaction' as description
FROM segregation_violations;
```

### Data Privacy Pattern (GDPR/HIPAA)
```sql
-- Personal data discovery and classification pattern
WITH personal_data_indicators AS (
  SELECT 
    uri,
    content_digest,
    CASE 
      WHEN content REGEXP '\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b' THEN 'email_address'
      WHEN content REGEXP '\b\d{3}-\d{2}-\d{4}\b' THEN 'ssn'
      WHEN content REGEXP '\b\d{4}[- ]?\d{4}[- ]?\d{4}[- ]?\d{4}\b' THEN 'credit_card'
      WHEN content REGEXP '\b\d{3}-\d{3}-\d{4}\b' THEN 'phone_number'
      ELSE NULL
    END as pii_type,
    device_id,
    created_at
  FROM uniform_resource
  WHERE nature IN ('file', 'email', 'database_record')
    AND content IS NOT NULL
    AND created_at >= datetime('now', '-7 days')
),
pii_findings AS (
  SELECT 
    pii_type,
    COUNT(*) as occurrence_count,
    COUNT(DISTINCT device_id) as affected_devices,
    json_group_array(DISTINCT uri) as evidence_locations
  FROM personal_data_indicators
  WHERE pii_type IS NOT NULL
  GROUP BY pii_type
)
SELECT 
  'personal_data_discovered' as finding_type,
  CASE 
    WHEN pii_type IN ('ssn', 'credit_card') THEN 'critical'
    WHEN pii_type = 'email_address' THEN 'medium'
    ELSE 'low'
  END as severity,
  pii_type,
  occurrence_count,
  affected_devices,
  evidence_locations
FROM pii_findings;
```

### Infrastructure Security Pattern
```sql
-- Privileged access monitoring and anomaly detection
WITH privileged_actions AS (
  SELECT 
    json_extract(elaboration, '$.user_id') as user_id,
    json_extract(elaboration, '$.action_type') as action_type,
    json_extract(elaboration, '$.target_resource') as target_resource,
    json_extract(elaboration, '$.source_ip') as source_ip,
    device_id,
    created_at,
    datetime(created_at, 'localtime') as local_time
  FROM uniform_resource
  WHERE nature = 'security_event'
    AND json_extract(elaboration, '$.privilege_level') = 'administrative'
    AND created_at >= datetime('now', '-24 hours')
),
anomaly_detection AS (
  SELECT 
    user_id,
    COUNT(*) as action_count,
    COUNT(DISTINCT source_ip) as unique_ips,
    COUNT(DISTINCT device_id) as unique_devices,
    MIN(created_at) as first_action,
    MAX(created_at) as last_action,
    -- Detect after-hours activity
    COUNT(CASE WHEN CAST(strftime('%H', local_time) AS INTEGER) NOT BETWEEN 8 AND 18 THEN 1 END) as after_hours_count
  FROM privileged_actions
  GROUP BY user_id
)
SELECT 
  'privileged_access_anomaly' as finding_type,
  CASE 
    WHEN unique_ips > 5 OR unique_devices > 3 THEN 'high'
    WHEN after_hours_count > 10 OR action_count > 100 THEN 'medium'
    ELSE 'low'
  END as severity,
  user_id,
  action_count,
  unique_ips,
  unique_devices,
  after_hours_count,
  first_action,
  last_action
FROM anomaly_detection
WHERE action_count > 20 OR unique_ips > 2 OR after_hours_count > 5;
```

## Pattern Execution Framework

### Notebook-Based Execution
```python
# Python notebook cell for pattern execution
import json
import sqlite3
from datetime import datetime, timedelta

class PatternExecutor:
    def __init__(self, db_path, pattern_config):
        self.db = sqlite3.connect(db_path)
        self.config = pattern_config
        
    def execute_pattern(self, pattern_name, parameters=None):
        """Execute a specific Surveilr pattern with given parameters"""
        
        # Load pattern definition
        pattern = self.load_pattern(pattern_name)
        
        # Apply parameters
        if parameters:
            pattern['sql'] = self.apply_parameters(pattern['sql'], parameters)
        
        # Execute pattern SQL
        results = self.db.execute(pattern['sql']).fetchall()
        
        # Format output according to pattern schema
        output = {
            "pattern_execution_id": f"exec-{datetime.now().strftime('%Y%m%d%H%M%S')}",
            "pattern_name": pattern_name,
            "execution_timestamp": datetime.now().isoformat(),
            "parameters": parameters or {},
            "findings": self.format_findings(results, pattern['output_schema']),
            "summary_metrics": self.calculate_summary(results)
        }
        
        return output
        
    def schedule_pattern(self, pattern_name, schedule, parameters=None):
        """Schedule recurring pattern execution"""
        
        # Implementation for scheduled execution
        pass
```

### CLI Integration
```bash
# Execute specific pattern
surveilr pattern execute \
    --pattern "sensitive-file-audit" \
    --parameters '{"time_range": "30d", "severity_threshold": "medium"}' \
    --output-format "json" \
    --save-results

# List available patterns
surveilr pattern list \
    --category "security" \
    --compliance-framework "sox" \
    --complexity "intermediate"

# Install pattern from repository
surveilr pattern install \
    --pattern-id "financial-controls-monitoring-v2.1" \
    --source "https://patterns.surveilr.com" \
    --verify-signature

# Create custom pattern
surveilr pattern create \
    --name "Custom Audit Pattern" \
    --category "compliance" \
    --template "data_retention_validation" \
    --output-file "./patterns/custom-audit.yaml"
```

## Pattern Development Guidelines

### Best Practices
1. **Parameterization**: Make patterns flexible through configurable parameters
2. **Performance Optimization**: Ensure patterns execute efficiently on large evidence collections
3. **Clear Documentation**: Provide comprehensive descriptions and usage examples
4. **Standardized Output**: Follow consistent output schemas for integration compatibility
5. **Error Handling**: Include robust error handling and graceful degradation

### Testing and Validation
```sql
-- Pattern validation query template
WITH pattern_test AS (
  -- Insert pattern SQL here
  SELECT 'test_finding' as finding_type, 'low' as severity
),
validation_checks AS (
  SELECT 
    COUNT(*) as result_count,
    COUNT(DISTINCT finding_type) as unique_finding_types,
    AVG(CASE WHEN severity IN ('low', 'medium', 'high', 'critical') THEN 1 ELSE 0 END) as valid_severity_ratio
  FROM pattern_test
)
SELECT 
  CASE 
    WHEN result_count > 0 AND unique_finding_types > 0 AND valid_severity_ratio = 1 
    THEN 'PASS' 
    ELSE 'FAIL' 
  END as validation_status,
  result_count,
  unique_finding_types,
  valid_severity_ratio
FROM validation_checks;
```

### Pattern Repository Structure
```
patterns/
├── compliance/
│   ├── sox/
│   │   ├── financial-controls-monitoring.yaml
│   │   └── segregation-of-duties-validation.yaml
│   ├── hipaa/
│   │   ├── phi-discovery.yaml
│   │   └── access-audit.yaml
│   └── gdpr/
│       ├── personal-data-inventory.yaml
│       └── consent-tracking.yaml
├── security/
│   ├── threat-detection/
│   │   ├── anomalous-access.yaml
│   │   └── privilege-escalation.yaml
│   └── vulnerability/
│       ├── sensitive-file-discovery.yaml
│       └── configuration-drift.yaml
└── operations/
    ├── performance/
    │   ├── baseline-analysis.yaml
    │   └── capacity-planning.yaml
    └── reliability/
        ├── incident-correlation.yaml
        └── dependency-analysis.yaml
```

## Integration with Existing Systems

### SIEM Integration
```python
# Export pattern results to SIEM format
def export_to_siem(pattern_results, siem_format="cef"):
    """Convert pattern findings to SIEM-compatible format"""
    
    if siem_format == "cef":
        return convert_to_cef(pattern_results)
    elif siem_format == "leef":
        return convert_to_leef(pattern_results)
    elif siem_format == "json":
        return json.dumps(pattern_results, indent=2)
```

### GRC Platform Integration
```yaml
# Pattern results export configuration
export_configs:
  - target: "rsam_grc"
    format: "risk_assessment"
    mapping:
      finding_type: "control_deficiency"
      severity: "risk_level"
      evidence_uri: "evidence_reference"
      
  - target: "servicenow_grc"
    format: "incident_import"
    mapping:
      finding_type: "category"
      severity: "priority"
      description: "short_description"
```

## AI Questions This Document Should Answer

- What are Surveilr Patterns and how do they accelerate compliance and security analysis?
- What are the main categories of patterns available for different use cases?
- How is a Surveilr Pattern structured and what are its core components?
- What SQL techniques are commonly used in compliance and security patterns?
- How can patterns be executed through notebooks and CLI commands?
- What are the best practices for developing custom Surveilr Patterns?
- How do patterns integrate with existing SIEM and GRC systems?
- What validation approaches ensure pattern reliability and accuracy?
- How can organizations build and maintain their own pattern repositories?
- What parameterization options make patterns flexible and reusable across environments?