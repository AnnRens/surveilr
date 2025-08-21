---
title: "Device-Party Relationships - Multi-Tenant Device Management"
audience: ["Device Administrator", "System Administrator", "Security Officer", "AI Assistant"]
domain: ["Device Management", "Multi-Tenant", "Access Control", "Asset Management"]
expertise_level: "Technical"
document_type: "system_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW devices are connected to parties (people/organizations) for access control.
  When users ask about "device ownership", "who can access devices", "device permissions",
  or "multi-tenant device management", they're asking about device-party relationships.
ai_scope: |
  Covers device-party associations and multi-tenant device access patterns.
  Does NOT cover device technical details or party identity basics - see related documents.
related_docs: ["party_identity_management.md", "organization_role_management.md"]
---

## Purpose

The device-party relationship system establishes connections between surveillance devices and parties (people, organizations, systems), enabling multi-tenant device management, access control, and asset attribution. This system provides clear ownership chains, flexible access patterns, and comprehensive audit trails for device usage across multiple organizational tenants.

*(AI note: When users ask "who owns this device?" or "what devices can I access?", they're asking about the relationships that connect devices to parties through the device-party relationship system.)*

The system provides multi-tenant device isolation, ownership tracking, access delegation, and comprehensive audit capabilities, ensuring that device access is properly controlled and monitored across organizational boundaries.

*(AI note: This is about WHO can access WHICH DEVICES, not about what the devices are or basic identity management. It's the bridge between the device infrastructure and the party identity system.)*

## Core Device-Party Concepts

### Device-Party Relationship Types
**Different ways parties can be related to devices**:
- **Owner** - Primary ownership and administrative control
- **Administrator** - Management access with configuration privileges
- **User** - Operational access for monitoring and data collection
- **Viewer** - Read-only access for reporting and analysis
- **Temporary** - Limited-time access for specific purposes
- **Delegate** - Access granted on behalf of another party

### Multi-Tenant Device Patterns
**Devices can be shared across organizational boundaries**:
- **Single Tenant** - Device owned and accessed by one organization
- **Shared Tenant** - Device owned by one organization, accessed by multiple
- **Consortium** - Device jointly owned and managed by multiple organizations
- **Service Provider** - Device owned by provider, accessed by multiple clients
- **Cross-Organizational** - Device access spans organizational relationships

*(AI note: When users ask about "multi-tenant device access", explain these patterns and how they enable flexible device sharing while maintaining security boundaries.)*

## Schema Tables

### device_party_relationship - Device Access Management

**Purpose**: Establishes relationships between devices and parties, enabling multi-tenant device management and access control

```sql
CREATE TABLE "device_party_relationship" (
    "device_party_relationship_id" VARCHAR PRIMARY KEY NOT NULL,
    "device_id" VARCHAR NOT NULL,
    "party_id" VARCHAR NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    FOREIGN KEY("device_id") REFERENCES "device"("device_id"),
    FOREIGN KEY("party_id") REFERENCES "party"("party_id"),
    UNIQUE("device_id", "party_id")
);
```

**Key Features**:
- **Multi-Tenant Support**: Devices can be associated with multiple parties
- **Access Control Foundation**: Basis for device-based permissions
- **Ownership Tracking**: Clear accountability for device management
- **Relationship Metadata**: Detailed access information via elaboration JSON
- **Temporal Management**: Track relationship start/end dates and changes

## Key Fields

| Field | Data Type | Description | AI Usage Note |
|-------|-----------|-------------|---------------|
| `device_party_relationship_id` | VARCHAR | Primary key for the relationship | Unique identifier for each device-party connection |
| `device_id` | VARCHAR | Links to specific surveillance device | Connects to device infrastructure |
| `party_id` | VARCHAR | Links to party (person/organization/system) | Connects to identity management system |
| `elaboration` | TEXT | JSON relationship details and permissions | Contains access levels, relationship types, metadata |
| `created_at` | TIMESTAMPTZ | When relationship was established | Audit trail for access grants |
| `activity_log` | TEXT | Relationship change history | Complete audit trail for compliance |

## Relationship Elaboration Structure

### Basic Device Access Relationship
```json
{
  "relationship_type": "owner",
  "access_level": "full_administrative",
  "relationship_context": {
    "established_date": "2023-01-15",
    "established_reason": "device_procurement",
    "expiration_date": null,
    "responsible_party": "PERSON-ADMIN-001"
  },
  "access_permissions": {
    "device_configuration": true,
    "data_collection": true,
    "user_management": true,
    "monitoring_access": true,
    "administrative_functions": true
  },
  "organizational_context": {
    "cost_center": "CC-IT-001",
    "asset_tag": "ASSET-SURVDEV-2023-001",
    "location": "Boston HQ - Floor 3",
    "responsible_department": "IT Operations"
  }
}
```

### Shared Device Access (Multi-Tenant)
```json
{
  "relationship_type": "shared_user",
  "access_level": "monitoring_only",
  "sharing_agreement": {
    "primary_owner": "ORG-ACME-001",
    "sharing_type": "cross_organizational",
    "agreement_number": "SHARE-2024-001",
    "cost_sharing_percentage": 25
  },
  "access_permissions": {
    "device_configuration": false,
    "data_collection": true,
    "user_management": false,
    "monitoring_access": true,
    "report_generation": true
  },
  "usage_constraints": {
    "time_restrictions": ["business_hours_only"],
    "data_access_scope": ["security_events", "compliance_data"],
    "geographic_restrictions": ["building_main"],
    "concurrent_user_limit": 5
  },
  "compliance_requirements": {
    "data_retention_policy": "follow_primary_owner",
    "audit_access": "read_only",
    "privacy_controls": "org_specific_filtering",
    "incident_notification": "mandatory"
  }
}
```

### Temporary Access Relationship
```json
{
  "relationship_type": "temporary_contractor",
  "access_level": "limited_operational",
  "temporal_constraints": {
    "start_date": "2024-01-15",
    "end_date": "2024-07-15",
    "auto_revoke": true,
    "extension_approval_required": true
  },
  "access_permissions": {
    "device_configuration": false,
    "data_collection": true,
    "monitoring_access": true,
    "historical_data_access": false,
    "export_capabilities": false
  },
  "project_context": {
    "project_name": "Security Assessment 2024",
    "project_code": "PROJ-SEC-2024-003",
    "sponsor": "PERSON-MANAGER-002",
    "deliverables": ["assessment_report", "recommendations"]
  },
  "monitoring_requirements": {
    "activity_logging": "enhanced",
    "session_recording": true,
    "access_pattern_analysis": true,
    "anomaly_detection": "enabled"
  }
}
```

## Common Query Patterns

### Device Ownership and Access Analysis
```sql
-- Find all parties with access to specific devices
SELECT 
    d.name as device_name,
    d.device_id,
    p.party_name,
    pt.value as party_type,
    json_extract(dpr.elaboration, '$.relationship_type') as relationship_type,
    json_extract(dpr.elaboration, '$.access_level') as access_level,
    json_extract(dpr.elaboration, '$.organizational_context.location') as device_location,
    dpr.created_at as access_granted_date
FROM device_party_relationship dpr
JOIN device d ON dpr.device_id = d.device_id
JOIN party p ON dpr.party_id = p.party_id
JOIN party_type pt ON p.party_type_id = pt.party_type_id
WHERE dpr.deleted_at IS NULL
ORDER BY d.name, json_extract(dpr.elaboration, '$.relationship_type');
```

### Multi-Tenant Device Analysis
```sql
-- Identify devices with multiple party relationships (multi-tenant)
SELECT 
    d.name as device_name,
    d.device_id,
    COUNT(DISTINCT dpr.party_id) as party_count,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.relationship_type') = 'owner' THEN 1 END) as owner_count,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.relationship_type') = 'shared_user' THEN 1 END) as shared_user_count,
    GROUP_CONCAT(DISTINCT p.party_name) as all_parties,
    GROUP_CONCAT(DISTINCT json_extract(dpr.elaboration, '$.relationship_type')) as relationship_types
FROM device d
JOIN device_party_relationship dpr ON d.device_id = dpr.device_id
JOIN party p ON dpr.party_id = p.party_id
WHERE dpr.deleted_at IS NULL
GROUP BY d.device_id
HAVING party_count > 1
ORDER BY party_count DESC;
```

### Party Device Portfolio Analysis
```sql
-- Analyze device access portfolio for a specific party
SELECT 
    p.party_name,
    pt.value as party_type,
    COUNT(DISTINCT dpr.device_id) as total_device_access,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.relationship_type') = 'owner' THEN 1 END) as owned_devices,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.relationship_type') = 'administrator' THEN 1 END) as admin_devices,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.relationship_type') = 'user' THEN 1 END) as user_devices,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.access_permissions.device_configuration') = 'true' THEN 1 END) as config_access_count,
    GROUP_CONCAT(DISTINCT d.name) as device_list
FROM party p
JOIN party_type pt ON p.party_type_id = pt.party_type_id
LEFT JOIN device_party_relationship dpr ON p.party_id = dpr.party_id AND dpr.deleted_at IS NULL
LEFT JOIN device d ON dpr.device_id = d.device_id
WHERE p.party_name = 'ACME Corporation'
    AND p.deleted_at IS NULL
GROUP BY p.party_id;
```

### Access Permission Matrix
```sql
-- Generate permission matrix for device access
SELECT 
    d.name as device_name,
    p.party_name,
    json_extract(dpr.elaboration, '$.relationship_type') as relationship_type,
    json_extract(dpr.elaboration, '$.access_permissions.device_configuration') as config_access,
    json_extract(dpr.elaboration, '$.access_permissions.data_collection') as data_access,
    json_extract(dpr.elaboration, '$.access_permissions.user_management') as user_mgmt_access,
    json_extract(dpr.elaboration, '$.access_permissions.monitoring_access') as monitoring_access,
    json_extract(dpr.elaboration, '$.access_permissions.administrative_functions') as admin_access
FROM device_party_relationship dpr
JOIN device d ON dpr.device_id = d.device_id
JOIN party p ON dpr.party_id = p.party_id
WHERE dpr.deleted_at IS NULL
ORDER BY d.name, p.party_name;
```

### Temporal Access Analysis
```sql
-- Find temporary access relationships and their expiration status
SELECT 
    d.name as device_name,
    p.party_name,
    json_extract(dpr.elaboration, '$.relationship_type') as relationship_type,
    json_extract(dpr.elaboration, '$.temporal_constraints.start_date') as access_start,
    json_extract(dpr.elaboration, '$.temporal_constraints.end_date') as access_end,
    CASE 
        WHEN json_extract(dpr.elaboration, '$.temporal_constraints.end_date') IS NULL THEN 'PERMANENT'
        WHEN date(json_extract(dpr.elaboration, '$.temporal_constraints.end_date')) > date('now') THEN 'ACTIVE'
        ELSE 'EXPIRED'
    END as access_status,
    CASE 
        WHEN json_extract(dpr.elaboration, '$.temporal_constraints.end_date') IS NOT NULL 
        THEN julianday(json_extract(dpr.elaboration, '$.temporal_constraints.end_date')) - julianday('now')
        ELSE NULL
    END as days_until_expiration
FROM device_party_relationship dpr
JOIN device d ON dpr.device_id = d.device_id
JOIN party p ON dpr.party_id = p.party_id
WHERE dpr.deleted_at IS NULL
    AND json_extract(dpr.elaboration, '$.relationship_type') LIKE '%temporary%'
ORDER BY days_until_expiration ASC;
```

## Device Access Management Operations

### Grant Device Access
```sql
-- Grant device access to a party
INSERT INTO device_party_relationship (
    device_party_relationship_id,
    device_id,
    party_id,
    elaboration,
    created_by
) VALUES (
    'DPR-ACCESS-001',
    'DEVICE-MONITOR-001',
    'ORG-CLIENT-001',
    '{
        "relationship_type": "shared_user",
        "access_level": "monitoring_only",
        "access_permissions": {
            "device_configuration": false,
            "data_collection": true,
            "monitoring_access": true,
            "report_generation": true
        },
        "sharing_agreement": {
            "primary_owner": "ORG-ACME-001",
            "agreement_number": "SHARE-2024-001",
            "cost_sharing_percentage": 30
        },
        "usage_constraints": {
            "time_restrictions": ["business_hours_only"],
            "data_access_scope": ["security_events"],
            "concurrent_user_limit": 3
        }
    }',
    'device-administrator'
);
```

### Modify Device Access
```sql
-- Update device access permissions
UPDATE device_party_relationship 
SET elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.access_permissions.report_generation', true,
        '$.access_permissions.historical_data_access', true,
        '$.access_level', 'enhanced_monitoring',
        '$.modification_log', JSON_ARRAY(
            JSON_OBJECT(
                'date', datetime('now'),
                'action', 'permission_upgrade',
                'reason', 'expanded_project_scope',
                'approved_by', 'PERSON-MANAGER-001'
            )
        )
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'device-administrator'
WHERE device_party_relationship_id = 'DPR-ACCESS-001'
    AND deleted_at IS NULL;
```

### Revoke Device Access
```sql
-- Revoke device access (soft delete with audit trail)
UPDATE device_party_relationship 
SET deleted_at = CURRENT_TIMESTAMP,
    deleted_by = 'security-administrator',
    activity_log = COALESCE(activity_log, '') || 
        CHAR(10) || datetime('now') || ': Access revoked - contract completion and security review'
WHERE device_party_relationship_id = 'DPR-ACCESS-001'
    AND deleted_at IS NULL;
```

## Access Control Integration

### Device Access with Organization Roles
```sql
-- Connect device access to organizational roles for comprehensive access control
SELECT 
    p.party_name as person_name,
    org.party_name as organization_name,
    ort.value as organization_role,
    d.name as device_name,
    json_extract(dpr.elaboration, '$.relationship_type') as device_relationship,
    json_extract(dpr.elaboration, '$.access_level') as device_access_level,
    json_extract(or.elaboration, '$.access_permissions') as org_permissions,
    json_extract(dpr.elaboration, '$.access_permissions') as device_permissions
FROM person per
JOIN party p ON per.party_id = p.party_id
JOIN organization_role or ON p.party_id = or.person_id
JOIN party org ON or.organization_id = org.party_id
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
JOIN device_party_relationship dpr ON p.party_id = dpr.party_id
JOIN device d ON dpr.device_id = d.device_id
WHERE p.party_name = 'John Smith'
    AND or.deleted_at IS NULL
    AND dpr.deleted_at IS NULL
ORDER BY org.party_name, d.name;
```

### Cross-Organizational Device Sharing
```sql
-- Analyze cross-organizational device sharing patterns
SELECT 
    owner_org.party_name as owning_organization,
    shared_org.party_name as sharing_organization,
    COUNT(DISTINCT dpr.device_id) as shared_device_count,
    GROUP_CONCAT(DISTINCT d.name) as shared_devices,
    AVG(CAST(json_extract(dpr.elaboration, '$.sharing_agreement.cost_sharing_percentage') AS REAL)) as avg_cost_share_percentage,
    GROUP_CONCAT(DISTINCT json_extract(dpr.elaboration, '$.sharing_agreement.agreement_number')) as agreements
FROM device_party_relationship owner_dpr
JOIN device d ON owner_dpr.device_id = d.device_id
JOIN party owner_org ON owner_dpr.party_id = owner_org.party_id
JOIN party_type owner_pt ON owner_org.party_type_id = owner_pt.party_type_id
JOIN device_party_relationship dpr ON d.device_id = dpr.device_id
JOIN party shared_org ON dpr.party_id = shared_org.party_id
JOIN party_type shared_pt ON shared_org.party_type_id = shared_pt.party_type_id
WHERE json_extract(owner_dpr.elaboration, '$.relationship_type') = 'owner'
    AND json_extract(dpr.elaboration, '$.relationship_type') = 'shared_user'
    AND owner_org.party_id != shared_org.party_id
    AND owner_pt.code = 'organization'
    AND shared_pt.code = 'organization'
    AND owner_dpr.deleted_at IS NULL
    AND dpr.deleted_at IS NULL
GROUP BY owner_org.party_id, shared_org.party_id
ORDER BY shared_device_count DESC;
```

## Security and Compliance Monitoring

### Access Audit Trail
```sql
-- Generate comprehensive access audit trail
SELECT 
    'GRANT' as action_type,
    d.name as device_name,
    p.party_name as party_name,
    json_extract(dpr.elaboration, '$.relationship_type') as relationship_type,
    dpr.created_at as action_timestamp,
    dpr.created_by as action_by,
    'Access granted' as description
FROM device_party_relationship dpr
JOIN device d ON dpr.device_id = d.device_id
JOIN party p ON dpr.party_id = p.party_id
WHERE dpr.created_at >= datetime('now', '-30 days')

UNION ALL

SELECT 
    'REVOKE' as action_type,
    d.name as device_name,
    p.party_name as party_name,
    json_extract(dpr.elaboration, '$.relationship_type') as relationship_type,
    dpr.deleted_at as action_timestamp,
    dpr.deleted_by as action_by,
    'Access revoked' as description
FROM device_party_relationship dpr
JOIN device d ON dpr.device_id = d.device_id
JOIN party p ON dpr.party_id = p.party_id
WHERE dpr.deleted_at >= datetime('now', '-30 days')

ORDER BY action_timestamp DESC;
```

### Compliance Risk Assessment
```sql
-- Identify potential compliance risks in device access
SELECT 
    d.name as device_name,
    COUNT(DISTINCT dpr.party_id) as total_parties_with_access,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.access_permissions.administrative_functions') = 'true' THEN 1 END) as admin_access_count,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.relationship_type') LIKE '%temporary%' THEN 1 END) as temporary_access_count,
    COUNT(CASE WHEN json_extract(dpr.elaboration, '$.temporal_constraints.end_date') IS NULL THEN 1 END) as permanent_access_count,
    CASE 
        WHEN COUNT(CASE WHEN json_extract(dpr.elaboration, '$.access_permissions.administrative_functions') = 'true' THEN 1 END) > 3 
        THEN 'HIGH_RISK'
        WHEN COUNT(DISTINCT dpr.party_id) > 10 
        THEN 'MEDIUM_RISK'
        ELSE 'LOW_RISK'
    END as risk_level
FROM device d
LEFT JOIN device_party_relationship dpr ON d.device_id = dpr.device_id AND dpr.deleted_at IS NULL
GROUP BY d.device_id
ORDER BY admin_access_count DESC, total_parties_with_access DESC;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Device-party relationship performance indexes
CREATE INDEX IF NOT EXISTS idx_dpr_device ON device_party_relationship(device_id);
CREATE INDEX IF NOT EXISTS idx_dpr_party ON device_party_relationship(party_id);
CREATE INDEX IF NOT EXISTS idx_dpr_device_party ON device_party_relationship(device_id, party_id);
CREATE INDEX IF NOT EXISTS idx_dpr_active ON device_party_relationship(deleted_at);
CREATE INDEX IF NOT EXISTS idx_dpr_created ON device_party_relationship(created_at);
```

## AI Questions This Document Should Answer

### Device Access Basics
- How do I find out who has access to a specific device?
- What devices can a particular person or organization access?
- How are device ownership and access permissions managed?
- What types of device relationships exist in the system?

### Multi-Tenant Management
- How are devices shared across multiple organizations?
- What controls exist for cross-organizational device access?
- How do cost-sharing and service agreements work for shared devices?
- What isolation and security measures exist for multi-tenant devices?

### Access Control and Permissions
- What permission levels exist for device access?
- How do device permissions relate to organizational roles?
- What happens when someone's role changes - do their device permissions change?
- How are temporary access grants and contractor permissions managed?

### Compliance and Auditing
- What audit trail information exists for device access changes?
- How do I identify compliance risks in device access patterns?
- What reporting capabilities exist for device access reviews?
- How are access expirations and renewals tracked?

### Integration and Relationships
- How do device-party relationships integrate with the broader identity system?
- What happens when organizational relationships change?
- How are device access permissions inherited or delegated?
- What automated access management capabilities exist?

*(AI note: When answering questions about device access, always emphasize the multi-tenant nature of the system and how device-party relationships enable flexible access patterns while maintaining security boundaries. Connect device access back to organizational roles and party relationships where relevant.)*