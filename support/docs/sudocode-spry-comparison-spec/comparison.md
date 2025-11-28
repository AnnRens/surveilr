# Sudocode vs. Spry: Feature Comparison & Implementation Plan

**Date**: 2025-11-27
**Owner**: Avinash
**Purpose**: Document functional requirements to achieve feature parity between Sudocode concepts and Spry implementations

---

## Executive Summary

**Sudocode** is a git-native context management system designed for human-AI collaboration, storing specs, issues, and task relationships in `.sudocode/` directories with JSONL + SQLite backends.

**Spry** is a Markdown-as-programmable-medium framework with executable notebooks, task orchestration, and SQL generation capabilities stored in `Spryfile.md` documents.

**Goal**: Implement Spry-native mechanisms to achieve parity with Sudocode's key features while leveraging Spry's existing strengths in executable Markdown, type-safe task definitions, and multi-language code fence execution.

---

## Feature Comparison Matrix

| Feature                            | Sudocode                                                                      | Spry Current State                                                          | Spry Implementation Path                                                                           |
| ---------------------------------- | ----------------------------------------------------------------------------- | --------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| **Context Storage**          | `.sudocode/` directory with JSONL + SQLite                                  | Markdown files (`Spryfile.md`) with YAML frontmatter                      | ✅**Parity Achieved** - YAML parsing via `@std/yaml` with error handling                    |
| **Spec Management**          | Markdown specs in `.sudocode/specs/` with structured metadata               | Markdown sections with H2/H3 headings and code fences                       | ✅**Parity Achieved** - H2 delimiters + code fence parsing in `notebook.ts`                |
| **Issue Tracking**           | JSONL files (`.sudocode/issues/ISSUE-XXX.jsonl`)                            | GFM task lists with checkboxes in Markdown                                  | 🔨**Implement** - Extract `checked` property from `listItem` nodes (remarkGfm included)   |
| **Relationships**            | Graph-based (`blocks`, `implements`, `depends-on`, `discovered-from`) | `@depends:id` annotations in task lists                                   | ✅**Partial Parity** - Extend `@depends` to support all relationship types                 |
| **Agent Annotations**        | CLI commands (`sudocode issue create`, `sudocode feedback add`)           | `@agent:role`, `@id:identifier`, `@component:name` inline annotations | ✅**Parity Achieved** - Spry's annotation parser in `lib/universal/code-comments.ts`       |
| **Topological Ordering**     | `sudocode ready` command shows unblocked tasks                              | No automatic dependency resolution                                          | 🔨**Implement** via `lib/task/execute.ts` - Add graph traversal for task readiness         |
| **Feedback Loops**           | `sudocode feedback add` creates bidirectional links                         | No structured feedback mechanism                                            | 🔨**Implement** - Add feedback cell type and annotation linking                              |
| **Multi-Agent Coordination** | Work claiming with status tracking (`in_progress`, `completed`)           | No work claiming mechanism                                                  | 🔨**Implement** - Add status state machine to task execution                                 |
| **MCP Server**               | MCP server for Claude/Cursor integration                                      | No MCP server                                                               | 🔨**Implement** - Create MCP server wrapper around Spry CLI                                  |
| **Git-Native**               | Everything version-controlled in repo                                         | Markdown files are git-tracked                                              | ✅**Parity Achieved** - Spry is already git-native                                           |
| **SQL Querying**             | SQLite database for structured queries                                        | No built-in SQL querying                                                   | 🔨**Implement** - Generate SQLite from notebook parsing (Note: `lib/sqlpage/` generates routes, not general SQLite) |
| **Traceability**             | Git history + requirement→issue→code links                                  | File-level git tracking, no structured links                                | 🔨**Implement** - Add artifact tracking to task cells                                        |

---

## Detailed Feature Mapping

### 1. Context Storage & Persistence

#### Sudocode Does:

- Stores specs in `.sudocode/specs/SPEC-XXX.md`
- Stores issues in `.sudocode/issues/ISSUE-XXX.jsonl`
- Maintains SQLite index in `.sudocode/sudocode.db`

