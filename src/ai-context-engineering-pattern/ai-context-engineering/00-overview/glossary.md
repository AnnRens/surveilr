---
title: "Surveilr Glossary: Core Terms and Schema Entities"
audience: ["Technical Team", "Business User", "AI Assistant"]
domain: ["Database", "Compliance", "Architecture"]
expertise_level: "Reference"
document_type: "glossary_reference"
retrieval_priority: high
version: "v1.0"
---

## Core Platform Concepts

### Surveilr
A secure, edge-based, SQL-first orchestration platform designed for compliance, cybersecurity, and evidence-driven decision-making. Surveilr collects, processes, and analyzes digital evidence across organizational technology stacks.

### Uniform Resource
Any digital artifact collected by Surveilr, including files, emails, database records, API responses, or log entries. Each uniform resource is uniquely identified by its content digest and categorized by its nature. Stored in the `uniform_resource` table.

### Evidence
Digital artifacts that provide proof or support for compliance, security, or operational requirements. Evidence in Surveilr is structured as uniform resources with rich metadata for traceability and analysis.

### Edge-Based Processing
Computational approach where data processing occurs at or near the location where data is generated, rather than in centralized data centers. Reduces latency, enhances security, and supports data sovereignty requirements.

### SQL-First Architecture
Design philosophy where all data operations use standard SQL interfaces, ensuring universal accessibility, transparency, and integration compatibility with existing tools.

## Schema Entities

### assurance_schema
Table storing data quality assurance definitions and validation frameworks. Contains schemas for JSON, XML, SQL constraints, and business rules that can be applied to validate evidence integrity and compliance standards.

### code_notebook_kernel  
Computational engines that execute code contained in notebook cells. Kernels support different programming languages (SQL, Python, Shell, Rhai, AI-Prompt) and enable programmable compliance automation.

### code_notebook_cell
Individual units of executable code within notebooks. Each cell contains interpretable code, governance policies, and parameter definitions. Cells enable automated compliance checks, security monitoring, and data analysis workflows.

### code_notebook_state
Records execution state transitions for notebook cells, tracking progression from initial to completed states. Provides audit trails for automated compliance processes and enables debugging of execution workflows.

### device
Physical or virtual systems that collect evidence within the Surveilr ecosystem. Each device has identification, boundary definitions, and state information. Devices are the source points for evidence collection.

### device_party_relationship
Association table linking devices to organizational parties (persons or organizations). Enables multi-tenant device management, access control, and accountability tracking for evidence collection sources.

### gender_type
Classification system for gender identity in person records. Supports diverse gender expressions and identities for comprehensive organizational identity management.

### orchestration_nature
Categorization of orchestration operations defining the type of workflow being executed. Common natures include verification & validation (v&v), deidentification, transformations, and notebooks execution.

### orchestration_session
Coordination mechanism for complex workflows involving multiple processing steps. Sessions provide transaction-like semantics for evidence processing, with complete audit trails and state management.

### orchestration_session_entry
Individual steps or operations within an orchestration session. Each entry represents a specific processing action with input sources, execution parameters, and outcome tracking.

### orchestration_session_exec
Execution records for orchestration sessions, tracking start times, completion status, and execution context. Provides operational intelligence for workflow performance and reliability analysis.

### orchestration_session_issue
Problem or exception records associated with orchestration sessions. Enables systematic tracking of processing issues, error conditions, and resolution actions.

### orchestration_session_state
State transition tracking for orchestration sessions, recording progression through lifecycle phases from initialization to completion or failure.

### organization
Detailed information about organizational entities extending base party records. Includes business registration data, tax identification, licensing information, and operational metadata.

### organization_role
Association between persons and their roles within organizations. Supports role-based access control, organizational structure tracking, and compliance responsibilities assignment.

### organization_role_type
Classification system for organizational roles defining different types of responsibilities and authorities within organizations (employee, manager, administrator, auditor, etc.).

### party
Universal identity table representing all entities (persons, organizations, systems) within the Surveilr ecosystem. Provides polymorphic identity management with type specialization.

