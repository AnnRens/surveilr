---
title: "Party Identity Management - Universal Identity and Relationship System"
audience: ["Identity Management Specialist", "Data Engineer", "Compliance Officer", "AI Assistant"]
domain: ["Identity Management", "Relationships", "Multi-Tenant Architecture", "Access Control"]
expertise_level: "Technical"
document_type: "system_reference"
retrieval_priority: high
version: "v1.0"
ai_context: |
  This describes Surveilr's universal identity system where ALL entities (people, organizations, 
  systems, devices) are managed as "parties" with relationships. When users ask about "identity 
  management", "organizations", "people", or "relationships", they're asking about the party system.
ai_scope: |
  Covers party-centric identity management and relationship modeling.
  Does NOT cover device-specific details or role-based access - see related documents.
related_docs: ["organization_role_management.md", "device_party_relationships.md"]
---

## Purpose

The party identity management system provides Surveilr's foundational identity and relationship management layer through a party-centric design where all entities (persons, organizations, systems, devices) are modeled as parties with specific types and relationships. This unified approach enables multi-tenant resource surveillance, cross-organizational relationships, and comprehensive audit trails.

*(AI note: When users ask about "identity management" or "who has access to what", explain that EVERYTHING in Surveilr starts with the party system. A party can be a person, organization, system, or device - it's the universal identity concept.)*

The party system provides unified identity management, flexible many-to-many relationships, scalable multi-tenant architecture, and complete compliance tracking for organizational governance requirements.

*(AI note: This is about WHO and WHAT entities exist in the system, not about technical device details or specific access permissions. Those are handled in related systems that build on top of party identity.)*

## Core Party Concepts

### Party-Centric Design Philosophy
**Everything is a Party**: All entities in Surveilr are modeled as parties, providing:
- **Unified Identity Model**: Single concept for persons, organizations, systems, devices
- **Flexible Relationship Management**: Many-to-many relationships between any party types
- **Scalable Multi-Tenancy**: Parties can represent different organizational tenants
- **Cross-Tenant Relationships**: Support for inter-organizational collaboration

### Party Type Categories
**Major party categories in the system**:
- **person** - Individual human beings (employees, contractors, external users)
- **organization** - Companies, agencies, departments, business units
- **system** - Automated systems, services, applications
- **device** - IoT devices, surveillance equipment, monitoring systems
- **group** - Collections of parties for access control and management

*(AI note: When users ask "what types of entities can be managed", refer to these party types. Each type has specialized tables but shares the common party foundation.)*

## Schema Tables

### party_type - Entity Classification System

**Purpose**: Defines the types of parties in the system, providing classification for different entity types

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

### party - Universal Identity Table

**Purpose**: The central entity table representing all parties in the surveillance ecosystem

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

**Purpose**: Defines the types of relationships that can exist between parties

```sql
CREATE TABLE "party_relation_type" (
    "party_relation_type_id" ULID PRIMARY KEY NOT NULL,
    "code" TEXT /* UNIQUE COLUMN */ NOT NULL,
    "value" TEXT NOT NULL,
    -- ... standard audit fields
    UNIQUE("code")
);
```

**Common Relationship Types**:
- **subsidiary** - Organization-to-organization ownership
- **employee** - Person-to-organization employment
- **contractor** - Person-to-organization temporary relationship
- **partner** - Organization-to-organization business partnership
- **vendor** - Organization-to-organization service provider
- **client** - Organization-to-organization customer relationship
- **parent** - Organization hierarchy relationships
- **manager** - Person-to-person reporting relationships

### party_relation - Relationship Network

**Purpose**: Establishes relationships between parties, enabling complex organizational structures and network analysis

```sql
CREATE TABLE "party_relation" (
    "party_relation_id" VARCHAR PRIMARY KEY NOT NULL,
    "party_id" VARCHAR NOT NULL,
    "related_party_id" VARCHAR NOT NULL,
    "relation_type_id" ULID NOT NULL,
    "elaboration" TEXT CHECK(json_valid(elaboration) OR elaboration IS NULL),
    -- ... standard audit fields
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

## Party Identity Examples

### Person Party
```sql
-- Create a person party
INSERT INTO party (party_id, party_type_id, party_name, elaboration) VALUES (
    'PARTY-PERSON-001',
    'TYPE-PERSON',
    'John Smith',
    '{
        "contact_info": {
            "email": "john.smith@company.com",
            "phone": "+1-555-0123"
        },
        "security_clearance": "SECRET",
        "department": "IT Operations",
        "employee_id": "EMP-12345"
    }'
);
```

### Organization Party
```sql
-- Create an organization party
INSERT INTO party (party_id, party_type_id, party_name, elaboration) VALUES (
    'PARTY-ORG-001',
    'TYPE-ORGANIZATION',
    'ACME Corporation',
    '{
        "business_info": {
            "tax_id": "12-3456789",
            "industry": "Technology",
            "employee_count": 250
        },
        "compliance_frameworks": ["SOX", "HIPAA", "PCI-DSS"],
        "headquarters": {
            "address": "100 Technology Drive, Boston, MA 02101",
            "timezone": "America/New_York"
        }
    }'
);
```

### System Party
```sql
-- Create a system party
INSERT INTO party (party_id, party_type_id, party_name, elaboration) VALUES (
    'PARTY-SYSTEM-001',
    'TYPE-SYSTEM',
    'Compliance Monitoring System',
    '{
        "system_info": {
            "version": "2.1.0",
            "environment": "production",
            "api_endpoint": "https://compliance.company.com/api"
        },
        "capabilities": [
            "automated_scanning",
            "policy_enforcement",
            "reporting"
        ],
        "sla_requirements": {
            "availability": "99.9%",
            "response_time_ms": 500
        }
    }'
);
```

## Common Query Patterns

### Party Discovery and Classification
```sql
-- Find all parties by type
SELECT 
    p.party_id,
    p.party_name,
    pt.value as party_type,
    p.created_at,
    json_extract(p.elaboration, '$.contact_info.email') as email,
    json_extract(p.elaboration, '$.department') as department