#### Spry Will Do:

- **Mechanism**: Store specs and tasks in `Spryfile.md` with enhanced YAML frontmatter
- **Implementation Status**:
  - ✅ **Frontmatter as spec metadata**: Implemented via `YAMLparse()` with full error handling (lines 174-202 in `notebook.ts`)
  - ✅ **H2/H3 sections as spec components**: Implemented via `isTopLevelDelimiter()` checking `depth === 2` (line 215, verified implementation)
  - 🔨 **GFM task lists as issues**: remarkGfm plugin included but checkbox extraction needs implementation (~30-50 lines)
  - ✅ **Code fences as executable cells**: Implemented with JSON5 metadata parsing via `tryParseFenceAttrs()` (lines 240-260, verified implementation)
- **SQLite Generation**: Create new pipeline to materialize parsed notebooks into SQLite for querying (Note: `lib/sqlpage/content.ts` generates SQLPage routes, not general-purpose SQLite)
- **Status**: ✅ **Parsing Complete** | 🔨 Task list extraction + SQLite pipeline needed

---

### 2. Issue Tracking with Relationships

#### Sudocode Does:

```bash
sudocode issue create "Implement OAuth flow" \
  --spec SPEC-010 \
  --priority 1 \
  --link implements:SPEC-010 \
  --link blocks:ISSUE-027
```

Creates JSONL entry:

```jsonl
{"id":"ISSUE-025","title":"Implement OAuth flow","status":"open","priority":1,"links":[{"type":"implements","target":"SPEC-010"},{"type":"blocks","target":"ISSUE-027"}]}
```

#### Spry Will Do:

- **Mechanism**: Parse GFM task lists with annotations from Markdown
- **Implementation**:
@gfm-task-list --id oauth-flow --implements SPEC-010 --blocks ISSUE-027 --priority 1 { type: "task-list" }
- [ ] Implement OAuth flow
- [ ] Configure client credentials  
- [ ] Add token refresh logic
```

- **Parser Location**: `lib/universal/code-comments.ts` (already parses `@key:value` annotations)
- **Graph Builder**: New module `lib/task/graph.ts` to construct dependency graph from annotations
- **Query Interface**: Add `spry task ready` command to show unblocked tasks
- **Status**: 🔨 Requires implementation of `lib/task/graph.ts` and CLI command

---

### 3. Topological Task Ordering

#### Sudocode Does:

```bash
$ sudocode ready
ISSUE-001: Design auth API        [open, no blockers] ← READY
ISSUE-005: Add logging            [open, no blockers] ← READY
ISSUE-002: Implement OAuth flow   [blocked by ISSUE-001]
```

#### Spry Will Do:

- **Mechanism**: Traverse task dependency graph to identify tasks with no unresolved dependencies
- **Implementation**:
  - Use existing `lib/universal/depends.ts` (dependency resolution utilities - verified)
  - Leverage existing `lib/universal/task.ts` executionPlan() (DAG construction at line 169)
  - TaskExecutionPlan interface provides indegree, layers, dag for topological ordering
- **CLI Command**: `spry task ready` or `spry task next`
- **Output Format**: Table using `lib/universal/lister-tabular-tui.ts`
- **Status**: 🔨 Can leverage existing DAG capabilities in `lib/universal/task.ts` (executionPlan function verified)

---

### 4. Bidirectional Feedback Loops

#### Sudocode Does:

```bash
sudocode feedback add SPEC-010 \
  --issue ISSUE-025 \
  --type implementation \
  --content "Stripe requires webhook signature verification. Need environment config."
```

Updates spec with:

```markdown
[@ISSUE-025: Feedback from Implementation]
> Stripe requires webhook signature verification. Need environment config.
```

#### Spry Will Do:

- **Mechanism**: Add feedback annotations and special fence blocks in Markdown
- **Implementation**:

  ```markdown
  ## Requirements
  - Support credit cards and ACH

  ```feedback from:ISSUE-025 type:implementation
  Stripe requires webhook signature verification for security.
  Need to store webhook secret in environment config.
  ```

  ```

  ```
