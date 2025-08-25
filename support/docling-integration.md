# Docling Integration with surveilr

## Overview

This document describes the integration of [Docling](https://github.com/docling-project/docling) with surveilr's AI Context Middleware. Docling is IBM Research's open-source document processing library that extracts rich document structure from complex documents and provides a unified `DoclingDocument` representation format.

## Architecture

### Document Processing Pipeline

```
Document → Docling → DoclingDocument (Pydantic) → JSON + Markdown → surveilr RSSD
```

### Integration Strategy

**Docling Role**: Structure extraction from complex documents (PDFs, DOCX, PPTX, etc.)
**Markitdown Role**: Content normalization to Markdown substrate

Together they enable:
- **Upstream**: Complex document processing with rich structure extraction
- **Downstream**: Uniform, queryable format for SQL engines and LLMs

## Installation

### Prerequisites

1. Python 3.9+ with pip
2. surveilr installed and configured

### Install Docling Dependencies

```bash
pip install -r support/docling-requirements.txt
```

Or manually:
```bash
pip install docling>=2.0.0 docling-core>=1.0.0 pydantic>=2.0.0
```

## Capturable Executable

The integration is implemented as a Python Capturable Executable:
`support/test-fixtures/docling-processor.surveilr-SQL.py`

### Usage

```bash
# Direct execution - output SQL to file
python3 /Users/macbook/Documents/resource-surveillance/support/test-fixtures/docling-processor.surveilr-SQL.py /Users/macbook/Documents/resource-surveillance/support/test-fixtures/sample.pdf > docling-output.sql

# Execute the generated SQL to create tables and insert data
sqlite3 resource-surveillance.sqlite.db < docling-output.sql

```

## Database Schema

### Tables Created

#### `docling_documents`
Stores the complete DoclingDocument JSON and metadata:

```sql
CREATE TABLE docling_documents (
    document_id TEXT PRIMARY KEY,           -- Unique hash-based ID
    file_path TEXT NOT NULL,               -- Original file path
    file_hash TEXT NOT NULL,               -- SHA256 of file content
    processed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    docling_json TEXT NOT NULL,            -- Complete DoclingDocument JSON
    markdown_content TEXT,                 -- Markdown representation
    file_size INTEGER,                     -- File size in bytes
    processing_status TEXT DEFAULT 'success'
);
```

#### `docling_content_items`
Stores individual content elements for querying:

```sql
CREATE TABLE docling_content_items (
    item_id TEXT PRIMARY KEY,              -- Unique item identifier
    document_id TEXT,                      -- Reference to parent document
    item_type TEXT NOT NULL,               -- 'text', 'table', 'picture', 'key_value'
    content TEXT,                          -- Item content (text/JSON)
    bbox_data TEXT,                        -- JSON array of bounding boxes
    page_number INTEGER,                   -- Page location
    label TEXT,                           -- Content label/type
    FOREIGN KEY (document_id) REFERENCES docling_documents(document_id)
);
```

## DoclingDocument Schema

The `DoclingDocument` is a Pydantic model with these key components:

### Content Collections
- **`texts`**: Text items (paragraphs, headings, equations)
- **`tables`**: Structured table data with cell relationships
- **`pictures`**: Image content with metadata  
- **`key_value_items`**: Key-value pair data

### Document Structure
- **`body`**: Root node for main document content (hierarchical tree)
- **`furniture`**: Non-body items (headers, footers, page numbers)
- **`groups`**: Container items (lists, chapters, sections)

### Metadata Features
- **Layout information**: Bounding boxes for all items
- **Reading order**: Maintained through tree structure
- **JSON pointers**: For parent-child relationships
- **Provenance tracking**: Source document references

## Supported Document Formats

- **PDFs** (with advanced layout understanding)
- **Microsoft Office**: DOCX, PPTX, XLSX
- **Web documents**: HTML
- **Images**: PNG, TIFF, JPEG (with OCR)
- **Audio**: WAV, MP3 (with ASR)
- **Scanned documents** (with OCR capabilities)

## Testing

### Method 1: Direct Testing

```bash

# Run the integration test (outputs to console)
./test-docling-integration.sh

# Run with output to file
python3 test-fixtures/docling-processor.surveilr-SQL.py test-fixtures/sample.pdf > docling-test-output.sql

# Execute the SQL to create tables and test data insertion
sqlite3 ../resource-surveillance.sqlite.db < docling-test-output.sql

# Query the results
sqlite3 ../resource-surveillance.sqlite.db "SELECT document_id, file_path, file_size FROM docling_documents;"
```

## References

- [Docling GitHub Repository](https://github.com/docling-project/docling)
- [Docling Documentation](https://docling-project.github.io/docling/)
- [DoclingDocument Schema](https://github.com/docling-project/docling-core)