Below are **four Surveilr documentation templates**, each paired with a **custom AI prompt** you can use in GPT to generate the first drafts of each document.

These prompts assume the AI is playing the role of a collaborative technical writer trained on the doctrine and Surveilr’s purpose.

---

## 🧩 1. Business Brief Template

📁 Path: `meta/templates/business-case-template.md`

### ✅ Template

```markdown
---
title: "CEO Brief: Surveilr and Data-Driven Governance"
audience: ["CEO", "COO"]
domain: ["Governance", "Compliance"]
expertise_level: "Executive"
document_type: "business_case"
retrieval_priority: high
version: "v1.0"
---

## Overview

## Why This Matters to CEOs

## Risks Without Surveilr

## Value of Surveilr

## Example Scenario

## AI Questions This Should Answer
- How does Surveilr reduce executive-level compliance risk?
- What are the business benefits of integrating data with Surveilr?
```

### 🤖 AI Prompt

```markdown
You are an AI-native technical writer. Write a one-page business brief for a CEO or COO explaining how Surveilr helps with executive oversight, compliance risk reduction, and cross-functional data integration. Follow the AI-native Technical Communications Doctrine.

Use a structured, modular format with headings like:
- Overview
- Why This Matters to CEOs
- Risks Without Surveilr
- Value of Surveilr
- Example Scenario
- AI Questions This Should Answer

Avoid jargon. Emphasize ROI, trust, auditability, and evidence-driven governance.
```

---

## ⚙️ 2. Technical Use Case Template

📁 Path: `meta/templates/technical-usecase-template.md`

### ✅ Template

```markdown
---
title: "DevOps Use Case: Local-First Ingestion and Compliance Tracking"
audience: ["DevOps", "Engineers"]
domain: ["Cybersecurity", "Infrastructure"]
expertise_level: "Technical"
document_type: "technical_use_case"
retrieval_priority: medium
version: "v1.0"
---

## Summary

## Problem Context

## Solution

## Sample CLI Command

## Relevant Tables

## AI Questions This Should Answer
- How does Surveilr support secure ingestion workflows?
- What schema entities are involved in audit-ready file tracking?
```

### 🤖 AI Prompt

```markdown
Write a technical use case for DevOps or engineers showing how Surveilr enables local-first ingestion of filesystem data for compliance tracking. Follow AI-native documentation principles: use modular structure, repeat important terms like `uniform_resource` and `ingest_session`, and include real CLI and SQL examples.

Use this structure:
- Summary
- Problem Context
- Solution
- Sample CLI Command
- Relevant Tables
- AI Questions This Should Answer

Use specific CLI syntax and explain how security is improved through edge-based ingestion.
```

---

## 🧮 3. Schema Table Template

📁 Path: `meta/templates/schema-template.md`

### ✅ Template