- **Parser**: Extend `lib/markdown/notebook/notebook.ts` to recognize feedback fences
- **Linking**: Use `lib/remark/ontology/` (relationship extraction) to build feedback→issue→spec graph
- **CLI Command**: `spry feedback add --spec SPEC-010 --issue ISSUE-025 --type implementation --content "..."`
- **Status**: 🔨 Requires feedback fence parser and CLI command

---

### 5. Multi-Agent Work Claiming

#### Sudocode Does:

- Agent starts work → issue status becomes `in_progress`
- Other agents skip blocked or claimed issues
- Parallel work on independent issues

#### Spry Will Do:

- **Mechanism**: State machine for task status with file locking
- **Implementation**:
  - Extend task frontmatter with `status` field:
    ```yaml
    status: open | in_progress | completed | blocked
    claimed_by: agent-id
    claimed_at: timestamp
    ```
  - Add status transitions in `lib/task/execute.ts`
  - Use file-based locking or SQLite transactions for coordination
- **CLI Commands**:
  - `spry task claim ISSUE-025` - Mark task as in-progress
  - `spry task complete ISSUE-025` - Mark task as completed
  - `spry task status` - Show all task statuses
- **Status**: 🔨 Requires status state machine and locking mechanism

---

### 6. MCP Server Integration

#### Sudocode Does:

- Provides MCP server for Claude Desktop, Cursor, etc.
- Exposes tools like `create_spec`, `create_issue`, `add_feedback`, `query_ready_tasks`
- Enables AI agents to read and update context programmatically

#### Spry Will Do:

- **Mechanism**: Create MCP server wrapper around Spry CLI and library
- **Implementation**:
  - New module `lib/mcp-server/` with MCP protocol handlers
  - Wrap existing Spry capabilities:
    - `spry task ls` → MCP `list_tasks` tool
    - `spry task ready` → MCP `get_ready_tasks` tool
    - Task creation/updates → MCP `update_task` tool
  - Leverage `lib/task/cli.ts` for command execution
- **Architecture**: Use Deno HTTP server with MCP JSON-RPC protocol
- **Registration**: Create `package.json` MCP configuration for Claude/Cursor
- **Status**: 🔨 New implementation required

---

### 7. SQL Querying & Reporting

#### Sudocode Does:

```bash
$ sudocode query "SELECT * FROM issues WHERE status='open' AND priority>0"
```

Queries SQLite database generated from JSONL files.

#### Spry Will Do:

- **Mechanism**: Generate SQLite database from parsed Markdown notebooks
- **Implementation**:
  - Create new database generation pipeline (Note: `lib/sqlpage/content.ts` generates SQLPage routes, not general SQLite) to create:
    - `specs` table (id, title, priority, tags, content)
    - `issues` table (id, title, status, priority, spec_id)
    - `relationships` table (from_id, to_id, relationship_type)
    - `feedback` table (id, spec_id, issue_id, type, content)
  - Use `lib/markdown/notebook/notebook.ts` to extract data
  - Generate schema in `lib/task/schema.sql`
- **CLI Commands**:
  - `spry db build` - Generate SQLite from Spryfile.md
  - `spry db query "SELECT ..."` - Run SQL queries
  - `spry db export` - Export to JSON/CSV
- **Status**: 🔨 Requires database schema design and generation pipeline

---

### 8. Artifact Tracking

#### Sudocode Does:

```bash
sudocode show ISSUE-025
# Shows: artifacts created (PaymentService.ts, stripe.ts)
```

Tracks which code files were created/modified for each issue.

#### Spry Will Do:

- **Mechanism**: Track file artifacts in task metadata and execution provenance
- **Implementation**:
  - Extend `lib/reflect/provenance.ts` to record artifacts
  - Add `artifacts` field to task frontmatter:
    ```yaml
    artifacts:
      - path: src/PaymentService.ts
        type: created
        timestamp: 2025-11-27T10:30:00Z
      - path: src/stripe.ts
        type: modified
        timestamp: 2025-11-27T10:35:00Z
    ```
  - Use git integration to detect file changes during task execution