### party_relation
Relationship definitions between parties enabling complex organizational structures and network analysis. Supports hierarchical relationships, business partnerships, and cross-organizational connections.

### party_relation_type
Classification system for party relationships defining different types of connections (subsidiary, employee, contractor, vendor, client, etc.).

### party_type
Classification system for party entities defining whether parties represent persons, organizations, systems, devices, or other entity types.

### person
Detailed information about individual persons extending base party records. Includes name components, demographic information, and person-specific metadata.

### person_type
Classification system for person entities defining roles or status within organizations (employee, contractor, consultant, administrator, auditor, visitor).

### sex_type
Classification system for biological sex in person records supporting medical and legal requirements for comprehensive identity management.

### uniform_resource
Core evidence registry table storing metadata about all digital artifacts collected by Surveilr. Each resource has unique identification via content digest, nature classification, and rich metadata for analysis.

### uniform_resource_transform
Transformation records showing relationships between original uniform resources and their processed versions. Enables tracking of evidence processing pipelines and data lineage.

### ur_ingest_session
Session management for evidence ingestion processes. Tracks collection activities, source systems, and ingestion parameters for audit trails and operational intelligence.

### ur_ingest_session_fs_path
File system path monitoring configuration within ingestion sessions. Defines which directories and files are monitored for evidence collection.

### ur_ingest_session_fs_path_entry
Individual file system entries discovered during ingestion sessions. Represents specific files or directories processed during evidence collection.

## Operational Concepts

### Ingest Session
Coordinated evidence collection process that gathers uniform resources from various sources (file systems, databases, APIs, etc.) within a defined time window and scope.

### Orchestration Session
Complex workflow coordination mechanism that manages multiple processing steps, state transitions, and dependencies for evidence analysis and compliance automation.

### Nature Classification
Categorization system for uniform resources based on their content type and purpose (file, email, database_record, api_response, log_entry, etc.).

### Content Digest
SHA-256 hash of uniform resource content used for unique identification, deduplication, and integrity verification. Ensures immutable evidence tracking.

### Elaboration
JSON-formatted metadata field available in most schema entities for storing additional context, configuration parameters, and extensible information.

### Governance
JSON-formatted policies and controls that define execution parameters, security requirements, and operational constraints for processing activities.

### Multi-Tenant Architecture
Design approach enabling multiple organizational contexts within a single Surveilr deployment, with proper isolation, access control, and audit segregation.

## AI and Automation Concepts

### Notebook-Driven Automation
Approach using executable code notebooks to implement compliance policies, security monitoring, and analytical workflows in a programmable, auditable manner.

### Evidence-Based Decision Making  
Decision-making methodology that relies on structured, verifiable evidence collected and analyzed through Surveilr rather than assumptions or incomplete information.

### Prompt-Friendly Evidence
Evidence structure and metadata designed to be effectively consumed by Large Language Models (LLMs) and AI assistants for automated analysis and question answering.

### Semantic Consistency
Design principle ensuring that evidence classification, relationships, and metadata follow consistent patterns that support both human understanding and machine reasoning.

## Compliance and Security Concepts

### Chain of Custody
Complete tracking of evidence from collection through processing to analysis, ensuring admissibility and integrity for compliance and legal purposes.

### Audit Trail
Comprehensive logging of all system activities, changes, and access patterns to support compliance requirements and forensic analysis.

### Data Sovereignty
Principle ensuring that evidence remains under appropriate organizational or jurisdictional control throughout its lifecycle.

### Compliance Framework
Structured approach to meeting regulatory or industry requirements (SOX, HIPAA, GDPR, PCI-DSS) through standardized evidence collection and analysis patterns.

## AI Questions This Document Should Answer

- What is a uniform resource in Surveilr?
- How does Surveilr implement multi-tenant architecture through party relationships?
- What are the core schema entities for orchestration and automation?
- How do code notebooks enable programmable compliance?
- What is the difference between ingest sessions and orchestration sessions?
- How does Surveilr maintain audit trails and chain of custody?
- What role do parties and organizations play in access control?
- How are evidence transformations tracked in the schema?
- What types of relationships can exist between parties?
- How does the elaboration field provide extensibility across schema entities?