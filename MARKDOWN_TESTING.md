# Markdown Testing Guide for Surveilr

This guide covers testing the complete markdown transformation workflow in Surveilr, from ingestion through to queryable JSON extraction using mdq selectors.

## Overview

The markdown transformation process in Surveilr:
1. **Ingestion**: PDF/DOCX/XLSX files are transformed to markdown during ingestion
2. **Transform-Markdown**: Markdown files are processed using mdq selectors to extract specific elements as JSON
3. **Querying**: Extracted JSON can be queried from the `uniform_resource_transform` table

## Test File Setup

Use the provided comprehensive test file that includes all markdown elements:

```bash
# Use the test file: test-mdq-selectors-comprehensive.md
surveilr ingest files -r ./support/test-fixtures
```

## mdq Selector Reference

Based on the [mdq test cases](https://github.com/yshavit/mdq/tree/main/tests/md_cases), here are all working selectors:

### Headers/Sections
```bash
# All headers
surveilr orchestrate transform-markdown --md-select="all_headers:#"

# Specific header by text (case-insensitive)
surveilr orchestrate transform-markdown --md-select="alpha_section:# alpha"
surveilr orchestrate transform-markdown --md-select="sub_section:# sub"
```

### Paragraphs  
```bash
# All paragraphs
surveilr orchestrate transform-markdown --md-select="all_paragraphs:P:"

# Paragraphs with specific text
surveilr orchestrate transform-markdown --md-select="specific_para:P: standalone paragraph"
```

### Links
```bash
# All links
surveilr orchestrate transform-markdown --md-select="all_links:[]()"

# Links by text
surveilr orchestrate transform-markdown --md-select="inline_links:[an inline]()"

# Links by URL  
surveilr orchestrate transform-markdown --md-select="ref_links:[](\"/referenced\")"

# All images
surveilr orchestrate transform-markdown --md-select="images:![]()"
```

### Lists
```bash
# Ordered lists
surveilr orchestrate transform-markdown --md-select="ordered_lists:1."

# Unordered lists  
surveilr orchestrate transform-markdown --md-select="unordered_lists:-"

# All tasks (checked and unchecked)
surveilr orchestrate transform-markdown --md-select="all_tasks:- [?]"

# Incomplete tasks only
surveilr orchestrate transform-markdown --md-select="incomplete_tasks:- [ ]"

# Completed tasks only
surveilr orchestrate transform-markdown --md-select="completed_tasks:- [x]"
```

### Blockquotes
```bash
# All blockquotes
surveilr orchestrate transform-markdown --md-select="all_blockquotes:>"

# Blockquotes with specific text
surveilr orchestrate transform-markdown --md-select="specific_quote:> blockquote two"

# Blockquotes containing lists
surveilr orchestrate transform-markdown --md-select="quote_with_list:> - This"
```

### Tables
```bash
# All table data
surveilr orchestrate transform-markdown --md-select="all_table_data::-: * :-:"

# Specific column by header name
surveilr orchestrate transform-markdown --md-select="column_a::-: Column A :-:"
surveilr orchestrate transform-markdown --md-select="descriptions::-: Description :-:"

# Specific row by content
surveilr orchestrate transform-markdown --md-select="alpha_row::-: * :-: Alpha"
```

## Complete Test Commands

### Test 1: Basic Elements
```bash
surveilr orchestrate transform-markdown \
  --md-select="all_headers:#" \
  --md-select="all_paragraphs:P:" \
  --md-select="all_links:[]()" \
  --md-select="all_blockquotes:>"
```

### Test 2: List Elements
```bash  
surveilr orchestrate transform-markdown \
  --md-select="ordered_lists:1." \
  --md-select="unordered_lists:-" \
  --md-select="all_tasks:- [?]" \
  --md-select="incomplete_tasks:- [ ]" \
  --md-select="completed_tasks:- [x]"
```

### Test 3: Table Elements
```bash
surveilr orchestrate transform-markdown \
  --md-select="all_table_data::-: * :-:" \
  --md-select="column_a::-: Column A :-:" \
  --md-select="column_b::-: Column B :-:"
```

### Test 4: Specific Content
```bash
surveilr orchestrate transform-markdown \
  --md-select="alpha_section:# alpha" \
  --md-select="bravo_section:# bravo" \
  --md-select="inline_links:[an inline]()" \
  --md-select="images:![]()"
```

## Querying Results

After transformation, query the results:

```sql
-- See all transforms
SELECT uri, content FROM uniform_resource_transform;

-- See transforms from specific file
SELECT uri, content FROM uniform_resource_transform 
WHERE uri LIKE '%test-mdq-selectors-comprehensive.md%';

-- See specific selector results
SELECT uri, content FROM uniform_resource_transform 
WHERE uri LIKE '%/md-select:all_headers%';
```

## End-to-End Workflow Test

Complete workflow from PDF ingestion to JSON extraction:

```bash
# 1. Ingest PDF/DOCX files (transforms to markdown with nature='md')
surveilr ingest files -d test.db documents/

# 2. Extract specific elements using mdq selectors  
surveilr orchestrate transform-markdown \
  --md-select="headers:#" \
  --md-select="paragraphs:P:" \
  --md-select="links:[]()" \
  --md-select="tables::-: * :-:"

# 3. Query extracted JSON
sqlite3 test.db "SELECT uri, json_extract(content, '$') FROM uniform_resource_transform WHERE uri LIKE '%md-select:%';"
```

## Troubleshooting

### Content is NULL after transform
- Ensure you're using the updated binary with `reduce_data_duplication: false` for markdown
- Check that files have `nature = 'md'` in the `uniform_resource` table

### Selector syntax errors
- Use exact syntax from this guide
- Test selectors individually first
- Check mdq test cases for complex selectors: https://github.com/yshavit/mdq/tree/main/tests/md_cases

### No matches found
- Verify the markdown content actually contains the elements you're selecting
- Use broader selectors (e.g., `#` instead of `# specific text`)
- Check case sensitivity for quoted selectors

## Advanced Selectors

### Chained Selectors
```bash
# Multiple conditions
--md-select="complex:[an inline]() | [](\"/referenced\")"
```

### Regex Patterns
```bash  
# Using regex for flexible matching
--md-select="regex_headers:# /Alpha|Bravo/"
```

### Front Matter
```bash
# Extract YAML front matter
--md-select="frontmatter:---"
```

This comprehensive guide covers all tested and working mdq selectors for Surveilr's markdown transformation system.