FROM party p
JOIN party_type pt ON p.party_type_id = pt.party_type_id
WHERE pt.code = 'person'
    AND p.deleted_at IS NULL
ORDER BY p.party_name;
```

### Relationship Network Analysis
```sql
-- Find all relationships for a specific party
SELECT 
    p1.party_name as from_party,
    pt1.value as from_type,
    prt.value as relationship_type,
    p2.party_name as to_party,
    pt2.value as to_type,
    pr.created_at as relationship_established,
    json_extract(pr.elaboration, '$.start_date') as start_date,
    json_extract(pr.elaboration, '$.status') as status
FROM party_relation pr
JOIN party p1 ON pr.party_id = p1.party_id
JOIN party p2 ON pr.related_party_id = p2.party_id
JOIN party_type pt1 ON p1.party_type_id = pt1.party_type_id
JOIN party_type pt2 ON p2.party_type_id = pt2.party_type_id
JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
WHERE p1.party_id = 'PARTY-PERSON-001'
    AND pr.deleted_at IS NULL
ORDER BY pr.created_at;
```

### Multi-Tenant Party Analysis
```sql
-- Analyze party distribution across organizational tenants
SELECT 
    org.party_name as organization,
    pt.value as party_type,
    COUNT(*) as party_count,
    MIN(p.created_at) as first_party_created,
    MAX(p.created_at) as latest_party_created
FROM party p
JOIN party_type pt ON p.party_type_id = pt.party_type_id
JOIN party_relation pr ON p.party_id = pr.party_id
JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
JOIN party org ON pr.related_party_id = org.party_id
JOIN party_type org_pt ON org.party_type_id = org_pt.party_type_id
WHERE prt.code IN ('employee', 'contractor', 'member')
    AND org_pt.code = 'organization'
    AND p.deleted_at IS NULL
    AND pr.deleted_at IS NULL