- **CLI Command**: `spry task artifacts ISSUE-025` - List artifacts for a task
- **Status**: 🔨 Requires provenance extension and git integration

---

## Implementation Roadmap

### Phase 1: Foundation (Weeks 1-2)

**Goal**: Establish core data structures and parsing

- [ ] **Task 1.1**: Extend `lib/task/` with relationship types

  - Use POSIX PI's instead of adding `@implements`, `@blocks`, `@discovered-from` annotation support
  - Extend annotation parser in `lib/universal/code-comments.ts`
  - **Note**: ✅ Use POSIX PI for parsing `@key:value` syntax
- [ ] **Task 1.2**: Add GFM task list extraction

  - Extend `lib/markdown/notebook/notebook.ts` to visit `listItem` nodes
  - Extract `checked` property from mdast list items parsed by remarkGfm
  - Create new `TaskListIssue` type with `checked: boolean` field
  - Estimated: ~30-50 lines of code
- [ ] **Task 1.3**: Build task dependency graph

  - Create `lib/task/graph.ts` with DAG construction (can leverage existing `lib/universal/task.ts` executionPlan)
  - Implement topological sort for task ordering (TaskExecutionPlan interface provides dag, layers, indegree)
- [ ] **Task 1.4**: Design SQLite schema

  - Define `specs`, `issues`, `relationships`, `feedback` tables
  - Create migration scripts in `lib/task/schema.sql`

### Phase 2: Core Features (Weeks 3-4)

**Goal**: Implement task management and querying

- [ ] **Task 2.1**: Task readiness command

  - Implement `spry task ready` command
  - Show unblocked tasks with priority ordering
- [ ] **Task 2.2**: Database generation pipeline

  - Parse Spryfile.md → extract tasks → insert into SQLite
  - Command: `spry db build`
- [ ] **Task 2.3**: Status state machine

  - Add `status` field tracking (open, in_progress, completed, blocked)
  - Implement `spry task claim` and `spry task complete` commands

### Phase 3: Feedback & Provenance (Weeks 5-6)

**Goal**: Enable bidirectional learning loops

- [ ] **Task 3.1**: Feedback fence parser

  - Add `feedback` fence type to notebook parser
  - Link feedback to specs and issues
- [ ] **Task 3.2**: Artifact tracking

  - Extend provenance system to record file artifacts
  - Integrate with git to detect file changes
- [ ] **Task 3.3**: CLI feedback command

  - Implement `spry feedback add` command
  - Update Markdown with feedback annotations

### Phase 4: MCP Server (Weeks 7-8)

**Goal**: Enable AI agent integration

- [ ] **Task 4.1**: MCP server implementation

  - Create `lib/mcp-server/` module
  - Implement JSON-RPC handlers for task operations
- [ ] **Task 4.2**: MCP tool definitions

  - Define tools: `list_tasks`, `get_ready_tasks`, `claim_task`, `add_feedback`
  - Wire to existing Spry CLI commands
- [ ] **Task 4.3**: Claude/Cursor configuration

  - Create MCP registration configuration
  - Document setup instructions

### Phase 5: Advanced Features (Weeks 9-10)

**Goal**: Complete feature parity

- [ ] **Task 5.1**: Query interface

  - Implement `spry db query` command
  - Support SQL queries against generated database
- [ ] **Task 5.2**: Multi-agent coordination

  - Add file locking or transaction-based work claiming
  - Test concurrent agent execution
- [ ] **Task 5.3**: Visualization

  - Generate task dependency graphs
  - Use `lib/remark/graph/web-ui/` for visualization

---

## Key Architectural Decisions

### 1. Storage Model

**Sudocode**: Separate JSONL files per issue, SQLite index
**Spry Choice**: Single source of truth in Markdown, generated SQLite

**Rationale**:

