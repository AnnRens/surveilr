# Surveilr Markdown Transform Guide

A comprehensive guide to extracting structured data from Markdown documents using Surveilr's `transform-markdown` feature powered by the `mdq` library.

## Overview

The Markdown Transform feature allows you to:
- Convert entire Markdown documents to structured JSON
- Extract specific elements using CSS-like selectors
- Query the transformed data using SQL
- Build rich document analysis pipelines

## How It Works

1. **Ingest** Markdown files into Surveilr
2. **Transform** using `mdq` selectors to extract specific elements
3. **Query** the resulting JSON data from the `uniform_resource_transform` table

## Quick Start

### 1. Ingest Markdown Files
```bash
# Ingest all files from a directory
surveilr ingest files -r ./documents

# Ingest with stats
surveilr ingest files -r ./documents --stats
```

### 2. Transform Without Selectors (Full Document)
```bash
# Convert entire markdown to JSON structure
surveilr orchestrate transform-markdown
```

### 3. Transform With Specific Selectors
```bash
# Extract only headers
surveilr orchestrate transform-markdown --md-select="headers:#"

# Extract multiple elements
surveilr orchestrate transform-markdown \
  --md-select="headers:#" \
  --md-select="paragraphs:P:" \
  --md-select="links:[]()"
```

### 4. Query Results
```bash
# View all transforms
sqlite3 resource-surveillance.sqlite.db \
  "SELECT uri FROM uniform_resource_transform WHERE uri LIKE '%md-select%';"

# Get extracted headers
sqlite3 resource-surveillance.sqlite.db \
  "SELECT content FROM uniform_resource_transform 
   WHERE uri LIKE '%md-select:headers%' LIMIT 1;"
```

## Complete Selector Reference

### Headers and Sections

| Selector | Description | Example Output |
|----------|-------------|---------------|
| `#` | All headers (H1-H6) | Full document hierarchy with nested sections |
| `# text` | Headers containing specific text | Headers matching "text" (case-insensitive) |
| `## *` | Only H2 headers | Second-level headers only |

```bash
# Examples
surveilr orchestrate transform-markdown --md-select="all_headers:#"
surveilr orchestrate transform-markdown --md-select="intro_section:# introduction"
```

### Text Content

| Selector | Description | Example Output |
|----------|-------------|---------------|
| `P:` | All paragraphs | Plain text paragraphs |
| `P: specific text` | Paragraphs containing text | Paragraphs matching the text |

```bash
# Examples  
surveilr orchestrate transform-markdown --md-select="paragraphs:P:"
surveilr orchestrate transform-markdown --md-select="summary_para:P: summary"
```

### Links and References

| Selector | Description | Example Output |
|----------|-------------|---------------|
| `[]()` | All links and images | `{"display": "text", "url": "...", "title": "..."}` |
| `[text]()` | Links with specific text | Links matching display text |
| `[](url)` | Links to specific URL | Links matching URL pattern |

```bash
# Examples
surveilr orchestrate transform-markdown --md-select="all_links:[]()"
surveilr orchestrate transform-markdown --md-select="external_links:[](https://)"
```

### Lists

| Selector | Description | Example Output |
|----------|-------------|---------------|
| `-` | Unordered lists | Bullet point lists with items |
| `1.` | Ordered lists | Numbered lists with indices |
| `- [?]` | Task lists | Checkbox lists with completion status |
| `- [x]` | Completed tasks | Only checked tasks |
| `- [ ]` | Incomplete tasks | Only unchecked tasks |

```bash
# Examples
surveilr orchestrate transform-markdown --md-select="bullets:-"
surveilr orchestrate transform-markdown --md-select="numbered:1."
surveilr orchestrate transform-markdown --md-select="todos:- [?]"
```

### Tables

| Selector | Description | Example Output |
|----------|-------------|---------------|
| `\|` | All tables | `{"alignments": [...], "rows": [[...]]}` |

```bash
# Example
surveilr orchestrate transform-markdown --md-select="tables:\|"
```

### Code and Quotes

