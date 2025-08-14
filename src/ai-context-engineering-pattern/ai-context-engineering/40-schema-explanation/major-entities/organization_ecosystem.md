---
title: "Schema: Organization Ecosystem - Identity and Relationship Management"
audience: ["Data Engineer", "Identity Management Specialist", "Compliance Officer", "Multi-Tenant Administrator"]
domain: ["Identity Management", "Governance", "Multi-Tenant", "Access Control"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
---

## Purpose

The organization ecosystem is Surveilr's foundational identity and relationship management layer that provides comprehensive party-based identity management, organizational structure tracking, and relationship management for resource surveillance systems. This ecosystem enables multi-tenant resource surveillance, access control, device ownership tracking, and organizational compliance management through a unified party-centric design.

The ecosystem supports complex organizational structures, cross-organizational relationships, role-based access control, and complete audit trails for compliance and security requirements.

## Architecture Overview

### Party-Centric Design
The ecosystem uses a **party-centric approach** where all entities (persons, organizations, systems, devices) are modeled as parties with specific types and relationships. This provides:
- **Unified Identity Management**: Single party concept for persons and organizations
- **Flexible Relationships**: Many-to-many relationships between any parties
- **Role-Based Access**: Organization-specific roles and permissions
- **Device Attribution**: Clear ownership and access control for surveillance devices
- **Audit Trail**: Complete change tracking for compliance and security

### Multi-Tenant Architecture
- **Tenant Isolation**: Parties can represent different organizational tenants
- **Cross-Tenant Relationships**: Support for inter-organizational relationships
- **Resource Attribution**: Clear ownership and access control for all resources
- **Scalable Permissions**: Role-based access control across multiple organizations

## Core Schema Entities

### party_type - Entity Classification System

**Purpose**: Defines the types of parties in the system, providing classification for different entity types.

```sql
CREATE TABLE "party_type" (
    "party_type_id" ULID PRIMARY KEY NOT NULL,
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

**Common Party Types**:
- **person**: Individual human beings
- **organization**: Companies, agencies, departments
- **system**: Automated systems or services
- **device**: IoT devices or surveillance equipment
- **group**: Collections of parties for access control

### party - Universal Identity Table

**Purpose**: The central entity table representing all parties (persons, organizations, systems) in the surveillance ecosystem.

```sql
CREATE TABLE "party" (
    "party_id" VARCHAR PRIMARY KEY NOT NULL,
    "party_type_id" ULID NOT NULL,
    "party_name" TEXT NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    FOREIGN KEY("party_type_id") REFERENCES "party_type"("party_type_id")
);
```

**Key Features**:
- **Universal Identity**: Every entity in Surveilr has a party record
- **Type Polymorphism**: Same table structure supports different entity types
- **Extensible Metadata**: `elaboration` JSON field for type-specific attributes
- **Audit Trail**: Complete change tracking for compliance requirements
- **Soft Deletion**: Maintains data integrity while allowing logical deletion

### party_relation_type - Relationship Classifications

**Purpose**: Defines the types of relationships that can exist between parties.

```sql
CREATE TABLE "party_relation_type" (
    "party_relation_type_id" ULID PRIMARY KEY NOT NULL,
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

**Common Relationship Types**:
- **subsidiary**: Organization-to-organization ownership
- **employee**: Person-to-organization employment
- **contractor**: Person-to-organization temporary relationship
- **partner**: Organization-to-organization business partnership
- **vendor**: Organization-to-organization service provider
- **client**: Organization-to-organization customer relationship
- **parent**: Organization hierarchy relationships
- **manager**: Person-to-person reporting relationships

### party_relation - Relationship Network

**Purpose**: Establishes relationships between parties, enabling complex organizational structures and network analysis.

```sql
CREATE TABLE "party_relation" (
    "party_relation_id" VARCHAR PRIMARY KEY NOT NULL,
    "party_id" VARCHAR NOT NULL,
    "related_party_id" VARCHAR NOT NULL,
    "relation_type_id" ULID NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    FOREIGN KEY("party_id") REFERENCES "party"("party_id"),
    FOREIGN KEY("related_party_id") REFERENCES "party"("party_id"),
    FOREIGN KEY("relation_type_id") REFERENCES "party_relation_type"("party_relation_type_id"),
    UNIQUE("party_id", "related_party_id", "relation_type_id")
);
```

**Key Features**:
- **Bidirectional Relationships**: Can represent both directions of a relationship
- **Relationship Metadata**: `elaboration` JSON for relationship-specific data
- **Unique Constraints**: Prevents duplicate relationships
- **Temporal Tracking**: Start/end dates via elaboration for time-based relationships

### person - Individual Identity Details

**Purpose**: Stores detailed information about individual persons, extending the base party record with person-specific attributes.

```sql
CREATE TABLE "person" (
    "person_id" ULID PRIMARY KEY NOT NULL,
    "party_id" VARCHAR NOT NULL,
    "person_type_id" ULID NOT NULL,
    "person_first_name" TEXT NOT NULL,
    "person_middle_name" TEXT,
    "person_last_name" TEXT NOT NULL,
    "previous_name" TEXT,
    "honorific_prefix" TEXT,
    "honorific_suffix" TEXT,
    "gender_id" ULID NOT NULL,
    "sex_id" ULID NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    FOREIGN KEY("party_id") REFERENCES "party"("party_id"),
    FOREIGN KEY("person_type_id") REFERENCES "person_type"("person_type_id"),
    FOREIGN KEY("gender_id") REFERENCES "gender_type"("gender_type_id"),
    FOREIGN KEY("sex_id") REFERENCES "sex_type"("sex_type_id")
);
```

**Key Features**:
- **Full Name Management**: Support for complex naming conventions
- **Identity Linkage**: Links to base party record for unified identity
- **Demographic Data**: Gender and sex information for compliance
- **Historical Names**: Support for name changes and previous names
- **Professional Titles**: Honorific prefixes and suffixes

### organization - Organizational Entity Details

**Purpose**: Stores detailed information about organizations, extending the base party record with organization-specific attributes.

```sql
CREATE TABLE "organization" (
    "organization_id" ULID PRIMARY KEY NOT NULL,
    "party_id" VARCHAR NOT NULL,
    "name" TEXT NOT NULL,
    "alias" TEXT,
    "description" TEXT,
    "license" TEXT NOT NULL,
    "federal_tax_id_num" TEXT,
    "registration_date" DATE NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    "created_at" TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP,
    "created_by" TEXT DEFAULT 'UNKNOWN',
    "updated_at" TIMESTAMPTZ,
    "updated_by" TEXT,
    "deleted_at" TIMESTAMPTZ,
    "deleted_by" TEXT,
    "activity_log" TEXT,
    FOREIGN KEY("party_id") REFERENCES "party"("party_id")
);
```

**Key Features**:
- **Legal Identity**: Tax ID and registration information
- **Business Information**: Names, descriptions, and operational details
- **Licensing**: Business license and regulatory compliance data
- **Temporal Tracking**: Registration dates and organizational lifecycle

### organization_role - Role-Based Access Control

**Purpose**: Associates persons with specific roles in organizations, enabling role-based access control and organizational structure tracking.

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
- **Multi-Role Support**: Persons can have multiple roles in same organization
- **Cross-Organization**: Persons can have roles in multiple organizations
- **Role Metadata**: Detailed role information via elaboration
- **Access Control**: Foundation for permission and access management

### device_party_relationship - Multi-Tenant Device Management

**Purpose**: Establishes relationships between devices and parties, enabling multi-tenant device management and access control.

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
- **Access Control**: Foundation for device-based permissions
- **Ownership Tracking**: Clear accountability for device management
- **Relationship Types**: Different types of device-party associations

## Relationships

- **🔗 Party to Type**: `party.party_type_id` → `party_type.party_type_id`
- **🔗 Party Relations**: `party_relation.party_id` → `party.party_id`
- **🔗 Person to Party**: `person.party_id` → `party.party_id`
- **🔗 Organization to Party**: `organization.party_id` → `party.party_id`
- **🔗 Organization Roles**: `organization_role.person_id` → `party.party_id`
- **🔗 Device Relations**: `device_party_relationship.party_id` → `party.party_id`

## Sample Queries

### Organizational Structure Management
```sql
-- Find all employees in a specific organization
SELECT 
    p.party_name,
    per.person_first_name,
    per.person_last_name,
    ort.value as role_type,
    json_extract(or.elaboration, '$.department') as department
FROM organization_role or
JOIN party p ON or.person_id = p.party_id
JOIN person per ON p.party_id = per.party_id
JOIN organization_role_type ort ON or.organization_role_type_id = ort.organization_role_type_id
JOIN party org_party ON or.organization_id = org_party.party_id
WHERE org_party.party_name = 'ACME Corporation'
    AND or.deleted_at IS NULL;
```

### Multi-Tenant Device Access Analysis
```sql
-- Find all parties with access to specific devices
SELECT 
    d.name as device_name,
    p.party_name,
    pt.value as party_type,
    json_extract(dpr.elaboration, '$.relationship_type') as access_type,
    json_extract(dpr.elaboration, '$.access_level') as access_level
FROM device_party_relationship dpr
JOIN device d ON dpr.device_id = d.device_id
JOIN party p ON dpr.party_id = p.party_id
JOIN party_type pt ON p.party_type_id = pt.party_type_id
WHERE dpr.deleted_at IS NULL
    AND d.name LIKE '%monitoring%'
ORDER BY d.name, p.party_name;
```

### Relationship Network Analysis
```sql
-- Find relationship networks (parties connected to a specific party)
WITH party_network AS (
    SELECT DISTINCT
        pr.party_id,
        pr.related_party_id,
        prt.value as relationship_type,
        1 as degree
    FROM party_relation pr
    JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
    WHERE pr.party_id = 'PARTY-001'
        AND pr.deleted_at IS NULL
    
    UNION ALL
    
    SELECT DISTINCT
        pr.party_id,
        pr.related_party_id,
        prt.value as relationship_type,
        2 as degree
    FROM party_relation pr
    JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
    WHERE pr.party_id IN (
        SELECT related_party_id 
        FROM party_relation 
        WHERE party_id = 'PARTY-001' AND deleted_at IS NULL
    )
    AND pr.deleted_at IS NULL
)
SELECT 
    pn.degree,
    p.party_name,
    pt.value as party_type,
    pn.relationship_type
FROM party_network pn
JOIN party p ON pn.related_party_id = p.party_id
JOIN party_type pt ON p.party_type_id = pt.party_type_id
ORDER BY pn.degree, p.party_name;
```

### Compliance and Security Analysis
```sql
-- Security clearance distribution
SELECT 
    json_extract(p.elaboration, '$.security_clearance') as clearance_level,
    COUNT(*) as person_count,
    ROUND(COUNT(*) * 100.0 / (SELECT COUNT(*) FROM person WHERE deleted_at IS NULL), 2) as percentage
FROM party p
JOIN person per ON p.party_id = per.party_id
WHERE p.deleted_at IS NULL
    AND per.deleted_at IS NULL
GROUP BY json_extract(p.elaboration, '$.security_clearance')
ORDER BY person_count DESC;
```

### Organizational Hierarchy Analysis
```sql
-- Build organizational hierarchy
WITH RECURSIVE org_hierarchy AS (
    -- Root organizations (no parent)
    SELECT 
        o.organization_id,
        p.party_name as org_name,
        NULL as parent_org_id,
        0 as level
    FROM organization o
    JOIN party p ON o.party_id = p.party_id
    WHERE json_extract(o.elaboration, '$.parent_organization') IS NULL
        AND o.deleted_at IS NULL
    
    UNION ALL
    
    -- Child organizations
    SELECT 
        o.organization_id,
        p.party_name,
        parent.organization_id,
        parent.level + 1
    FROM organization o
    JOIN party p ON o.party_id = p.party_id
    JOIN org_hierarchy parent ON json_extract(o.elaboration, '$.parent_organization') = parent.organization_id
    WHERE parent.level < 10  -- Prevent infinite recursion
        AND o.deleted_at IS NULL
)
SELECT * FROM org_hierarchy ORDER BY level, org_name;
```

## Integration Patterns

### Organization + Uniform Resource Intelligence
```sql
-- Link uniform resources to organizational ownership
SELECT 
    ur.uri,
    ur.nature,
    org.name as owning_organization,
    COUNT(*) as resource_count
FROM uniform_resource ur
JOIN device d ON json_extract(ur.elaboration, '$.device_id') = d.device_id
JOIN device_party_relationship dpr ON d.device_id = dpr.device_id
JOIN party org_party ON dpr.party_id = org_party.party_id
JOIN organization org ON org_party.party_id = org.party_id
WHERE dpr.deleted_at IS NULL
    AND json_extract(dpr.elaboration, '$.relationship_type') = 'owner'
    AND ur.deleted_at IS NULL
GROUP BY org.organization_id, org.name
ORDER BY resource_count DESC;
```

### Organization + Orchestration Integration
```sql
-- Track orchestration sessions by organizational responsibility
SELECT 
    os.orchestration_session_id,
    org.name as responsible_organization,
    COUNT(ose.orchestration_session_entry_id) as session_entries,
    os.orch_started_at,
    os.orch_finished_at
FROM orchestration_session os
JOIN party session_party ON json_extract(os.elaboration, '$.responsible_party_id') = session_party.party_id
JOIN organization org ON session_party.party_id = org.party_id
LEFT JOIN orchestration_session_entry ose ON os.orchestration_session_id = ose.session_id
WHERE os.orch_started_at >= datetime('now', '-7 days')
    AND os.deleted_at IS NULL
GROUP BY os.orchestration_session_id, org.name
ORDER BY os.orch_started_at DESC;
```

## Elaboration Examples

### Party Elaboration (Contact and Security)
```json
{
  "contact_info": {
    "email": "admin@company.com",
    "phone": "+1-555-0123",
    "address": {
      "street": "123 Main St",
      "city": "Boston",
      "state": "MA",
      "zip": "02101"
    }
  },
  "security_clearance": "SECRET",
  "department": "IT Operations",
  "cost_center": "CC-1001",
  "business_unit": "Infrastructure"
}
```

### Organization Elaboration (Business Details)
```json
{
  "industry_code": "NAICS-541511",
  "business_type": "LLC",
  "headquarters_address": {
    "street": "100 Technology Drive",
    "city": "Boston",
    "state": "MA",
    "zip": "02101",
    "country": "USA"
  },
  "compliance_frameworks": ["SOX", "HIPAA", "PCI-DSS"],
  "annual_revenue": 50000000,
  "employee_count": 250,
  "parent_organization": "ACME-CORP-001",
  "subsidiaries": ["ACME-TECH-001", "ACME-SERVICES-001"],
  "certifications": ["ISO-27001", "SOC-2-TYPE-II"]
}
```

### Organization Role Elaboration (Role Details)
```json
{
  "start_date": "2023-01-15",
  "end_date": null,
  "reporting_manager": "PERSON-MANAGER-001",
  "department": "Cybersecurity Operations",
  "cost_center": "CC-SEC-001",
  "access_level": "secret",
  "responsibilities": [
    "Security monitoring and analysis",
    "Incident response coordination",
    "Vulnerability assessment"
  ],
  "permissions": {
    "device_access": ["all_monitoring_devices"],
    "data_access": ["security_logs", "audit_trails"],
    "administrative": ["user_management", "policy_configuration"]
  }
}
```

## AI Questions This Document Should Answer

- How does the party-centric design enable unified identity management across different entity types?
- What relationship types are supported between parties and how are they managed?
- How does the organization ecosystem support multi-tenant surveillance and access control?
- What role-based access control capabilities exist for organizational structures?
- How are device ownership and access permissions managed through party relationships?
- What compliance and audit capabilities are built into the organization schema?
- How does the organization ecosystem integrate with uniform resources and orchestration?
- What organizational hierarchy and network analysis capabilities are supported?
- How are person and organization identities specialized while maintaining unified party management?
- What security and privacy considerations are addressed in the organization ecosystem design?