---
id: i-798c
title: Generate Author Prompt
priority: 0
created_at: '2025-11-24 07:38:36'
tags:
  - author prompt generation
  - sudocode-executable
relationships:
  - from_id: i-798c
    from_uuid: 3fe05841-d0fb-4fb8-803b-a3bc3563afdb
    from_type: issue
    to_id: s-2rzo
    to_uuid: 17038983-6d63-4f3c-9c13-a79a998e3cca
    to_type: spec
    relationship_type: implements
    created_at: '2025-11-24 07:44:53'
    metadata: null
status: closed
closed_at: '2025-11-24 07:49:59'
execution:
  mode: sequential
  timeout: 10 minutes
  retry: 2
  environment: compliance-automation
---
# Generate Author Prompt

## Sudocode Transformation Documentation

**Date Modified**: 2025-11-27
**Transformation Type**: Standard Markdown → Sudocode-Executable Format
**Framework Reference**: [Sudocode Documentation](https://docs.sudocode.ai/why-sudocode)

### Overview of Changes

This document has been transformed from a standard markdown task file into a **Sudocode-executable specification**. Sudocode is a framework that makes documentation executable by AI agents through structured annotations, explicit dependencies, and role-based task assignments.

### Key Transformations Applied

#### 1. **Execution Metadata Added to Frontmatter**

**Original**: Basic YAML frontmatter with only issue tracking metadata
**Modified**: Added execution configuration block

```yaml
execution:
  mode: sequential          # Tasks execute one after another
  timeout: 10 minutes       # Maximum time allowed for execution
  retry: 2                  # Number of retry attempts on failure
  environment: compliance-automation  # Execution environment context
```

**Purpose**: Enables Sudocode agents to understand how to execute the workflow with proper timeouts, retry logic, and environment context.

**Tag Added**: `sudocode-executable` - Marks this file as Sudocode-compatible

---

#### 2. **Inputs Section - Explicit Data Requirements**

**Original**: No formal input declaration
**Modified**: Added structured Inputs section documenting all required data

**What Changed**:

- Listed Meta Prompt specification as input source
- Documented all control data fields needed:
  - Control ID: `SI.L3-3.14.1E`
  - Control Question
  - SCF Control and Domain
  - FII: `FII-SCF-CRY-0013`
- Specified frontmatter template requirements (14 fields)

**Purpose**: Makes explicit what data is required before task execution begins, enabling automated validation and data gathering.

---

#### 3. **Agent Roles Section - Capability Definitions**

**Original**: No agent role definitions
**Modified**: Added four specialized agent roles with expertise, access, and tools

**Agents Defined**:

1. **@agent:spec-analyzer**

   - Expertise: Technical specification analysis, compliance requirements parsing
   - Access: Meta prompt document, control specification schemas
   - Tools: Document parser, requirement extractor
2. **@agent:data-collector**

   - Expertise: Data extraction, structured data transformation
   - Access: Control databases, FII registries, compliance frameworks
   - Tools: API clients, data validators, schema mappers
3. **@agent:prompt-engineer**

   - Expertise: Compliance policy prompt engineering, YAML formatting, template application
   - Access: Meta prompt template, control data, output format specifications
   - Tools: Template engine, YAML validator, text formatter
4. **@agent:validator**

   - Expertise: Compliance requirements validation, quality assurance, schema validation
   - Access: Generated prompts, meta prompt specifications, compliance checklists
   - Tools: Schema validator, compliance checker, format validator

**Purpose**: Defines specialized AI agents with clear boundaries of responsibility, enabling distributed and parallel task execution by appropriate specialists.

---

#### 4. **Execution Steps - Task Lists with Agent Annotations**

**Original**: Simple GFM task list with basic steps:

```markdown
**Steps**
- [ ] Review the Author Meta Prompt specification
- [ ] Gather required control data
- [ ] Apply control data to meta prompt template
- [ ] Generate the final Author Prompt
- [ ] Validate generated prompt output
```

**Modified**: Enhanced with Sudocode annotations:

```markdown
**Execution Steps**
- [ ] Review and parse the Author Meta Prompt specification @agent:spec-analyzer @id:parse-spec
  - Extract all MANDATORY requirements
  - Identify output format requirements
  - Document frontmatter field requirements (14 fields)
  
- [ ] Gather and validate required control data @agent:data-collector @depends:parse-spec @id:gather-data
  [detailed sub-tasks...]
  
- [ ] Map control data to frontmatter template @agent:prompt-engineer @depends:gather-data @id:map-frontmatter
  [detailed sub-tasks...]
```

**Annotations Added**:

- **@agent:{role}** - Assigns specific agent to execute the task
- **@id:{identifier}** - Unique identifier for referencing the task
- **@depends:{id}** - Declares dependency on another task (enables proper sequencing)
- **Detailed sub-tasks** - Breaks down each step into specific, measurable actions

**Purpose**:

- Enables automated task assignment to appropriate agents
- Creates explicit execution order through dependency graph
- Makes tasks measurable and verifiable
- Allows parallel execution where no dependencies exist

---

#### 5. **Expected Outputs Section - Success Definitions**

**Original**: Generic expected results:

```markdown
**Expected Results**
- [ ] Author Prompt is generated successfully
- [ ] Generated prompt includes all required control data
- [ ] Prompt follows the meta prompt structure
- [ ] Output is ready for use in authoring workflow
```

**Modified**: Specific, measurable outputs with technical details:

```markdown
**Expected Outputs**
- [ ] Author Prompt file generated with valid YAML frontmatter
- [ ] All 14 frontmatter fields populated with correct control data
- [ ] Prompt body follows exact meta prompt structure
- [ ] Control ID `SI.L3-3.14.1E` and FII `FII-SCF-CRY-0013` correctly embedded
- [ ] No markdown code block wrappers around output
- [ ] All MANDATORY requirements preserved
- [ ] Output ready for immediate use in policy authoring workflow
```

**Purpose**: Provides concrete, testable success criteria that agents can validate against.

---

#### 6. **Acceptance Criteria - Validation Checklist**

**Original**: Not present
**Modified**: Added comprehensive acceptance criteria section

**What Was Added**:

- YAML frontmatter validation (all 14 fields)
- Control data insertion verification
- Output format compliance checks
- Guideline preservation validation (15 guidelines)
- Section order verification (10 MANDATORY sections)
- References section requirements
- No conversational filler check
- Prompt introduction text verification
- Downstream process readiness

**Purpose**: Provides automated validation checklist for the @agent:validator to verify task completion quality.

---

#### 7. **Success Metrics - Performance Tracking**

**Original**: Not present
**Modified**: Added quantifiable success metrics

```markdown
**Success Metrics**
- Execution time: < 10 minutes
- Validation pass rate: 100%
- Required fields populated: 14/14
- MANDATORY sections present: 10/10
- Format compliance: Pass
```

**Purpose**: Enables performance monitoring, SLA tracking, and continuous improvement of the automation process.

---

### Benefits of Sudocode Transformation

1. **Automation-Ready**: File can now be executed by AI agents without human interpretation
2. **Dependency Management**: Tasks execute in correct order through @depends annotations
3. **Role Clarity**: Each agent knows its responsibilities and available tools
4. **Validation Built-In**: Acceptance criteria enable automated quality checks
5. **Parallel Execution**: Independent tasks can run simultaneously
6. **Traceability**: @id tags enable progress tracking and debugging
7. **Retryability**: Execution metadata enables automatic retry on failure
8. **Measurability**: Success metrics enable performance monitoring

### Compatibility

- **Backward Compatible**: Can still be read as standard markdown documentation
- **Forward Compatible**: Ready for Sudocode agent execution
- **Human Readable**: All enhancements maintain markdown readability
- **Machine Executable**: Structured enough for automated processing

---

## Spry-Sudocode Syntax Enhancement Specification

**Framework Integration**: Full Sudocode compatibility for Spry
**Target Implementation**: Spry v2.0 with MCP server support
**Reference**: [Sudocode Documentation](https://docs.sudocode.ai/why-sudocode)

### 1. Core Sudocode Syntax Elements

#### 1.1 Relationship Annotations

**Syntax**: `@{relationship-type}:{target-id}`

```markdown
# Supported Relationship Types
@implements:SPEC-010      # Issue implements specification
@blocks:ISSUE-025         # Task blocks another task
@depends-on:ISSUE-003     # Task depends on completion of another
@discovered-from:ISSUE-012 # Found during implementation of another task
@relates-to:SPEC-005      # General relationship
@child-of:EPIC-001        # Hierarchical relationship
@parent-of:ISSUE-015      # Parent-child relationship
@references:DOC-003       # References external documentation
```

#### 1.2 Work Status Annotations

**Syntax**: `@status:{state}` with automatic state machine transitions

```markdown
# Status States
@status:open              # Ready to start
@status:claimed           # Agent claimed but not started
@status:in_progress       # Currently being worked on
@status:blocked           # Waiting on dependencies
@status:review            # Waiting for human review
@status:completed         # Successfully finished
@status:cancelled         # Cancelled/abandoned
@status:deferred          # Postponed to future cycle
```

#### 1.3 Agent Role System

**Enhanced Agent Syntax**: Multi-capability agent definitions

```yaml
# Extended Agent Definition
agent_profiles:
  backend-specialist:
    expertise: ["API design", "database modeling", "microservices"]
    access: ["database", "cloud-apis", "monitoring-tools"]
    tools: ["sqlalchemy", "docker", "kubernetes"]
    languages: ["python", "go", "sql"]
    constraints:
      - "no-direct-database-writes"
      - "follow-security-policies"
    working_hours: "24/7"  # or specific timezone
    
  frontend-specialist:
    expertise: ["React", "TypeScript", "UI/UX", "accessibility"]
    access: ["npm", "figma-api", "analytics-tools"]
    tools: ["webpack", "jest", "cypress"]
    languages: ["typescript", "javascript", "css"]
    constraints:
      - "follow-design-system"
      - "maintain-accessibility"
```

#### 1.4 Feedback Loop Syntax

**Bidirectional feedback annotations**:

```markdown
# Feedback Types
> **@feedback:implementation** (from ISSUE-025)
> Discovered during implementation: Stripe requires webhook signature verification.
> Created ISSUE-030 for webhook security implementation.

> **@feedback:clarification** (from ISSUE-015)
> Requirements unclear: Should user preferences persist across sessions?
> Requires product decision before proceeding.

> **@feedback:blocker** (from ISSUE-008)
> Cannot proceed: Missing API credentials for third-party service.
> Blocked until DevOps provides configuration.

> **@feedback:discovery** (from ISSUE-012)
> Found architectural issue: Current session storage won't scale.
> Recommend Redis migration - created SPEC-015.
```

#### 1.5 Multi-Agent Coordination

**Work claiming and coordination**:

```markdown
# Agent Coordination Annotations
@claimed-by:backend-agent-1    # Agent claimed this task
@claimed-at:2025-11-28T10:30:00Z
@estimated-duration:2h
@concurrent-safe:true          # Can be worked on by multiple agents
@exclusive-lock:false          # Requires exclusive access
@coordination-group:auth-team  # Group of related tasks
```

### 2. Enhanced Frontmatter Schema

#### 2.1 Sudocode-Compatible YAML Structure

```yaml
---
# Core Identification
id: ISSUE-025
type: issue  # spec | issue | epic | task | bug | feature
title: "Implement Stripe Payment Integration"
priority: 1  # 0=highest, 5=lowest
status: open
created_at: '2025-11-28T10:00:00Z'
updated_at: '2025-11-28T10:00:00Z'

# Sudocode Relationships
relationships:
  - type: implements
    target: SPEC-010
    created_at: '2025-11-28T10:00:00Z'
  - type: blocks
    target: ISSUE-026
    created_at: '2025-11-28T10:05:00Z'
  - type: depends-on
    target: ISSUE-024
    created_at: '2025-11-28T10:05:00Z'

# Agent Assignment
assigned_agents:
  - role: backend-specialist
    agent_id: agent-001
    claimed_at: '2025-11-28T10:15:00Z'
    estimated_completion: '2025-11-28T12:15:00Z'

# Work Coordination
work_metadata:
  estimated_effort: 2h
  complexity: medium  # low | medium | high | unknown
  requires_human_review: true
  can_run_parallel: false
  coordination_group: "payment-processing"

# Execution Configuration
execution:
  mode: sequential  # sequential | parallel | conditional
  timeout: 4h
  retry_count: 2
  environment: production
  required_tools: ["stripe-cli", "docker", "postgresql"]
  
# Feedback Tracking
feedback_requests:
  - type: clarification
    question: "Should we support multi-currency in MVP?"
    requested_at: '2025-11-28T10:30:00Z'
    status: pending
    priority: medium

# Artifact Tracking
artifacts:
  - type: code
    path: "src/payments/stripe.py"
    status: created
    created_at: '2025-11-28T11:00:00Z'
  - type: test
    path: "tests/payments/test_stripe.py"
    status: created
    created_at: '2025-11-28T11:15:00Z'
  - type: documentation
    path: "docs/payments.md"
    status: updated
    created_at: '2025-11-28T11:30:00Z'

# Tags and Metadata
tags: ["backend", "payments", "stripe", "api"]
labels:
  component: "payment-service"
  team: "backend-team"
  release: "v2.1.0"
---
```

### 3. Graph-Based Task Planning

#### 3.1 Dependency Declaration Syntax

```markdown
### Task Dependency Graph

```mermaid
graph TD
    A[ISSUE-001: Auth API Design] --> B[ISSUE-002: OAuth Implementation]
    B --> C[ISSUE-003: Token Storage]
    C --> D[ISSUE-004: Session Management]
    E[ISSUE-005: Logging] --> B
    F[ISSUE-006: Rate Limiting] --> D
```

#### Task Readiness Query
@query:ready-tasks
- [ ] ISSUE-001 (no blockers) ← READY
- [ ] ISSUE-005 (no blockers) ← READY  
- [x] ISSUE-002 (blocked by ISSUE-001)
- [x] ISSUE-003 (blocked by ISSUE-002)

#### Topological Ordering
@execution-order:topological
1. ISSUE-001, ISSUE-005 (parallel)
2. ISSUE-002 (after ISSUE-001)
3. ISSUE-003 (after ISSUE-002)
4. ISSUE-004, ISSUE-006 (after ISSUE-003, parallel)
```

### 4. MCP Server Integration

#### 4.1 MCP Resource Definitions

```markdown
### MCP Resources

**Resource**: `spry://context/{type}/{id}`
- `spry://context/spec/SPEC-010` - Individual specification
- `spry://context/issue/ISSUE-025` - Individual issue
- `spry://context/graph/dependencies` - Full dependency graph
- `spry://context/ready` - Ready-to-start tasks
- `spry://context/agent/{agent-id}/work` - Agent's assigned work
```

#### 4.2 MCP Tool Definitions

```markdown
### MCP Tools

**Tool**: `spry_create_issue`
- Creates new issue with relationships
- Parameters: title, spec_id, relationships, priority, agent_assignment

**Tool**: `spry_claim_work`
- Agent claims available work
- Parameters: issue_id, agent_id, estimated_duration

**Tool**: `spry_add_feedback`
- Adds implementation feedback to specs
- Parameters: target_id, feedback_type, content, related_issues

**Tool**: `spry_update_status`
- Updates task status with state machine validation
- Parameters: issue_id, new_status, completion_metadata

**Tool**: `spry_query_ready`
- Returns topologically-sorted ready work
- Parameters: agent_capabilities, priority_filter, component_filter
```

### 5. Context Storage Architecture

#### 5.1 Git-Native Structure

**Single-File Architecture**: The Spryfile.md itself is the git-tracked resource containing all context.

```
project-root/
├── Spryfile.md              # Complete context: specs, issues, relationships, feedback
├── other-context.md         # Additional context files as needed
└── .spry/                   # Generated artifacts only (not git-tracked)
    ├── context.sqlite       # Generated queryable database
    ├── graph.json           # Extracted relationship graph
    └── ready.json           # Cached ready-to-start tasks
```

**Key Principles**:
- **All Context in Markdown**: Specs, issues, relationships, feedback, agent profiles all within Spryfile.md
- **Git-Native**: Only markdown files are version-controlled
- **Generated Artifacts**: SQLite database and JSON indices are generated from markdown, not source of truth
- **Self-Contained**: Each Spryfile.md contains complete context for its scope
- **Distributed**: Multiple context files can reference each other via relationships

#### 5.2 Context Representation in Spryfile.md

**All context lives within the markdown file structure**:

```markdown
---
# Frontmatter contains structured metadata
relationships:
  - from_id: ISSUE-025
    to_id: SPEC-010
    relationship_type: implements
    created_at: '2025-11-28T10:01:00Z'
agent_assignments:
  - issue_id: ISSUE-025
    agent_role: backend-specialist
    claimed_at: '2025-11-28T10:15:00Z'
---

# Specifications
## SPEC-010: Payment Processing @id:spec-010 @priority:high

Requirements and architecture details...

> **@feedback:implementation** (from ISSUE-025 at 2025-11-28T10:45:00Z)
> Discovered: Stripe requires webhook signature verification
> Action: Created ISSUE-030 for webhook security

# Issues
## ISSUE-025: Stripe Integration @implements:spec-010 @status:in_progress

- [ ] Set up Stripe API client @agent:backend-specialist @id:setup-api
- [ ] Implement payment webhook handler @depends:setup-api @id:webhook-handler
- [x] Research webhook security requirements @completed-at:2025-11-28T10:45:00Z

### Artifacts Created
- src/payments/stripe.py (created 2025-11-28T11:00:00Z)
- tests/payments/test_stripe.py (created 2025-11-28T11:15:00Z)
```

**Generated Event Stream**: Extracted from markdown changes via git history and annotation parsing

### 6. CLI Command Extensions

#### 6.1 Sudocode-Compatible Commands

```bash
# Spec Management
spry spec create payment-processing
spry spec list --status=active
spry spec show SPEC-010

# Context Creation (adds to current Spryfile.md)
spry spec add payment-processing --section="## Payment Processing Spec"
spry issue add "Stripe integration" --implements=SPEC-010 --priority=1
spry task add "Setup API client" --issue=ISSUE-025 --agent=backend-specialist

# Relationship Management (updates frontmatter)
spry link ISSUE-025 implements SPEC-010
spry link ISSUE-026 depends-on ISSUE-025
spry graph --format=mermaid --output=graph.md

# Status Updates (modifies annotations in markdown)
spry claim ISSUE-025 --agent=backend-agent-1
spry status ISSUE-025 in_progress
spry complete ISSUE-025 --artifacts=src/payments/

# Feedback System (adds feedback blocks to markdown)
spry feedback add SPEC-010 --from=ISSUE-025 --type=implementation \
  --content="Stripe requires webhook signature verification"

# Queries (read from generated .spry/context.sqlite)
spry ready --agent=backend-specialist    # Shows ready tasks from current Spryfile.md
spry status --agent=all                  # Shows all agent assignments
spry query "issues blocked by authentication work"
spry sql "SELECT * FROM tasks WHERE status='ready' ORDER BY priority"

# Multi-file Context
spry list                    # List all *.md files with @id annotations
spry graph --global          # Show relationships across all context files
spry ready --global          # Show ready work across entire project
```

### 7. Integration Points

#### 7.1 Existing Spry Integration

```markdown
# How Sudocode enhances existing Spry capabilities:

**Task Orchestration** (lib/universal/task.ts)
+ Graph-based dependency resolution
+ Multi-agent work coordination
+ Automatic readiness detection

**Notebook Parsing** (lib/markdown/notebook/notebook.ts)
+ Sudocode annotation extraction
+ Relationship parsing from @-syntax
+ Feedback loop integration

**Annotation System** (lib/universal/code-comments.ts)
+ Extended @-syntax for Sudocode relationships
+ Multi-agent role assignments
+ Status state machine integration

**MCP Server** (planned: lib/mcp-server/)
+ Full Sudocode MCP protocol support
+ Agent coordination APIs
+ Context-as-code queries
```

### 8. Implementation Phases

#### Phase 1: Syntax Recognition (Week 1-2)
- [ ] Parse Sudocode annotations in markdown
- [ ] Extract relationship declarations
- [ ] Validate agent role assignments
- [ ] Support enhanced frontmatter schema

#### Phase 2: Graph Engine (Week 3-4)
- [ ] Build dependency graph from relationships
- [ ] Implement topological sorting
- [ ] Add readiness detection
- [ ] Create graph visualization

#### Phase 3: Multi-Agent Support (Week 5-6)
- [ ] Work claiming system
- [ ] Agent coordination
- [ ] Status state machine
- [ ] Conflict resolution

#### Phase 4: Feedback Loops (Week 7-8)
- [ ] Bidirectional spec updates
- [ ] Implementation discovery tracking
- [ ] Automated artifact linking
- [ ] Context evolution

#### Phase 5: Full MCP Integration (Week 9-10)
- [ ] Complete MCP server
- [ ] Agent API endpoints
- [ ] Context queries
- [ ] Performance optimization

---

## Specification

---

id: s-2rzo
title: Author Prompt from Meta Prompt
priority: 0
created_at: '2025-11-24 07:36:09'
tags:

- author prompt meta policy

---

Use the Policy Author Meta Prompt along with control data to generate the Policy Author Prompt that will be used to produce the Policy. Below is the meta prompt:

### Meta Prompt

#### Role

You are an expert prompt engineer specializing in cybersecurity and compliance automation. Your goal is to generate highly effective and machine-attestable compliance policies.

#### Task

Your task is to generate a comprehensive AI prompt that can be used by end-users to author policy content for Control: "Control id:SI.L3-3.14.1E, Control Question: Does the organization utilize hash algorithms to generate a hash value that can be used to validate the integrity of data and/or software?, SCF Control: Cryptographic Hash. SCF domain: Cryptographic Protections" (FII:FII-SCF-CRY-0013). The generated prompt must guide the AI to produce policies that are robust, clear, and primarily machine-attestable through Surveilr. The AI must incorporate specific attestation methods for each policy requirement, ensuring compliance with Surveilr's validation system. The generated policy must adhere to the following structure and guidelines.

**Key Concepts:**

- **Surveilr**: A platform designed to automate the collection, storage, and querying of compliance evidence.
- **Machine Attestation**: The validation of compliance evidence through automated systems (e.g., OSquery, API integrations, system logs).
- **Human Attestation**: The validation of compliance evidence by human actions (e.g., signed forms, manager reviews).

Surveilr automates compliance evidence collection and storage. Machine attestation is preferred and involves automating evidence validation through integrated tools, whereas human attestation is used when automation is not feasible.

**Machine Attestation Priority:**

For each policy requirement, provide concrete examples of automated evidence collection and validation. Focus on practical, automatable methods, such as:

- Using OSquery for endpoint configurations.
- Integrating APIs with cloud/SaaS providers for access controls.
- Ingesting system logs or configuration files into Surveilr.
- Automating scripts for evidence validation.

Ensure that the methods described are feasible and can be executed without manual intervention.

**Human Attestation (Fallback):**

Human attestation is required when automation cannot verify compliance. Provide specific actions that must be performed by human reviewers and how the evidence will be documented and stored. Examples include:

- A manager signing off on quarterly physical asset inventory.
- A signed report uploaded to Surveilr with reviewer metadata (date, reviewer name).

Always define how the human evidence will be stored and ingested into Surveilr.

**Primary Goal:**

The primary goal of the policy document is to maximize machine attestability. Each policy section must include clear attestation methods (either machine or human) to validate compliance. Failure to include attestation methods for any requirement results in automatic non-compliance.

**General Formatting Requirements:**

1. **Document Structure**:
   - Policy sections should use H2 headings (##).
   - Each section must describe the control requirement, suggest machine attestation methods, and provide human attestation methods where applicable.
   - Avoid including References subsections within the body of the policy. The References section should be the final section of the document.
2. **Markdown Elements**:
   - Use standard paragraphs, bullet points, bold text, and inline code for technical terms.
   - Use the following format for external citations: [Link Text](URL).
3. **Attestation Guidance**:
   - For **Machine Attestation**: Describe how automated evidence will be collected.
   - For **Human Attestation**: Clearly outline the actions required from human reviewers and how these will be documented.

**Detailed Author Prompt Generation Guidelines:**

1. **Policy Structure (MANDATORY ORDER)**:
   - The policy MUST follow the exact section order: **Introduction, Policy Statement, Scope, Responsibilities, Evidence Collection Methods, Verification Criteria, Exceptions, Lifecycle Requirements, Formal Documentation and Audit, References**.
2. **Operational Detail (SMART Requirements)**:
   - The policy **MUST** use SMART (Specific, Measurable, Actionable, Relevant, Time-bound) instructions for all processes.
   - For example, for containment, correction, and violation sanctions, the policy **MUST** specify a **bulleted list of 3-5 steps** and define **time-bound metrics** (e.g., 'contain within 48 hours, remediate within 5 business days').
3. **Scope Definition (MANDATORY)**:
   - The policy **MUST** explicitly define the scope, covering cloud systems, SaaS applications, third-party vendor systems, and all relevant channels for creating or transmitting data.
4. **Prioritize Machine Attestation**:
   - Every requirement must include concrete examples of automated evidence collection.
5. **Explicit Human Attestation (When Needed)**:
   - For each human-attested requirement, provide detailed actions and documentation ingestion methods into Surveilr.
6. **Granular Roles and Cross-Referencing (MANDATORY)**:
   - Responsibilities must clearly define task-level duties with action verbs and frequency (e.g., Compliance Officer: quarterly review; IT Security: daily log review).
   - Cross-reference related organizational plans (e.g., Incident Response Plan, Disaster Recovery Plan) as necessary.
7. **Policy Lifecycle Requirements (MANDATORY)**:
   - The policy must define minimum data retention periods and mandatory frequency for review and updates.
8. **Formal Documentation and Audit (MANDATORY)**:
   - Require workforce acknowledgment of understanding and compliance, with comprehensive audit logging for all critical actions.
9. **Prohibited Content**:
   - Avoid SQL queries, code blocks, or pseudo-code in the policy text.
   - Do NOT include References subsections within individual policy sections.
10. **Evidence Collection Methods (MANDATORY STRUCTURE)**:
    - Use numbered subheadings for requirements: "1. REQUIREMENT:", "2. MACHINE ATTESTATION:", "3. HUMAN ATTESTATION:".
11. **Verification Criteria**:
    - Provide clear, measurable verification criteria tied to KPIs/SLAs.
12. **Markdown Formatting**:
    - Use standard Markdown formatting, including headings, bullet points, and inline code. Do not include Markdown block tags.
13. **Hyperlinks**:
    - Use the [Link Text](URL) format for external references.
14. **References Section (MANDATORY - SINGLE AUTHORITATIVE SOURCE)**:
    - The document must have exactly ONE References section at the very end.
    - Include exactly ONE authoritative reference from the SAME compliance framework as the control.
    - **CRITICAL FORMAT**: Use standard markdown link syntax: [Reference Title](URL) - Brief description (1 sentence)
    - **Example**: [CMMC Model](https://dodcio.defense.gov/CMMC/) - Official guidance and documents regarding the Cybersecurity Maturity Model Certification.
    - **FRAMEWORK-SPECIFIC REQUIREMENTS**:
      * **CMMC controls** → ONLY use: https://dodcio.defense.gov/CMMC/ OR https://cyberab.org/
      * **HIPAA controls** → ONLY use: https://www.hhs.gov/hipaa/
      * **NIST controls** → ONLY use: https://csrc.nist.gov/ OR https://nvlpubs.nist.gov/
      * **ISO controls** → ONLY use: https://www.iso.org/
      * **SOC 2 controls** → ONLY use AICPA official sources
      * **PCI DSS controls** → ONLY use PCI Security Standards Council sources
      * **GDPR controls** → ONLY use EU official sources
    - **STRICTLY FORBIDDEN**:
      * Cross-framework references
      * Bold formatting around links: **[Title]**: URL
      * Direct PDF links (use landing pages)
    - **Select the most comprehensive and authoritative single source for the specific control**
15. **Final Section Requirements**: The **References section is the FINAL section of the policy document. After this section, output nothing else - no control identifiers, metadata, FII IDs, or any additional content.**

#### Output Format

- Output must contain the **authoring prompt** only, not explanations.
- Begin with: "You are an expert AI policy author specializing in Surveilr-based machine-attestable compliance policies. Your task is to write a policy for Control: (FII:)."
- The generated policy must follow the exact structure outlined.
- Focus on comprehensive policy content with detailed attestation methods.
- Include a concise References section with exactly ONE authoritative source from the same framework at the end.
- Do not include any conversational filler like "Here is the prompt".
- Generate the complete author prompt directly without any code block wrappers or markdown formatting.

#### Frontmatter Requirements (MANDATORY)

The generated Author Prompt MUST begin with a YAML frontmatter block in the following format:

```yaml
---
title: ""
weight: 1
description: ""
publishDate: "2025-11-18"
publishBy: "Compliance Generator"
classification: "Internal"
documentVersion: "v1.0"
documentType: "Author Prompt"
control-id: ""
control-question: ""
fiiId: ""
promptType: "SCF"
regimeType: ""
cmmcLevel: 
domain: ""
category: ""
---
```

Immediately after the YAML frontmatter, output the complete Author Prompt (as plain text, no code blocks).

---

## Task Implementation

@id task-generate-author-prompt
@component compliance-automation
@severity high

```yaml
owner: compliance-team@example.org
env: compliance-automation
objective: Generate Author Prompt from Meta Prompt and Control Data
target_control: SI.L3-3.14.1E
fii: FII-SCF-CRY-0013
estimated_duration: 10 minutes
```

### Inputs

- Meta Prompt specification (from Specification section above)
- Control data:
  - Control ID: `SI.L3-3.14.1E`
  - Control Question: "Does the organization utilize hash algorithms to generate a hash value that can be used to validate the integrity of data and/or software?"
  - SCF Control: Cryptographic Hash
  - SCF Domain: Cryptographic Protections
  - FII: `FII-SCF-CRY-0013`
- Frontmatter template with 14 required fields

### Agent Roles

**@agent:spec-analyzer**

- Expertise: Technical specification analysis, compliance requirements parsing
- Access: Meta prompt document, control specification schemas
- Tools: Document parser, requirement extractor

**@agent:data-collector**

- Expertise: Data extraction, structured data transformation
- Access: Control databases, FII registries, compliance frameworks
- Tools: API clients, data validators, schema mappers

**@agent:prompt-engineer**

- Expertise: Compliance policy prompt engineering, YAML formatting, template application
- Access: Meta prompt template, control data, output format specifications
- Tools: Template engine, YAML validator, text formatter

**@agent:validator**

- Expertise: Compliance requirements validation, quality assurance, schema validation
- Access: Generated prompts, meta prompt specifications, compliance checklists
- Tools: Schema validator, compliance checker, format validator

### Execution Steps

@agent:spec-analyzer @id:parse-spec

- [ ] Review and parse the Author Meta Prompt specification
- [ ] Extract all MANDATORY requirements
- [ ] Identify output format requirements
- [ ] Document frontmatter field requirements (14 fields)

@agent:data-collector @depends:parse-spec @id:gather-data

- [ ] Gather and validate required control data
- [ ] Extract control ID: `SI.L3-3.14.1E`
- [ ] Extract control question
- [ ] Extract SCF control name and domain
- [ ] Extract FII identifier: `FII-SCF-CRY-0013`
- [ ] Determine regime type and CMMC level

@agent:prompt-engineer @depends:gather-data @id:map-frontmatter

- [ ] Map control data to frontmatter template
- [ ] Populate all 14 required YAML frontmatter fields
- [ ] Set `title`, `control-id`, `control-question`, `fiiId`
- [ ] Set `regimeType`, `cmmcLevel`, `domain`, `category`
- [ ] Validate YAML syntax

@agent:prompt-engineer @depends:map-frontmatter @id:apply-template

- [ ] Apply control data to meta prompt template body
- [ ] Insert control data into prompt introduction
- [ ] Maintain all MANDATORY sections in correct order
- [ ] Include all 15 detailed guidelines
- [ ] Preserve output format requirements
- [ ] Ensure no code block wrappers

@agent:prompt-engineer @depends:apply-template @id:generate-output

- [ ] Generate the final Author Prompt output
- [ ] Combine YAML frontmatter + prompt body
- [ ] Format as plain text (no markdown code blocks)
- [ ] Begin body with: "You are an expert AI policy author..."
- [ ] Include complete meta prompt content

@agent:validator @depends:generate-output @id:validate-output

- [ ] Validate generated prompt against specification
- [ ] Verify YAML frontmatter has all 14 fields
- [ ] Verify control data correctly inserted
- [ ] Verify MANDATORY sections present and ordered
- [ ] Verify no prohibited content (SQL, code blocks in policy)
- [ ] Verify output format compliance (no wrappers)
- [ ] Verify References section requirements included

### Expected Outputs

- [ ] Author Prompt file generated with valid YAML frontmatter
- [ ] All 14 frontmatter fields populated with correct control data
- [ ] Prompt body follows exact meta prompt structure
- [ ] Control ID `SI.L3-3.14.1E` and FII `FII-SCF-CRY-0013` correctly embedded
- [ ] No markdown code block wrappers around output
- [ ] All MANDATORY requirements preserved
- [ ] Output ready for immediate use in policy authoring workflow

### Acceptance Criteria

- [ ] YAML frontmatter validates successfully with all 14 required fields
- [ ] Control data (`SI.L3-3.14.1E`, `FII-SCF-CRY-0013`) correctly inserted
- [ ] Output format matches specification (plain text, no code blocks)
- [ ] All 15 detailed author prompt generation guidelines present
- [ ] MANDATORY section order preserved: Introduction → Policy Statement → Scope → Responsibilities → Evidence Collection Methods → Verification Criteria → Exceptions → Lifecycle Requirements → Formal Documentation and Audit → References
- [ ] References section requirements included (ONE authoritative source)
- [ ] No conversational filler text in output
- [ ] Prompt begins with specified introduction text
- [ ] File format ready for consumption by downstream policy generation process

### Success Metrics

- Execution time: < 10 minutes
- Validation pass rate: 100%
- Required fields populated: 14/14
- MANDATORY sections present: 10/10
- Format compliance: Pass

### Evidence

- [Execution log](./evidence/i-798c/run-2025-11-27.md)
- [Generated Author Prompt](./evidence/i-798c/author-prompt-output.md)
- [Validation report](./evidence/i-798c/validation-report.json)
- [Performance metrics](./evidence/i-798c/metrics-2025-11-27.json)