| Selector | Description | Example Output |
|----------|-------------|---------------|
| `` ``` `` | Code blocks | `{"code": "...", "language": "..."}` |
| `>` | Blockquotes | Quote content with nesting |

```bash
# Examples
surveilr orchestrate transform-markdown --md-select="code_blocks:\`\`\`"
surveilr orchestrate transform-markdown --md-select="quotes:>"
```

## Practical Examples

### Document Analysis Workflow
```bash
# 1. Ingest documentation
surveilr ingest files -r ./docs --stats

# 2. Extract structure for analysis
surveilr orchestrate transform-markdown \
  --md-select="structure:#" \
  --md-select="toc:##" \
  --md-select="code_examples:\`\`\`"


### Content Extraction Pipeline
```bash
# Extract all content types for comprehensive analysis
surveilr orchestrate transform-markdown \
  --md-select="headers:#" \
  --md-select="content:P:" \
  --md-select="references:[]()" \
  --md-select="data_tables:\|" \
  --md-select="code_samples:\`\`\`" \
  --md-select="notes:>"
```

## Database Schema

Transformed content is stored in the `uniform_resource_transform` table:

| Column | Description |
|--------|-------------|
| `uniform_resource_id` | Links to original file in `uniform_resource` |
| `uri` | Transform identifier (e.g., `/file.md/md-select:headers`) |
| `content` | Extracted JSON data |
| `created_at` | Transform timestamp |

### URI Patterns
- `/path/to/file.md/json` - Full document transform
- `/path/to/file.md/md-select:headers` - Header extraction  
- `/path/to/file.md/md-select:links` - Link extraction
- `/path/to/file.md/md-select:custom_name` - Named selector result

## Advanced Querying

### Find All Headers Across Documents
```sql
SELECT 
  uri,
  json_extract(content, '$.items[0].section.title') as header_text,
  json_extract(content, '$.items[0].section.depth') as level
FROM uniform_resource_transform 
WHERE uri LIKE '%md-select:headers%'
ORDER BY level, header_text;
```

### Extract All Links
```sql
SELECT 
  uri,
  json_extract(value, '$.display') as link_text,
  json_extract(value, '$.url') as url
FROM uniform_resource_transform,
     json_each(json_extract(content, '$.items')) as links
WHERE uri LIKE '%md-select:links%'
  AND json_extract(value, '$.link') IS NOT NULL;
```

### Count Elements by Type
```sql
SELECT 
  SUBSTR(uri, INSTR(uri, 'md-select:') + 10) as element_type,
  COUNT(*) as document_count,
  SUM(json_array_length(json_extract(content, '$.items'))) as total_elements
FROM uniform_resource_transform 
WHERE uri LIKE '%md-select:%'
GROUP BY element_type
ORDER BY total_elements DESC;
```

## Tips and Best Practices

### Performance
- Use specific selectors instead of extracting everything
- Process large document sets in batches
- Index frequently queried JSON paths

### Selector Strategy
- Start with broad selectors (`#`, `P:`) for exploration
- Refine to specific text matches for targeted extraction
- Combine multiple selectors for comprehensive analysis

### Common Patterns
```bash
# Document structure analysis
--md-select="outline:#" --md-select="sections:##"

# Content extraction  
--md-select="text:P:" --md-select="lists:-" --md-select="data:\|"

# Reference gathering
--md-select="links:[]()" --md-select="citations:>"

# Code documentation
--md-select="examples:\`\`\`" --md-select="apis:# api"
```

## Troubleshooting

### No Results
- Check that markdown files were properly ingested
- Verify selector syntax (case-sensitive for patterns)
- Use broad selectors first, then narrow down

### Malformed JSON
- Some complex markdown may not parse perfectly
- Check the original markdown for formatting issues
- Try simpler selectors if complex ones fail

### Performance Issues
- Large documents may take time to process
- Consider splitting large files or using more specific selectors
- Monitor database size with frequent transforms

## Implementation Details

- **Parser**: Uses the `mdq` library (v0.4.1) for reliable Markdown parsing
- **Storage**: JSON content stored as TEXT in SQLite with full JSON support
- **Selectors**: Based on markdown AST traversal, not regex
- **Encoding**: Full Unicode support for international content

---

For more information, see the implementation in `src/resource_serde/src/shell/transformers/md.rs`.