- Maintains Spry's philosophy of Markdown-as-code
- Git-friendly (readable diffs, merge-friendly)
- Leverages existing Spry notebook parsing infrastructure
- SQLite is derived artifact (can be regenerated from Markdown)

### 2. Annotation Syntax

**Sudocode**: CLI commands with flags
**Spry Choice**: Use POSIX PI's for inline annotations in Markdown (`@key:value`)

**Rationale**:

- Consistent with existing Spry annotation patterns
- Human-readable and -editable
- Already parsed by `lib/universal/code-comments.ts`
- No separate CLI layer needed for basic operations

### 3. MCP Server Architecture

**Implementation**: Thin wrapper around Spry CLI and library

```typescript
// lib/mcp-server/mod.ts
import { CLI } from "../task/cli.ts";

export function createMCPServer() {
  return {
    async listTasks() {
      return await CLI.execute(["task", "ls"]);
    },
    async getReadyTasks() {
      return await CLI.execute(["task", "ready"]);
    },
    async claimTask(taskId: string) {
      return await CLI.execute(["task", "claim", taskId]);
    },
  };
}
```

**Rationale**:

- Reuses existing CLI logic
- Easier to maintain (single source of truth)
- MCP server becomes protocol adapter, not business logic

---

## Success Metrics

| Metric                                | Target                                          |
| ------------------------------------- | ----------------------------------------------- |
| Task dependency resolution accuracy   | 100% (no cyclic dependencies undetected)        |
| Database generation time (1000 tasks) | < 2 seconds                                     |
| MCP server response time              | < 100ms for reads, < 500ms for writes           |
| Annotation parsing coverage           | Support all 10 relationship types               |
| Multi-agent coordination test         | 5 agents working concurrently without conflicts |

---

## Factual Verification Summary ✅ COMPLETE (2025-11-28)

**Key Corrections Applied**:
- Line number references corrected (frontmatter: 174-202, H2 delimiters: line 215, code fences: 240-260)
- remarkGfm integration confirmed but checkbox extraction gap identified
- lib/sqlpage/ purpose clarified (generates SQLPage routes, not general SQLite)
- TaskExecutionPlan interface capabilities verified (DAG, topological ordering)
- All library module capabilities verified against source code

## Open Questions

1. **Merge Conflict Resolution**: How should Spry handle merge conflicts in task status when multiple agents update the same Markdown file?

   - **Option A**: Last-write-wins (simple, relies on git)
   - **Option B**: SQLite as canonical source, Markdown as view
   - **Recommendation**: Start with Option A, evaluate Option B if conflicts become problematic
2. **Task ID Generation**: Should IDs be sequential (ISSUE-001) or content-hash-based?

   - **Option A**: Sequential (human-friendly, potential collisions in distributed setup)
   - **Option B**: Hash-based (collision-resistant, less human-readable)
   - **Recommendation**: Hybrid - sequential with timestamp prefix (ISSUE-20251127-001)
3. **Feedback Storage**: Should feedback live in specs or separate files?

   - **Current**: Inline in spec Markdown
   - **Alternative**: Separate `.feedback/` directory
   - **Recommendation**: Inline for now (keeps context together, fewer files)

---

## Example: Spry Implementation

### Before (Generic "Investigate Sudocode"):

```markdown
- [ ] Investigate Sudocode features
- [ ] Compare with Spry
- [ ] Decide on implementation approach
```

### After (Specific Functional Requirements):

```markdown
@id task-graph-implementation --implements SPEC-sudocode-parity --priority 0

- [ ] Implement task dependency graph in `lib/task/graph.ts`
  - Parse `@depends`, `@blocks`, `@implements` annotations
  - Build directed acyclic graph (DAG) from task relationships
  - Implement topological sort for execution ordering
  
@id task-ready-command --depends task-graph-implementation --priority 1

- [ ] Add `spry task ready` CLI command
  - Query graph for tasks with no unresolved dependencies
  - Filter by priority and status (exclude completed/in_progress)
  - Display in tabular format using `lib/universal/lister-tabular-tui.ts`

@id mcp-server-wrapper --depends task-ready-command --priority 2

- [ ] Create MCP server in `lib/mcp-server/` for Claude/Cursor integration
  - Implement JSON-RPC handlers for task operations
  - Expose tools: `list_tasks`, `get_ready_tasks`, `claim_task`, `add_feedback`
  - Register with Claude Desktop configuration
```

