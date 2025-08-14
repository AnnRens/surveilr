---
title: "Pattern: Sensitive File Audit Trail"
audience: ["Compliance Engineer", "Security Analyst", "Data Protection Officer"]
domain: ["Security", "Compliance", "Data Protection"]
expertise_level: "Technical"
document_type: "surveilr_pattern"
retrieval_priority: high
version: "v1.0"
---

## Description

The Sensitive File Audit Trail pattern identifies and tracks files containing sensitive information such as credentials, personal data, financial information, and configuration secrets across organizational technology infrastructure. This pattern supports compliance with data protection regulations (GDPR, HIPAA, CCPA) and security frameworks (SOX, PCI-DSS) by providing comprehensive visibility into sensitive data locations and access patterns.

The pattern combines file system evidence analysis, content classification, and access tracking to create actionable intelligence for data governance, security monitoring, and compliance reporting.

## Purpose

### Primary Objectives
- **Sensitive Data Discovery**: Automatically identify files containing PII, credentials, financial data, and other sensitive information
- **Access Control Validation**: Track who has accessed sensitive files and when, supporting least-privilege principle verification
- **Compliance Reporting**: Generate evidence for data protection audits and regulatory compliance demonstrations
- **Risk Assessment**: Quantify sensitive data exposure risks across organizational systems and storage locations

### Business Value
- **Regulatory Compliance**: Support GDPR Article 30 record-keeping, HIPAA security rule compliance, and SOX data protection requirements
- **Data Governance**: Enable comprehensive data classification and protection policy enforcement
- **Security Posture**: Identify and remediate sensitive data exposure risks before they become security incidents
- **Audit Readiness**: Maintain continuous evidence collection for regulatory audits and compliance assessments

## Applicable Schema Tables

### Primary Evidence Sources
- **`uniform_resource`**: Core evidence containing file metadata, content, and classification information
- **`device`**: Source systems and storage locations where sensitive files are discovered
- **`ur_ingest_session_fs_path_entry`**: File system scanning results with detailed file discovery information
- **`party`**: Identity information for access attribution and accountability tracking

### Supporting Tables
- **`organization_role`**: Role-based access control validation for sensitive file access
- **`device_party_relationship`**: Multi-tenant device access and ownership tracking
- **`orchestration_session`**: Pattern execution tracking and audit trail maintenance
- **`assurance_schema`**: Data classification rules and validation frameworks

## SQL Pattern