GROUP BY org.party_id, pt.party_type_id
ORDER BY organization, party_count DESC;
```

### Relationship Hierarchy Analysis
```sql
-- Build organizational hierarchy using recursive CTE
WITH RECURSIVE org_hierarchy AS (
    -- Root organizations (no parent relationship)
    SELECT 
        p.party_id,
        p.party_name,
        NULL as parent_party_id,
        0 as hierarchy_level
    FROM party p
    JOIN party_type pt ON p.party_type_id = pt.party_type_id
    WHERE pt.code = 'organization'
        AND NOT EXISTS (
            SELECT 1 FROM party_relation pr
            JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
            WHERE pr.party_id = p.party_id 
                AND prt.code = 'subsidiary'
                AND pr.deleted_at IS NULL
        )
        AND p.deleted_at IS NULL
    
    UNION ALL
    
    -- Child organizations
    SELECT 
        p.party_id,
        p.party_name,
        parent.party_id,
        parent.hierarchy_level + 1
    FROM party p
    JOIN party_relation pr ON p.party_id = pr.party_id
    JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
    JOIN org_hierarchy parent ON pr.related_party_id = parent.party_id
    WHERE prt.code = 'subsidiary'
        AND parent.hierarchy_level < 10  -- Prevent infinite recursion
        AND p.deleted_at IS NULL
        AND pr.deleted_at IS NULL
)
SELECT 
    PRINTF('%*s%s', hierarchy_level * 2, '', party_name) as organization_hierarchy,
    hierarchy_level,
    party_id
FROM org_hierarchy 
ORDER BY hierarchy_level, party_name;
```

## Party Elaboration Examples

### Person Elaboration (Employee Details)
```json
{
  "personal_info": {
    "employee_id": "EMP-12345",
    "hire_date": "2023-01-15",
    "department": "Cybersecurity Operations",
    "job_title": "Senior Security Analyst",
    "manager_party_id": "PARTY-PERSON-MGR-001"
  },
  "contact_info": {
    "work_email": "john.smith@company.com",
    "work_phone": "+1-555-0123",
    "office_location": "Boston HQ, Floor 3",
    "emergency_contact": {
      "name": "Jane Smith",
      "relationship": "spouse",
      "phone": "+1-555-0456"
    }
  },
  "security_profile": {
    "security_clearance": "SECRET",
    "background_check_date": "2023-01-10",
    "access_level": "level_3",
    "certifications": ["CISSP", "CISM", "Security+"]
  },
  "organizational_context": {
    "cost_center": "CC-SEC-001",
    "business_unit": "Information Security",
    "reports_to": "PARTY-PERSON-MGR-001",
    "direct_reports": []
  }
}
```

### Organization Elaboration (Company Details)
```json
{
  "business_information": {
    "legal_name": "ACME Corporation",
    "dba_names": ["ACME Tech", "ACME Solutions"],
    "tax_id": "12-3456789",
    "duns_number": "123456789",
    "industry_codes": ["NAICS-541511", "SIC-7371"]
  },
  "corporate_structure": {
    "business_type": "Corporation",
    "incorporation_state": "Delaware",
    "incorporation_date": "2010-03-15",
    "fiscal_year_end": "12-31",
    "stock_symbol": "ACME"
  },
  "operational_details": {
    "employee_count": 250,
    "annual_revenue": 50000000,
    "office_locations": 3,
    "primary_timezone": "America/New_York",
    "business_hours": "09:00-17:00 EST"
  },
  "compliance_requirements": {
    "frameworks": ["SOX", "HIPAA", "PCI-DSS", "ISO-27001"],
    "audit_cycle": "annual",
    "data_retention_policy": "7_years",
    "privacy_regulations": ["GDPR", "CCPA"]
  },
  "contact_information": {
    "headquarters": {
      "address": "100 Technology Drive",
      "city": "Boston",
      "state": "MA",
      "zip": "02101",
      "country": "USA"
    },
    "main_phone": "+1-617-555-0100",
    "website": "https://www.acme-corp.com"
  }
}
```

### Relationship Elaboration (Employment Details)
```json
{
  "employment_details": {
    "start_date": "2023-01-15",
    "end_date": null,
    "employment_type": "full_time",
    "status": "active",
    "probation_period_end": "2023-04-15"
  },
  "position_information": {
    "job_title": "Senior Security Analyst",
    "department": "Cybersecurity Operations",
    "cost_center": "CC-SEC-001",
    "reporting_manager": "PARTY-PERSON-MGR-001",
    "location": "Boston HQ"
  },
  "compensation_details": {
    "salary_grade": "L4",
    "review_cycle": "annual",
    "next_review_date": "2024-01-15",
    "benefits_eligible": true
  },
  "access_and_permissions": {
    "access_level": "level_3",
    "system_access": ["surveilr", "compliance_portal", "security_tools"],
    "physical_access": ["building_main", "floor_3", "datacenter"],
    "data_classifications": ["internal", "confidential"]
  }
}
```

## Multi-Tenant Architecture Patterns

### Tenant Isolation Strategy
```sql
-- Find all parties associated with a specific tenant organization
WITH tenant_parties AS (
    SELECT DISTINCT p.party_id, p.party_name, pt.value as party_type
    FROM party p
    JOIN party_type pt ON p.party_type_id = pt.party_type_id
    JOIN party_relation pr ON p.party_id = pr.party_id
    JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
    WHERE pr.related_party_id = 'TENANT-ORG-001'  -- Specific tenant
        AND prt.code IN ('employee', 'contractor', 'member', 'device_owner')
        AND p.deleted_at IS NULL
        AND pr.deleted_at IS NULL
)
SELECT * FROM tenant_parties
ORDER BY party_type, party_name;
```

### Cross-Tenant Relationship Management
```sql
-- Identify relationships that cross tenant boundaries
SELECT 
    t1.tenant_name as tenant_1,
    p1.party_name as party_1,
    prt.value as relationship_type,
    p2.party_name as party_2,
    t2.tenant_name as tenant_2,
    pr.created_at as relationship_date