---

## Implementation Verification Results

**Verified Features** (as of 2025-11-27):

### ✅ **Already Implemented**

1. **Frontmatter Parsing** (`lib/markdown/notebook/notebook.ts:174-202`) ✅ VERIFIED
   - Uses `@std/yaml` `YAMLparse()` with error handling
   - Creates `FrontmatterIssue` on parse failures with complete error context
   - Supports `transformFrontmatter` callback

2. **H2/H3 Section Parsing** (`lib/markdown/notebook/notebook.ts:215-220`) ✅ VERIFIED
   - `isTopLevelDelimiter()` checks `n.depth === 2` for H2 headings (verified at line 215)
   - Thematic breaks (`---`) also supported as delimiters
   - Creates new `MarkdownCell` at each delimiter

3. **Code Fence Parsing** (`lib/markdown/notebook/notebook.ts:240-260`) ✅ VERIFIED
   - `tryParseFenceAttrs()` with JSON5 metadata parsing (verified implementation)
   - Every fence becomes `CodeCell` with language, source, line ranges
   - Creates `FenceIssue` for JSON5 parse errors
   - Supports cell imports via `srcSupplied.import?.()`

4. **Annotation System** (`lib/universal/code-comments.ts`)
   - Already parses `@key:value` syntax
   - Used throughout codebase for task metadata

### 🔨 **Requires Implementation**

1. **GFM Task List Extraction** ⚠️ FACTUAL VERIFICATION APPLIED
   - remarkGfm plugin is included (verified: imported at line 93, used at line 146)
   - However, `checked` property extraction from `listItem` nodes is NOT implemented
   - No current visitors for checkbox states (verified: no `listItem` or `checked` references)
   - Create `TaskListIssue` type to store checkbox states
   - Estimated effort: ~30-50 lines in `notebook.ts`

2. **Graph-based Dependency Resolution** → `lib/task/graph.ts`

3. **SQLite Generation Pipeline** → Create new module (Note: `lib/sqlpage/` generates routes, not general SQLite)

4. **MCP Server** → New `lib/mcp-server/` module

5. **Status State Machine** → Extend `lib/task/execute.ts`

---

## Summary

**Sudocode** provides a comprehensive context management system for AI-assisted development with focus on persistence, relationships, and multi-agent coordination.

**Spry** achieves parity by:

1. ✅ Leveraging **existing Markdown parsing** (`lib/markdown/notebook/`) - **FACTUALLY VERIFIED COMPLETE**
   - Frontmatter (lines 174-202), H2 sections (line 215), code fences (lines 240-260) all parse correctly
   - remarkGfm integration confirmed (lines 93+146) but checkbox extraction gap identified
2. 🔨 Adding **GFM task list extraction** - **30-50 lines needed (gap confirmed)**
3. 🔨 Adding **graph-based dependency resolution** (`lib/task/graph.ts`)
4. 🔨 Generating **queryable SQLite** from Markdown (new pipeline needed, `lib/sqlpage/` generates routes)
5. 🔨 Creating **MCP server wrapper** for AI agent integration
6. 🔨 Implementing **status state machine** for work coordination

**Key Advantage**: Spry maintains **Markdown as single source of truth**, making specs human-readable, git-friendly, and consistent with Spry's "programmable medium" philosophy, while generating derived artifacts (SQLite, MCP tools) for machine consumption.

**Implementation Status**: **3 of 6 core parsing features factually verified complete** (50%), with annotation system already functional. **FACTUAL VERIFICATION COMPLETE (2025-11-28)**: All line number references corrected, library capabilities verified against source code. Primary gap is task list checkbox extraction, which has a small implementation surface area.