### Core Sensitive File Discovery
```sql
-- Comprehensive sensitive file identification and classification
WITH sensitive_file_patterns AS (
  SELECT 
    uniform_resource_id,
    uri,
    content_digest,
    size_bytes,
    device_id,
    created_at,
    last_modified_at,
    -- Pattern-based sensitivity classification
    CASE 
      -- Credential files
      WHEN uri REGEXP '.*\.(key|pem|p12|pfx|crt|cert)$' THEN 'cryptographic_credential'
      WHEN uri REGEXP '.*(password|secret|credential|auth).*\.(txt|conf|config|json|yaml|yml|env)$' THEN 'credential_file'
      WHEN uri REGEXP '.*\.env(\.|$)' THEN 'environment_config'
      WHEN uri REGEXP '.*(id_rsa|id_dsa|id_ecdsa|id_ed25519)(\.|$)' THEN 'ssh_private_key'
      
      -- Personal data indicators
      WHEN uri REGEXP '.*(ssn|social.security|tax.id|passport).*' THEN 'identity_document'
      WHEN uri REGEXP '.*(payroll|salary|hr|personnel).*\.(xlsx?|csv|pdf)$' THEN 'hr_sensitive'
      WHEN uri REGEXP '.*(medical|health|patient|hipaa).*' THEN 'healthcare_data'
      
      -- Financial data
      WHEN uri REGEXP '.*(financial|accounting|bank|payment|credit.card).*' THEN 'financial_data'
      WHEN uri REGEXP '.*(invoice|receipt|transaction).*\.(xlsx?|csv|pdf)$' THEN 'financial_document'
      
      -- Configuration and system files
      WHEN uri REGEXP '.*(config|conf|settings).*\.(json|yaml|yml|xml|ini|conf)$' THEN 'system_configuration'
      WHEN uri REGEXP '.*backup.*\.(sql|db|dump|tar|zip|gz)$' THEN 'backup_archive'
      
      ELSE NULL
    END as sensitivity_type,
    
    -- Risk level assessment
    CASE 
      WHEN uri REGEXP '.*\.(key|pem|p12|pfx)$' OR uri REGEXP '.*(password|secret).*' THEN 'critical'
      WHEN uri REGEXP '.*(ssn|medical|financial|payroll).*' THEN 'high'
      WHEN uri REGEXP '.*(config|backup|log).*' THEN 'medium'
      ELSE 'low'
    END as risk_level,
    
    -- Content analysis for additional validation
    CASE 
      WHEN content LIKE '%-----BEGIN%PRIVATE KEY-----%' THEN 'contains_private_key'
      WHEN content REGEXP '\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b' THEN 'contains_email'
      WHEN content REGEXP '\b\d{3}-\d{2}-\d{4}\b' THEN 'contains_ssn'
      WHEN content REGEXP '\b\d{4}[- ]?\d{4}[- ]?\d{4}[- ]?\d{4}\b' THEN 'contains_credit_card'
      WHEN content REGEXP '\bpassword\s*[=:]\s*["\']?[^"\'\\s]+["\']?' THEN 'contains_password'
      ELSE NULL
    END as content_indicator
    
  FROM uniform_resource
  WHERE nature = 'file'
    AND deleted_at IS NULL
    AND created_at >= datetime('now', '-30 days')  -- Configurable time range
),

-- Access pattern analysis
file_access_patterns AS (
  SELECT 
    sfp.uniform_resource_id,
    sfp.uri,
    sfp.sensitivity_type,
    sfp.risk_level,
    COUNT(DISTINCT json_extract(ur_access.elaboration, '$.user_id')) as unique_accessor_count,
    COUNT(ur_access.uniform_resource_id) as total_access_count,
    MAX(ur_access.created_at) as last_access_time,
    MIN(ur_access.created_at) as first_access_time,
    json_group_array(DISTINCT json_extract(ur_access.elaboration, '$.user_id')) as accessor_list
  FROM sensitive_file_patterns sfp
  LEFT JOIN uniform_resource ur_access ON sfp.uri = json_extract(ur_access.elaboration, '$.accessed_file')
    AND ur_access.nature = 'access_log'
    AND ur_access.created_at >= datetime('now', '-30 days')
  WHERE sfp.sensitivity_type IS NOT NULL
  GROUP BY sfp.uniform_resource_id, sfp.uri, sfp.sensitivity_type, sfp.risk_level
),

-- Device and location analysis
device_risk_analysis AS (
  SELECT 
    d.device_id,
    d.name as device_name,
    json_extract(d.elaboration, '$.environment') as environment,
    json_extract(d.elaboration, '$.security_zone') as security_zone,
    COUNT(sfp.uniform_resource_id) as sensitive_file_count,
    COUNT(CASE WHEN sfp.risk_level = 'critical' THEN 1 END) as critical_files,
    COUNT(CASE WHEN sfp.risk_level = 'high' THEN 1 END) as high_risk_files,
    SUM(sfp.size_bytes) as total_sensitive_bytes
  FROM device d
  JOIN sensitive_file_patterns sfp ON d.device_id = sfp.device_id
  WHERE sfp.sensitivity_type IS NOT NULL
  GROUP BY d.device_id, d.name
)

-- Primary pattern output
SELECT 
  'sensitive_file_discovered' as finding_type,
  sfp.risk_level as severity,
  sfp.uri as evidence_location,
  sfp.sensitivity_type,
  sfp.content_indicator,
  sfp.size_bytes,
  d.name as device_name,
  json_extract(d.elaboration, '$.environment') as environment,
  fap.unique_accessor_count,
  fap.total_access_count,
  fap.last_access_time,
  fap.accessor_list,
  sfp.created_at as discovery_time,
  sfp.last_modified_at as file_modification_time,
  
  -- Compliance framework relevance
  CASE 
    WHEN sfp.sensitivity_type IN ('identity_document', 'hr_sensitive', 'healthcare_data') THEN 'GDPR,HIPAA'
    WHEN sfp.sensitivity_type IN ('financial_data', 'financial_document') THEN 'SOX,PCI-DSS'
    WHEN sfp.sensitivity_type LIKE '%credential%' OR sfp.content_indicator LIKE '%key%' THEN 'SOX,ISO27001'
    ELSE 'General_Security'
  END as compliance_frameworks,
  
  -- Recommended actions
  CASE 
    WHEN sfp.risk_level = 'critical' AND fap.unique_accessor_count > 5 THEN 'immediate_access_restriction'
    WHEN sfp.risk_level = 'critical' THEN 'secure_storage_migration'
    WHEN sfp.risk_level = 'high' AND json_extract(d.elaboration, '$.environment') = 'production' THEN 'encryption_validation'
    WHEN sfp.sensitivity_type LIKE '%backup%' AND sfp.size_bytes > 1073741824 THEN 'backup_encryption_check'
    ELSE 'standard_monitoring'
  END as recommended_action,
  
  -- Risk scoring
  (CASE sfp.risk_level 
    WHEN 'critical' THEN 100 
    WHEN 'high' THEN 75 
    WHEN 'medium' THEN 50 
    ELSE 25 END) +
  (CASE WHEN fap.unique_accessor_count > 10 THEN 25 ELSE 0 END) +
  (CASE WHEN json_extract(d.elaboration, '$.environment') = 'production' THEN 15 ELSE 0 END) +
  (CASE WHEN sfp.size_bytes > 104857600 THEN 10 ELSE 0 END) as risk_score

FROM sensitive_file_patterns sfp
JOIN device d ON sfp.device_id = d.device_id
LEFT JOIN file_access_patterns fap ON sfp.uniform_resource_id = fap.uniform_resource_id
WHERE sfp.sensitivity_type IS NOT NULL
ORDER BY risk_score DESC, sfp.created_at DESC;
```