FROM party_relation pr
JOIN party p1 ON pr.party_id = p1.party_id
JOIN party p2 ON pr.related_party_id = p2.party_id
JOIN party_relation_type prt ON pr.relation_type_id = prt.party_relation_type_id
-- Subquery to find tenant for party 1
JOIN (
    SELECT DISTINCT pr.party_id, tenant_org.party_name as tenant_name
    FROM party_relation pr
    JOIN party tenant_org ON pr.related_party_id = tenant_org.party_id
    JOIN party_type pt ON tenant_org.party_type_id = pt.party_type_id
    WHERE pt.code = 'organization' AND pr.deleted_at IS NULL
) t1 ON p1.party_id = t1.party_id
-- Subquery to find tenant for party 2  
JOIN (
    SELECT DISTINCT pr.party_id, tenant_org.party_name as tenant_name
    FROM party_relation pr
    JOIN party tenant_org ON pr.related_party_id = tenant_org.party_id
    JOIN party_type pt ON tenant_org.party_type_id = pt.party_type_id
    WHERE pt.code = 'organization' AND pr.deleted_at IS NULL
) t2 ON p2.party_id = t2.party_id
WHERE t1.tenant_name != t2.tenant_name  -- Cross-tenant relationships
    AND pr.deleted_at IS NULL
ORDER BY relationship_date DESC;
```

## Performance Optimization

### Recommended Indexes
```sql
-- Core party system performance indexes
CREATE INDEX IF NOT EXISTS idx_party_type_name ON party(party_type_id, party_name);
CREATE INDEX IF NOT EXISTS idx_party_name ON party(party_name);
CREATE INDEX IF NOT EXISTS idx_party_created ON party(created_at);
CREATE INDEX IF NOT EXISTS idx_party_relation_parties ON party_relation(party_id, related_party_id);
CREATE INDEX IF NOT EXISTS idx_party_relation_type ON party_relation(relation_type_id);
CREATE INDEX IF NOT EXISTS idx_party_type_code ON party_type(code);
CREATE INDEX IF NOT EXISTS idx_party_relation_type_code ON party_relation_type(code);
```

## AI Questions This Document Should Answer

### Identity Management Basics
- How does Surveilr's universal identity system work?
- What is a party and how are different entity types managed?
- How do I create and manage identities for people, organizations, and systems?
- What information is stored for each party type?

### Relationship Management
- How do I establish relationships between different parties?
- What types of relationships are supported in the system?
- How do I track organizational hierarchies and reporting structures?
- How are relationship changes audited and managed?

### Multi-Tenant Architecture
- How does the party system support multi-tenant deployments?
- How do I isolate parties and relationships by tenant organization?
- What cross-tenant relationship capabilities exist?
- How do I analyze party distribution across different tenants?

### Data Organization
- How do I find all parties of a specific type or in a specific organization?
- How do I analyze relationship networks and organizational structures?
- What query patterns exist for party hierarchy analysis?
- How do I track party lifecycle and change history?

### Integration and Compliance
- How does the party system integrate with device management and access control?
- What audit and compliance capabilities exist for identity management?
- How do I generate reports for organizational governance requirements?
- What data privacy and security considerations exist for party information?

*(AI note: When answering questions about identity or access management, always start with the party system as the foundation. Everything else in Surveilr builds on top of party identity - roles, device access, content ownership, etc.)*