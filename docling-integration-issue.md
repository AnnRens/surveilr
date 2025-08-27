# Add Docling Document Processing Integration

## Summary
Integrate Docling document processing capabilities into surveilr as a Capturable Executable to enhance AI Context Middleware with advanced document parsing and content extraction.

## Description
This enhancement adds support for processing various document formats (PDF, DOCX, PPTX, etc.) using IBM's Docling library, extracting structured content including text, tables, images, and metadata for ingestion into the RSSD.

## Implementation Details

### What's Been Implemented
- **Type-safe Capturable Executable**: `support/test-fixtures/docling-processor.surveilr-SQL.py`
- **SQLAlchemy ORM Integration**: Modern type-safe database operations replacing error-prone SQL strings
- **Fallback Processing**: Works without Docling dependency installed
- **Structured Data Extraction**: 
  - Document metadata and content
  - Text blocks with positioning data
  - Tables with structure preservation
  - Images and figures
  - Key-value pairs

### Database Schema
```sql
-- Documents table
CREATE TABLE docling_documents (
    document_id VARCHAR(50) PRIMARY KEY,
    file_path VARCHAR(500) NOT NULL,
    file_hash VARCHAR(64) NOT NULL,
    processed_at TEXT NOT NULL,
    docling_json TEXT NOT NULL,
    markdown_content TEXT,
    file_size INTEGER,
    processing_status VARCHAR(20) NOT NULL
);

-- Content items table
CREATE TABLE docling_content_items (
    item_id VARCHAR(100) PRIMARY KEY,
    document_id VARCHAR(50) NOT NULL,
    item_type VARCHAR(20) NOT NULL, -- 'text', 'table', 'picture', 'key_value'
    content TEXT,
    bbox_data TEXT, -- JSON bounding box coordinates
    page_number INTEGER,
    label TEXT,
    FOREIGN KEY(document_id) REFERENCES docling_documents(document_id)
);
```

### Key Features
1. **Type Safety**: Uses SQLAlchemy ORM models with full type annotations
2. **SQL Injection Protection**: Parameterized queries instead of string concatenation
3. **Graceful Degradation**: Falls back to mock processing if Docling unavailable
4. **Comprehensive Extraction**: Processes text, tables, images, and metadata
5. **Surveilr Integration**: Emits SQL for direct ingestion into RSSD

## Usage
```bash
# Process a document
python support/test-fixtures/docling-processor.surveilr-SQL.py path/to/document.pdf

# With surveilr integration
surveilr ingest files --capturable-exec-sql-py-path support/test-fixtures/docling-processor.surveilr-SQL.py documents/
```

## Dependencies
- `sqlalchemy>=2.0.0` - Type-safe ORM (required)
- `docling>=2.0.0` - Document processing (optional, falls back if missing)
- `docling-core>=1.0.0` - Core data types
- `pydantic>=2.0.0` - Data validation

## Benefits
- **Enhanced Document Intelligence**: Extract structured content from complex documents
- **Type Safety**: Reduce bugs with compile-time type checking
- **Better Maintainability**: Clean ORM code vs SQL string manipulation
- **AI Context Enhancement**: Rich document metadata for better AI responses
- **Flexible Integration**: Works with existing surveilr workflows

## Testing
```bash
# Install dependencies
pip install -r support/docling-requirements.txt

# Test with sample document
python support/test-fixtures/docling-processor.surveilr-SQL.py support/test-fixtures/sample.pdf

# Verify SQL output and database schema
```

## Future Enhancements
- Async processing for large document batches
- OCR integration for scanned documents
- Advanced table structure preservation
- Image content analysis
- Multi-language document support

---

**Labels**: enhancement, ai-context, document-processing, type-safety, sqlalchemy
**Priority**: Medium
**Effort**: 2-3 days (already implemented, needs review/testing)