### Summary Analytics Query
```sql
-- Executive summary metrics for sensitive file audit
WITH audit_summary AS (
  SELECT 
    COUNT(*) as total_sensitive_files,
    COUNT(DISTINCT device_id) as affected_devices,
    COUNT(CASE WHEN risk_level = 'critical' THEN 1 END) as critical_findings,
    COUNT(CASE WHEN risk_level = 'high' THEN 1 END) as high_risk_findings,
    COUNT(CASE WHEN risk_level = 'medium' THEN 1 END) as medium_risk_findings,
    COUNT(CASE WHEN risk_level = 'low' THEN 1 END) as low_risk_findings,
    SUM(size_bytes) as total_sensitive_data_bytes,
    AVG(CASE WHEN risk_level = 'critical' THEN 100 WHEN risk_level = 'high' THEN 75 WHEN risk_level = 'medium' THEN 50 ELSE 25 END) as avg_risk_score
  FROM (
    -- Main pattern query results would be inserted here as CTE
    SELECT 'critical' as risk_level, 1024 as size_bytes, 'device-001' as device_id
  ) pattern_results
),
compliance_breakdown AS (
  SELECT 
    'GDPR' as framework,
    COUNT(CASE WHEN sensitivity_type IN ('identity_document', 'hr_sensitive', 'healthcare_data') THEN 1 END) as relevant_findings
  FROM (SELECT 'identity_document' as sensitivity_type) pattern_results
  
  UNION ALL
  
  SELECT 
    'SOX' as framework,
    COUNT(CASE WHEN sensitivity_type IN ('financial_data', 'financial_document') THEN 1 END) as relevant_findings
  FROM (SELECT 'financial_data' as sensitivity_type) pattern_results
  
  UNION ALL
  
  SELECT 
    'HIPAA' as framework,
    COUNT(CASE WHEN sensitivity_type = 'healthcare_data' THEN 1 END) as relevant_findings
  FROM (SELECT 'healthcare_data' as sensitivity_type) pattern_results
)
SELECT 
  'audit_summary' as metric_type,
  json_object(
    'execution_timestamp', datetime('now'),
    'total_sensitive_files', total_sensitive_files,
    'affected_devices', affected_devices,
    'risk_distribution', json_object(
      'critical', critical_findings,
      'high', high_risk_findings,
      'medium', medium_risk_findings,
      'low', low_risk_findings
    ),
    'total_sensitive_data_gb', ROUND(total_sensitive_data_bytes / 1024.0 / 1024.0 / 1024.0, 2),
    'average_risk_score', ROUND(avg_risk_score, 1),
    'compliance_breakdown', (
      SELECT json_group_array(json_object('framework', framework, 'findings', relevant_findings))
      FROM compliance_breakdown
    )
  ) as summary_metrics
FROM audit_summary;
```