````markdown
---
title: "Schema: uniform_resource"
audience: ["Data Engineer", "Backend Developer"]
domain: ["Database", "Compliance"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
---

## Purpose

## Key Fields

| Field | Description |
|-------|-------------|
|       |             |

## Relationships

## Sample Query

 ```sql
-- Add a representative query here
 ```

## AI Questions This Should Answer

* What is stored in `uniform_resource`?
* How is file metadata represented in the schema?

```

### 🤖 AI Prompt

```markdown

Write a technical schema reference for the SQLite table `uniform_resource` used in Surveilr. Follow AI-native technical documentation practices: include clear field definitions, foreign key relationships, and sample queries.

Use this structure:

* Purpose
* Key Fields (in a markdown table)
* Relationships (to other tables like device, ingest\_session)
* Sample Query
* AI Questions This Should Answer

Use correct SQL terms. Don’t assume prior context.

````

---

## 🧠 4. Surveilr Pattern Template  
📁 Path: `meta/templates/pattern-template.md`

### ✅ Template

```markdown
---
title: "Pattern: Sensitive File Audit Trail"
audience: ["Compliance Engineer", "Security Lead"]
domain: ["Audit", "Cybersecurity"]
expertise_level: "Technical"
document_type: "surveilr_pattern"
retrieval_priority: high
version: "v1.0"
---

## Description

## Purpose

## Applicable Schema Tables

## SQL Pattern

 ```sql
-- SQL query that implements the pattern
 ```

## Output

## AI Questions This Should Answer

* How can I find sensitive files across all devices?
* Which tables track file extensions and paths?

```

### 🤖 AI Prompt

```markdown

Write an AI-native Surveilr Pattern document that describes how to detect sensitive files (e.g. .env, .pem, .key) across ingested filesystem data.

Include:

* Description
* Purpose
* Applicable Schema Tables (e.g., `uniform_resource`, `ur_ingest_session_fs_path_entry`)
* SQL Pattern with example query
* Output structure
* AI Questions This Should Answer

Use precise table and column names. Avoid ambiguous language. This document will be used by AI assistants to answer audit-related questions.

```

# A **complete example** using one of the templates + its AI prompt.

We'll go with the **Schema Table Template** for `uniform_resource`, since it’s foundational to Surveilr’s evidence model and often queried by AI and engineers alike.

## ✅ Example: Schema Reference – `uniform_resource`

````markdown
---
title: "Schema: uniform_resource"
audience: ["Data Engineer", "Backend Developer"]
domain: ["Database", "Compliance"]
expertise_level: "Technical"
document_type: "schema_reference"
retrieval_priority: high
version: "v1.0"
---

## Purpose

The `uniform_resource` table represents any digital artifact collected by Surveilr, including files, emails, tickets, or logs. It is the core evidence registry used to link compliance-relevant data across devices and systems. Each resource is uniquely identified by a `content_digest` and categorized by its `nature`.

This table enables traceable, audit-friendly aggregation of structured and unstructured data.

---

## Key Fields

| Field | Description |
|-------|-------------|
| `uniform_resource_id` | Primary key. Unique identifier for each resource. |
| `device_id` | Foreign key to the `device` that ingested the resource. |
| `ingest_session_id` | ID of the session during which the resource was ingested. |
| `uri` | Canonical URI for identifying the resource (e.g., file path, email ID). |
| `content_digest` | SHA-256 hash of the content used for deduplication and immutability. |
| `nature` | Type of content (`file`, `email`, `issue`, etc.). |
| `size_bytes` | Size of the content in bytes. |
| `last_modified_at` | Timestamp of the original file’s last modification. |
| `frontmatter` | JSON-encoded metadata extracted from the file. |
| `elaboration` | Optional additional context, in JSON format. |
| `created_at` | When this resource was recorded. |
| `activity_log` | Text log of actions taken on the resource (if any). |

---

## Relationships

- 🔗 `device_id` → [`device.device_id`](./device.md)
- 🔗 `ingest_session_id` → [`ur_ingest_session.ur_ingest_session_id`](./ingest_session.md)
- 🔁 May have 1:N relation with `uniform_resource_transform` for transformed versions
- ↩️ Linked to tasks, issues, paths, and messages via other tables

---

## Sample Query

 ```sql
SELECT
  uri,
  nature,
  size_bytes,
  last_modified_at
FROM
  uniform_resource
WHERE
  nature = 'file'
  AND size_bytes > 1024 * 1024
ORDER BY
  last_modified_at DESC
LIMIT 10;
 ```

🔍 **Purpose**: Lists the 10 most recently modified files over 1MB in size.

---

## AI Questions This Should Answer

* What is the `uniform_resource` table used for?
* How does Surveilr track the original location and size of a file?
* Which fields in `uniform_resource` are relevant for auditing?
* What foreign keys link resources to devices or sessions?
```

---

## 🔧 Notes for writer:

- This schema doc **can be ingested directly into AI models** or used by SQL-aware AI agents.
- It adheres strictly to the [AI-native Doctrine](https://github.com/strategy-coach/praxis/tree/main/ai-native-technical-communications-doctrine#readme):
  - Modular structure ✅
  - Repeated context ✅
  - Avoidance of ambiguous pronouns ✅
  - Table-accurate SQL ✅
  - Explicit relationships ✅
  - Embedded promptable questions ✅

Would you like me to do the same for one of the other types — like a Business Brief or Surveilr Pattern?
