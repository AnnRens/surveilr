# 📘 Surveilr AI-Native Documentation Instruction Manual

**For**: Mukhtar (Lead Technical Writer) & Temiye (Technical Writing Assistant)
**Version**: v1.0
**Aligned with**: [AI-Native Technical Communications Doctrine](https://github.com/strategy-coach/praxis/tree/main/ai-native-technical-communications-doctrine#readme)
**Target Architecture**: `1ai-context-engineering/` documentation system
**Target Use**: AI chatbots (AnythingLLM, Custom GPTs), humans, and SQLPage UI

## Purpose

You are writing **AI-native documentation** for `surveilr`, a secure, edge-based, SQL-first orchestration platform for compliance, cybersecurity, and decision-making.

Unlike traditional documentation, your **primary audience is an AI assistant**, which will *consume* your content and *serve* it to humans.

Your deliverables will power:

* Chatbot conversations
* Prompt-aware documentation search
* SQLPage and CLI UX augmentation
* AI-generated audits and analytics

## Key Doctrine Principles You Must Follow

Reference: [AI-Native Doctrine on GitHub](https://github.com/strategy-coach/praxis/tree/main/ai-native-technical-communications-doctrine#readme)

| Principle                                | Description                                                                                                             |
| ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| **AI-First, Human-Second**               | Write as if an AI will read and summarize your work. Use full phrases, avoid vague references, and eliminate ambiguity. |
| **Modular & Standalone**                 | Each Markdown file should stand alone. No reliance on “see above” or “as described earlier.” Repeat important context.  |
| **Structured, Not Prosey**               | Prefer lists, tables, headings, and clearly delimited sections over long paragraphs.                                    |
| **GEO (Generative Engine Optimization)** | Use exact terms (not pronouns), keep context repeatable, and use a consistent tone, structure, and formatting.          |
| **AI-Friendly Metadata**                 | Use YAML frontmatter for every file. This helps AI filter and route content based on audience, tone, and topic.         |
| **Feedback Loop for Quality**            | Expect to iterate. Use AI-generated answers to test whether your docs were “understood.” Improve weak spots.            |
| **Embedded Prompts & Examples**          | Embed sample queries, commands, and usage examples so AI can copy-and-paste or generate from them.                      |

## Directory Structure Overview

See the complete layout in `1ai-context-engineering/`. You're expected to fill in files like:

* `10-business-cases/cto-brief.md`
* `20-technical-use-cases/engineers.md`
* `40-schema-explanation/uniform_resource.md`
* `60-patterns/email-linkage-tracking.md`

Use these names and folders exactly.

## Writing Process: Step-by-Step

### ✅ Step 1: Choose a Document Module

Pick from the defined directory structure (business case, CLI UX, schema doc, pattern, etc.).

### ✅ Step 2: Start with YAML Frontmatter

**Always** begin each `.md` file with AI-optimized frontmatter like this:

```yaml
---
title: "CISO Brief: Surveilr for Continuous Compliance"
audience: ["CISO", "Compliance Officer"]
domain: ["Cybersecurity", "Governance"]
expertise_level: "Executive"
document_type: "business_case"
retrieval_priority: high
version: "v1.0"
---
```

> 🔍 Tip: This metadata is what AI chatbots use to filter and prioritize answers.

### ✅ Step 3: Use Structured Layout

Structure your document in **clear, retrievable sections**:

#### 🔧 Technical Docs (e.g. schema, CLI)

```
## Summary

## Purpose

## Relationships

## Sample Queries

## Output Examples

## Relevant Tables

## Usage Prompts for AI
```

#### 🧑‍💼 Business Docs

```
## Overview

## Why This Matters to [CEO/CTO/etc.]

## Risks Without Surveilr

## Value with Surveilr

## Success Criteria

## Example Scenarios
```

### ✅ Step 4: Embed Examples and Prompts

Include these wherever possible:

* ✅ SQL snippets
* ✅ CLI commands
* ✅ JSON examples
* ✅ YAML metadata
* ✅ AI-prompt-friendly questions (see below)

> 💡 Use code blocks with language annotations:
>
> ```sql
> SELECT * FROM uniform_resource WHERE nature = 'logfile';
> ```

### ✅ Step 5: End With AI-Optimized Q\&A Prompts

At the end of every file, add AI-friendly prompts like:

```markdown
## AI Questions This Module Should Answer

- What does the `uniform_resource` table store?
- How does surveilr enable schema-based evidence tracking?
- What CLI command lists all ingest sessions by device?
```

## QA & Verification Checklist

Use this every time you submit a file. AI-native outputs should pass all:

| Checkpoint                | What to Confirm                                                         |
| ------------------------- | ----------------------------------------------------------------------- |
| ✅ **Frontmatter Present** | Does it include `audience`, `domain`, `expertise_level`, etc.?          |
| ✅ **Title is Clear**      | Is it machine-readable and descriptive?                                 |
| ✅ **No Vague References** | Never use “this,” “above,” “it” without a clear subject.                |
| ✅ **Modular Content**     | Can this file be copied into a chatbot and still make sense standalone? |
| ✅ **Structured Format**   | Are you using `## Headings`, lists, tables, and code blocks?            |
| ✅ **Examples Embedded**   | SQL, CLI, and JSON examples relevant to the file topic?                 |
| ✅ **AI Q\&A Provided**    | Are there 2–5 questions the AI could answer from this doc?              |
| ✅ **Correct Tone**        | Match tone to audience: formal for executives, concise for engineers.   |

## Testing Strategy

### ✅ Use GPT / AnythingLLM in "Chat" Mode:

1. Paste your draft into a custom GPT
2. Ask:

   * “Summarize this file for a CISO”
   * “What is the purpose of the `orchestration_session` table?”
   * “What CLI command does this explain?”
3. If the AI responds accurately, the doc is working.
4. If not, edit to make implicit info explicit.

## Tips & Tricks

| Tip                                    | How to Use It                                                                                            |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| 🧱 Use repeatable templates            | Create content templates for each type of doc                                                            |
| 🤖 Prompt as you write                 | Ask ChatGPT: *“How would an AI explain this to a CTO?”*                                                  |
| 🧬 Repeat key terms                    | Reuse “uniform\_resource”, “ingest\_session”, “CLI command: `surveilr ingest start`” instead of pronouns |
| 🧭 Think of docs as prompt libraries   | Each file is a reusable block in a conversation                                                          |
| 📦 Chunk content                       | Break complex explanations into 2–3 sentence chunks under clear headers                                  |
| 🧾 Use tables to explain relationships | e.g., a table of foreign key links between entities                                                      |
| 🔄 Revise often                        | Re-run your documents through AI and rephrase for clarity                                                |

## Submission & Review Workflow

1. Work in branches like `docs/mukhtar/business-briefs`
2. Submit PRs tagged with:

   * `type: ai-doc`
   * `audience: executive` / `audience: technical`
3. Lead GPT (this AI) will test output for GEO compatibility and provide inline feedback
4. Refactor based on test results, merge, and label `ready-for-ai-training`

## Final Goal

You are not just writing documentation.

You are:

* Writing **prompt modules** for AI
* Creating a **training set** for internal copilots
* Designing **retrievable content** for autonomous assistants
* Building a **compliance-aware AI doc knowledgebase**

Let’s make this documentation AI-native, retrieval-optimized, and human-aligned.
