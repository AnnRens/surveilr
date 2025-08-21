---
title: "Organization Role Management - Role-Based Access Control System"
audience: ["Access Control Specialist", "System Administrator", "Security Officer", "AI Assistant"]
domain: ["Access Control", "Role Management", "Organizational Structure", "Security"]
expertise_level: "Technical"
document_type: "system_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes HOW role-based access control works within organizations in Surveilr.
  When users ask about "roles", "permissions", "organization access", or "who can access what",
  they're asking about the organization role management system.
ai_scope: |
  Covers role assignment and management within organizational structures.
  Does NOT cover party identity basics (see party_identity_management.md) or device access.
related_docs: ["party_identity_management.md", "device_party_relationships.md"]
---

## Purpose

The organization role management system provides role-based access control (RBAC) within Surveilr's party-centric identity system, enabling organizations to define, assign, and manage roles that determine access permissions and organizational structure. This system supports complex organizational hierarchies, multi-role assignments, and cross-organizational access patterns.

*(AI note: When users ask "what access does someone have?" or "who has admin rights?", they're asking about the role management system that builds on top of the party identity foundation.)*

The system provides hierarchical role management, permission inheritance, multi-organization support, and comprehensive audit trails for compliance and security governance requirements.

*(AI note: This is about WHO has WHAT ROLE in WHICH ORGANIZATION, not about basic identity management (that's party system) or device-specific access (that's device relationships).)*

## Core Role Concepts

### Role-Based Access Philosophy
**Roles define organizational function and permissions**:
- **Function-Based Roles**: Roles reflect job functions and responsibilities
- **Permission Mapping**: Roles determine what actions and resources are accessible  
- **Hierarchical Structure**: Roles can inherit permissions from other roles
- **Temporal Management**: Roles have start/end dates and can be activated/deactivated
- **Cross-Organizational**: People can have different roles in different organizations

### Common Role Categories
**Standard organizational role types**:
- **administrator** - Full system access and user management capabilities
- **manager** - Supervisory access with team management responsibilities
- **analyst** - Operational access for analysis and reporting functions
- **auditor** - Read-only access for compliance and audit purposes
- **contractor** - Limited-time access with specific functional permissions
- **guest** - Minimal access for temporary or external user needs

*(AI note: When users ask about "what types of roles exist", refer to these categories. Each organization may customize role types based on their specific needs.)*

## Schema Tables

### organization_role_type - Role Classification System

**Purpose**: Defines the types of roles that can be assigned within organizations

```sql
CREATE TABLE "organization_role_type" (
    "organization_role_type_id" ULID PRIMARY KEY NOT NULL,
    "code" TEXT /* UNIQUE COLUMN */ NOT NULL,
    "value" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    UNIQUE("code")
);
```

**Key Role Types**:
- **admin** - Administrative access with full system privileges
- **manager** - Management access with team oversight capabilities
- **analyst** - Analytical access for data analysis and reporting
- **auditor** - Audit access with read-only compliance permissions
- **contractor** - Temporary access with limited functional scope
- **guest** - Guest access with minimal system interaction

### organization_role - Role Assignment Management

**Purpose**: Associates persons with specific roles in organizations, enabling role-based access control and organizational structure tracking

```sql
CREATE TABLE "organization_role" (
    "organization_role_id" VARCHAR PRIMARY KEY NOT NULL,
    "person_id" VARCHAR NOT NULL,
    "organization_id" VARCHAR NOT NULL,
    "organization_role_type_id" ULID NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    FOREIGN KEY("person_id") REFERENCES "party"("party_id"),
    FOREIGN KEY("organization_id") REFERENCES "party"("party_id"),
    FOREIGN KEY("organization_role_type_id") REFERENCES "organization_role_type"("organization_role_type_id"),
    UNIQUE("person_id", "organization_id", "organization_role_type_id")
);
```

**Key Features**:
- **Multi-Role Support**: Persons can have multiple roles in the same organization
- **Cross-Organization**: Persons can have roles in multiple organizations
- **Role Metadata**: Detailed role information via elaboration JSON
- **Access Control Foundation**: Basis for permission and access management
- **Temporal Tracking**: Role assignment and deactivation timestamps

## Role Assignment Patterns

### Single Organization, Multiple Roles
```sql
-- Person with multiple roles in one organization
INSERT INTO organization_role (organization_role_id, person_id, organization_id, organization_role_type_id, elaboration) VALUES
('ROLE-001', 'PERSON-JOHN-001', 'ORG-ACME-001', 'TYPE-ANALYST', '{"department": "IT", "security_clearance": "secret"}'),
('ROLE-002', 'PERSON-JOHN-001', 'ORG-ACME-001', 'TYPE-AUDITOR', '{"audit_scope": ["financial", "security"], "temporary": true}');
```

### Cross-Organization Roles
```sql
-- Person with roles in multiple organizations
INSERT INTO organization_role (organization_role_id, person_id, organization_id, organization_role_type_id, elaboration) VALUES
('ROLE-003', 'PERSON-JANE-001', 'ORG-ACME-001', 'TYPE-MANAGER', '{"department": "Security", "team_size": 15}'),
('ROLE-004', 'PERSON-JANE-001', 'ORG-SUBSIDIARY-001', 'TYPE-ADMIN', '{"access_level": "full", "cross_org_role": true}');
```

## Common Query Patterns

### Organization Role Analysis
```sql
-- Find all roles for a specific person across organizations
SELECT 
    p.party_name as person_name,
    org.party_name as organization_name,
    ort.value as role_type,
    json_extract(or.elaboration, '$.department') as department,
    json_extract(or.elaboration, '$.security_clearance') as security_clearance,
    or.created_at as role_assigned_date,
    CASE WHEN or.deleted_at IS NULL THEN 'ACTIVE' ELSE 'INACTIVE' END as role_status
FROM organization_role or
JOIN party p ON or.person_id = p.party_id
JOIN party org ON or.organization_id = org.party_id
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
WHERE p.party_name = 'John Smith'
ORDER BY or.created_at DESC;
```

### Organizational Access Matrix
```sql
-- Generate access matrix showing who has what roles where
SELECT 
    org.party_name as organization,
    ort.value as role_type,
    COUNT(*) as people_with_role,
    GROUP_CONCAT(p.party_name) as role_holders,
    AVG(
        CASE WHEN json_extract(or.elaboration, '$.security_clearance') = 'secret' THEN 3
             WHEN json_extract(or.elaboration, '$.security_clearance') = 'confidential' THEN 2
             WHEN json_extract(or.elaboration, '$.security_clearance') = 'public' THEN 1
             ELSE 0 END
    ) as avg_clearance_level
FROM organization_role or
JOIN party p ON or.person_id = p.party_id
JOIN party org ON or.organization_id = org.party_id
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
WHERE or.deleted_at IS NULL
GROUP BY org.party_id, ort.organization_role_type_id
ORDER BY org.party_name, people_with_role DESC;
```

### Role Hierarchy Analysis
```sql
-- Analyze reporting relationships and management hierarchy
SELECT 
    manager_p.party_name as manager_name,
    manager_ort.value as manager_role,
    COUNT(DISTINCT report_or.person_id) as direct_reports,
    org.party_name as organization,
    json_extract(manager_or.elaboration, '$.department') as department
FROM organization_role manager_or
JOIN party manager_p ON manager_or.person_id = manager_p.party_id
JOIN organization_role_type manager_ort ON manager_or.organization_role_type_id = manager_ort.organization_role_type_id
JOIN party org ON manager_or.organization_id = org.party_id
LEFT JOIN organization_role report_or ON manager_or.organization_id = report_or.organization_id
    AND json_extract(report_or.elaboration, '$.reporting_manager') = manager_or.person_id
    AND report_or.deleted_at IS NULL
WHERE manager_ort.code IN ('manager', 'admin')
    AND manager_or.deleted_at IS NULL
GROUP BY manager_or.organization_role_id
HAVING direct_reports > 0
ORDER BY direct_reports DESC;
```

### Cross-Organizational Access Analysis
```sql
-- Find people with roles in multiple organizations
SELECT 
    p.party_name as person_name,
    COUNT(DISTINCT or.organization_id) as organization_count,
    GROUP_CONCAT(DISTINCT org.party_name) as organizations,
    GROUP_CONCAT(DISTINCT ort.value) as role_types,
    COUNT(CASE WHEN ort.code = 'admin' THEN 1 END) as admin_roles,
    COUNT(CASE WHEN ort.code = 'manager' THEN 1 END) as manager_roles
FROM organization_role or
JOIN party p ON or.person_id = p.party_id
JOIN party org ON or.organization_id = org.party_id
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
WHERE or.deleted_at IS NULL
GROUP BY or.person_id
HAVING organization_count > 1
ORDER BY admin_roles DESC, manager_roles DESC, organization_count DESC;
```

## Role Elaboration Examples

### Administrative Role Details
```json
{
  "role_assignment": {
    "start_date": "2023-01-15",
    "end_date": null,
    "assignment_reason": "promoted_to_admin",
    "approval_required": true,
    "approved_by": "PERSON-CEO-001"
  },
  "organizational_context": {
    "department": "Information Technology",
    "cost_center": "CC-IT-001",
    "reporting_manager": "PERSON-CTO-001",
    "location": "Boston HQ",
    "office_number": "3-401"
  },
  "access_permissions": {
    "system_admin": true,
    "user_management": true,
    "security_admin": true,
    "audit_access": true,
    "financial_data": false
  },
  "security_profile": {
    "security_clearance": "secret",
    "background_check_date": "2023-01-10",
    "access_level": "level_4",
    "multi_factor_required": true
  },
  "management_scope": {
    "direct_reports": [
      "PERSON-ANALYST-001",
      "PERSON-ANALYST-002",
      "PERSON-SUPPORT-001"
    ],
    "managed_systems": [
      "surveillance_infrastructure",
      "compliance_monitoring",
      "identity_management"
    ],
    "budget_authority": 50000
  }
}
```

### Analyst Role Details
```json
{
  "role_assignment": {
    "start_date": "2023-03-01",
    "end_date": null,
    "assignment_type": "permanent",
    "probation_period_end": "2023-06-01"
  },
  "functional_responsibilities": {
    "primary_function": "security_analysis",
    "specialization": "threat_intelligence",
    "tools_access": [
      "security_dashboard",
      "log_analysis_platform",
      "threat_intel_feeds"
    ],
    "data_access_scope": ["security_logs", "network_traffic", "endpoint_data"]
  },
  "operational_details": {
    "shift_schedule": "standard_business_hours",
    "on_call_rotation": true,
    "escalation_level": 2,
    "incident_response_role": "primary_analyst"
  },
  "compliance_requirements": {
    "required_training": [
      "security_awareness",
      "incident_response",
      "data_privacy"
    ],
    "certification_requirements": ["security+", "cissp_preferred"],
    "audit_participation": "monthly_reviews"
  },
  "performance_metrics": {
    "alerts_processed_target": 50,
    "incident_resolution_sla": "4_hours",
    "quality_score_target": 95,
    "training_hours_annual": 40
  }
}
```

### Temporary Contractor Role
```json
{
  "role_assignment": {
    "start_date": "2024-01-15",
    "end_date": "2024-07-15",
    "assignment_type": "temporary_contractor",
    "contract_number": "CONTRACT-2024-001",
    "sponsor": "PERSON-MANAGER-002"
  },
  "access_limitations": {
    "restricted_systems": [
      "hr_systems",
      "financial_reporting",
      "executive_communications"
    ],
    "data_access_scope": ["project_data_only"],
    "physical_access": ["building_main", "floor_2_west"],
    "network_access": "guest_vlan_only"
  },
  "project_context": {
    "project_name": "Compliance Automation Enhancement",
    "project_code": "PROJ-COMP-2024-001",
    "deliverables": [
      "automation_scripts",
      "process_documentation",
      "training_materials"
    ],
    "milestone_reviews": ["monthly"]
  },
  "compliance_monitoring": {
    "background_check_level": "basic",
    "nda_signed": true,
    "activity_monitoring": "enhanced",
    "data_export_restrictions": true,
    "termination_procedure": "automatic_at_end_date"
  }
}
```

## Role Management Operations

### Role Assignment
```sql
-- Assign a new role to a person
INSERT INTO organization_role (
    organization_role_id,
    person_id,
    organization_id,
    organization_role_type_id,
    elaboration,
    created_by
) VALUES (
    'ROLE-NEW-ANALYST-001',
    'PERSON-NEWUSER-001',
    'ORG-ACME-001',
    'TYPE-ANALYST',
    '{
        "role_assignment": {
            "start_date": "2024-01-15",
            "assignment_reason": "new_hire",
            "probation_period_end": "2024-04-15"
        },
        "organizational_context": {
            "department": "Security Operations",
            "reporting_manager": "PERSON-MANAGER-001"
        },
        "access_permissions": {
            "security_dashboard": true,
            "incident_management": true,
            "admin_functions": false
        }
    }',
    'hr-administrator'
);
```

### Role Modification
```sql
-- Update role permissions and details
UPDATE organization_role 
SET elaboration = JSON_SET(
        COALESCE(elaboration, '{}'),
        '$.access_permissions.admin_functions', true,
        '$.role_assignment.promotion_date', '2024-02-15',
        '$.role_assignment.promotion_reason', 'exemplary_performance'
    ),
    updated_at = CURRENT_TIMESTAMP,
    updated_by = 'manager-001'
WHERE organization_role_id = 'ROLE-NEW-ANALYST-001'
    AND deleted_at IS NULL;
```

### Role Deactivation
```sql
-- Deactivate a role (soft delete with reason)
UPDATE organization_role 
SET deleted_at = CURRENT_TIMESTAMP,
    deleted_by = 'hr-administrator',
    activity_log = COALESCE(activity_log, '') || 
        CHAR(10) || datetime('now') || ': Role deactivated - employee transfer to different organization'
WHERE organization_role_id = 'ROLE-ANALYST-001'
    AND deleted_at IS NULL;
```

## Role-Based Query Patterns

### Permission Discovery
```sql
-- Find all permissions for a specific person across all organizations
SELECT 
    p.party_name as person_name,
    org.party_name as organization,
    ort.value as role_type,
    json_extract(or.elaboration, '$.access_permissions') as permissions,
    json_extract(or.elaboration, '$.security_profile.access_level') as access_level
FROM organization_role or
JOIN party p ON or.person_id = p.party_id
JOIN party org ON or.organization_id = org.party_id
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
WHERE p.party_name = 'John Smith'
    AND or.deleted_at IS NULL
ORDER BY org.party_name, ort.value;
```

### Department-Based Access Analysis
```sql
-- Analyze access patterns by department
SELECT 
    json_extract(or.elaboration, '$.organizational_context.department') as department,
    ort.value as role_type,
    COUNT(*) as role_count,
    COUNT(CASE WHEN json_extract(or.elaboration, '$.access_permissions.admin_functions') = 'true' THEN 1 END) as admin_access_count,
    ROUND(
        COUNT(CASE WHEN json_extract(or.elaboration, '$.access_permissions.admin_functions') = 'true' THEN 1 END) * 100.0 / COUNT(*), 
        2
    ) as admin_percentage
FROM organization_role or
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
WHERE or.deleted_at IS NULL
    AND json_extract(or.elaboration, '$.organizational_context.department') IS NOT NULL
GROUP BY department, ort.value
ORDER BY department, admin_percentage DESC;
```

### Compliance Audit Queries
```sql
-- Generate compliance report for access reviews
SELECT 
    p.party_name as person_name,
    org.party_name as organization,
    ort.value as role_type,
    json_extract(or.elaboration, '$.role_assignment.start_date') as role_start_date,
    json_extract(or.elaboration, '$.security_profile.security_clearance') as security_clearance,
    json_extract(or.elaboration, '$.security_profile.background_check_date') as background_check_date,
    CASE 
        WHEN json_extract(or.elaboration, '$.role_assignment.end_date') IS NOT NULL 
        THEN 'TEMPORARY'
        ELSE 'PERMANENT'
    END as role_duration_type,
    CASE 
        WHEN datetime(json_extract(or.elaboration, '$.security_profile.background_check_date'), '+1 year') < datetime('now')
        THEN 'EXPIRED'
        ELSE 'CURRENT'
    END as background_check_status
FROM organization_role or
JOIN party p ON or.person_id = p.party_id
JOIN party org ON or.organization_id = org.party_id
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
WHERE or.deleted_at IS NULL
    AND ort.code IN ('admin', 'manager')
ORDER BY background_check_status DESC, org.party_name, p.party_name;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Role management performance indexes
CREATE INDEX IF NOT EXISTS idx_org_role_person ON organization_role(person_id);
CREATE INDEX IF NOT EXISTS idx_org_role_organization ON organization_role(organization_id);
CREATE INDEX IF NOT EXISTS idx_org_role_type ON organization_role(organization_role_type_id);
CREATE INDEX IF NOT EXISTS idx_org_role_person_org ON organization_role(person_id, organization_id);
CREATE INDEX IF NOT EXISTS idx_org_role_active ON organization_role(deleted_at);
CREATE INDEX IF NOT EXISTS idx_org_role_created ON organization_role(created_at);
```

## AI Questions This Document Should Answer

### Role Management Basics
- How do I assign roles to people in organizations?
- What types of roles are available and what do they control?
- How do I find out what roles someone has across different organizations?
- What happens when someone's role changes or ends?

### Access Control
- How do roles determine what someone can access in the system?
- What permissions are associated with different role types?
- How do I control access to specific systems or data based on roles?
- What security considerations exist for role-based access control?

### Organizational Structure
- How do roles reflect organizational hierarchy and reporting relationships?
- How do I track managers and their direct reports through the role system?
- What cross-organizational access patterns are supported?
- How are departments and business units represented in role assignments?

### Compliance and Auditing
- What audit capabilities exist for role assignments and changes?
- How do I generate compliance reports for access reviews?
- What background check and security clearance tracking is available?
- How are temporary roles and contractor access managed?

### Multi-Organization Management
- How do people have different roles in different organizations?
- What happens when someone transfers between organizations?
- How are cross-organizational privileges and access managed?
- What reporting capabilities exist for multi-tenant role analysis?

*(AI note: When answering questions about access control, always connect roles back to the underlying party identity system and explain how roles build on top of basic party relationships to provide fine-grained access control.)*