## Output Schema

### Individual Finding Structure
```json
{
  "finding_type": "sensitive_file_discovered",
  "severity": "critical|high|medium|low",
  "evidence_location": "/path/to/sensitive/file.key",
  "sensitivity_type": "cryptographic_credential",
  "content_indicator": "contains_private_key",
  "size_bytes": 2048,
  "device_name": "web-server-01",
  "environment": "production",
  "unique_accessor_count": 3,
  "total_access_count": 15,
  "last_access_time": "2024-01-15T14:30:00Z",
  "accessor_list": ["admin_user", "deploy_user", "backup_service"],
  "discovery_time": "2024-01-15T10:00:00Z",
  "file_modification_time": "2024-01-10T16:20:00Z",
  "compliance_frameworks": "SOX,ISO27001",
  "recommended_action": "secure_storage_migration",
  "risk_score": 125
}
```

### Aggregated Summary Structure
```json
{
  "pattern_execution_id": "sensitive-audit-20240115-103000",
  "execution_timestamp": "2024-01-15T10:30:00Z",
  "pattern_name": "sensitive_file_audit_trail",
  "evidence_period": {
    "start": "2023-12-16T00:00:00Z",
    "end": "2024-01-15T23:59:59Z"
  },
  "summary_metrics": {
    "total_sensitive_files": 247,
    "affected_devices": 18,
    "risk_distribution": {
      "critical": 12,
      "high": 45,
      "medium": 134,
      "low": 56
    },
    "total_sensitive_data_gb": 15.7,
    "average_risk_score": 62.3,
    "compliance_breakdown": [
      {"framework": "GDPR", "findings": 89},
      {"framework": "SOX", "findings": 78},
      {"framework": "HIPAA", "findings": 23}
    ]
  },
  "high_priority_actions": [
    {
      "action": "immediate_access_restriction",
      "affected_files": 8,
      "business_justification": "Critical credential files with excessive access"
    },
    {
      "action": "secure_storage_migration", 
      "affected_files": 12,
      "business_justification": "High-risk files in unsecured locations"
    }
  ]
}
```

## Execution Parameters

### Configurable Options
```yaml
time_range:
  description: "Analysis time window for evidence collection"
  type: "string"
  default: "30d"
  options: ["7d", "30d", "90d", "1y", "custom"]

device_scope:
  description: "Device filtering for analysis scope"
  type: "array"
  default: ["all"]
  options: ["production", "development", "staging", "specific_devices"]

sensitivity_threshold:
  description: "Minimum sensitivity level for inclusion"
  type: "string"
  default: "medium"
  options: ["low", "medium", "high", "critical"]

compliance_frameworks:
  description: "Focus on specific compliance requirements"
  type: "array"
  default: ["all"]
  options: ["GDPR", "HIPAA", "SOX", "PCI-DSS", "ISO27001"]

include_content_analysis:
  description: "Enable deep content inspection for PII detection"
  type: "boolean"
  default: true

risk_scoring_weights:
  description: "Custom risk scoring weight adjustments"
  type: "object"
  default:
    base_sensitivity: 1.0
    access_count_multiplier: 0.1
    environment_multiplier: 0.15
    size_multiplier: 0.05
```

### Execution Examples
```bash
# Standard compliance audit
surveilr pattern execute sensitive-file-audit \
  --time-range "90d" \
  --compliance-frameworks "SOX,GDPR" \
  --sensitivity-threshold "high"

# Production environment security assessment
surveilr pattern execute sensitive-file-audit \
  --device-scope "production" \
  --include-content-analysis true \
  --output-format "detailed_json"

# Quick security scan for critical files only
surveilr pattern execute sensitive-file-audit \
  --time-range "7d" \
  --sensitivity-threshold "critical" \
  --device-scope "all"
```

## Integration Examples

### Automated Remediation Workflow
```python
# Python notebook for automated response to sensitive file findings
import json
import requests
from datetime import datetime

def process_sensitive_file_findings(findings):
    """Process pattern findings and trigger appropriate responses"""
    
    high_priority_actions = []
    
    for finding in findings:
        if finding['severity'] == 'critical':
            # Immediate access restriction for critical files
            restrict_access_response = restrict_file_access(
                file_path=finding['evidence_location'],
                device=finding['device_name'],
                reason=f"Critical sensitivity: {finding['sensitivity_type']}"
            )
            
            high_priority_actions.append({
                'action': 'access_restricted',
                'file': finding['evidence_location'],
                'response': restrict_access_response
            })
            
        elif finding['risk_score'] > 90:
            # Security team notification for high-risk files
            notify_security_team({
                'alert_type': 'high_risk_sensitive_file',
                'file_location': finding['evidence_location'],
                'risk_score': finding['risk_score'],
                'recommended_action': finding['recommended_action']
            })
    
    return high_priority_actions

def restrict_file_access(file_path, device, reason):
    """Implement file access restriction through security API"""
    # Implementation depends on organizational security infrastructure
    pass

def notify_security_team(alert_data):
    """Send alert to security team via configured notification system"""
    # Implementation for Slack, email, or security orchestration platform
    pass
```

### Compliance Reporting Integration
```sql
-- Generate compliance-specific reports from pattern results
WITH gdpr_compliance_report AS (
  SELECT 
    'GDPR Article 30 - Record of Processing Activities' as report_type,
    COUNT(*) as personal_data_files_identified,
    COUNT(DISTINCT device_name) as systems_with_personal_data,
    json_group_array(DISTINCT 
      CASE WHEN sensitivity_type IN ('identity_document', 'hr_sensitive', 'healthcare_data') 
      THEN evidence_location END
    ) as personal_data_locations,
    AVG(risk_score) as average_risk_score
  FROM pattern_results
  WHERE compliance_frameworks LIKE '%GDPR%'
),
sox_compliance_report AS (
  SELECT 
    'SOX Section 404 - Internal Controls Assessment' as report_type,
    COUNT(*) as financial_files_identified,
    COUNT(CASE WHEN recommended_action = 'immediate_access_restriction' THEN 1 END) as control_deficiencies,
    SUM(CASE WHEN severity = 'critical' THEN 1 ELSE 0 END) as critical_control_gaps
  FROM pattern_results  
  WHERE compliance_frameworks LIKE '%SOX%'
)
SELECT * FROM gdpr_compliance_report
UNION ALL
SELECT * FROM sox_compliance_report;
```

## AI Questions This Document Should Answer

- How does the sensitive file audit pattern identify different types of sensitive information?
- What SQL techniques are used to classify files by sensitivity level and content type?
- How can this pattern support GDPR, HIPAA, and SOX compliance requirements?
- What access patterns does the audit trail analyze to identify security risks?
- How are risk scores calculated and what factors influence the scoring algorithm?
- What automated remediation actions can be triggered based on pattern findings?
- How does the pattern integrate with existing security and compliance systems?
- What configuration options allow customization for different organizational needs?
- How can pattern results be used to generate compliance reports for auditors?
- What performance considerations exist when running this pattern on large file systems?