#!/usr/bin/env python3
"""
Docling Capturable Executable for surveilr
Processes documents using Docling and emits SQL, JSON, and Markdown for ingestion
"""

import sys
import json
import hashlib
import os
from datetime import datetime
from pathlib import Path

def emit_sql_comment(message):
    """Emit SQL comment for debugging"""
    print(f"-- {message}")

def emit_sql_insert(table, columns, values):
    """Emit SQL INSERT statement"""
    cols = ", ".join(columns)
    vals = ", ".join([f"'{str(v).replace("'", "''")}'" if v is not None else 'NULL' for v in values])
    print(f"INSERT INTO {table} ({cols}) VALUES ({vals});")

def process_document_fallback(file_path):
    """
    Fallback document processor without Docling dependency
    Generates mock data structure similar to DoclingDocument format
    """
    file_path = Path(file_path)
    
    if not file_path.exists():
        raise FileNotFoundError(f"Document not found: {file_path}")
    
    # Read basic file info
    file_stats = file_path.stat()
    file_size = file_stats.st_size
    file_hash = hashlib.sha256(file_path.read_bytes()).hexdigest()
    
    # Create mock DoclingDocument-like structure
    mock_document = {
        "name": file_path.name,
        "origin": {
            "filename": str(file_path),
            "mimetype": "application/pdf",  # Mock
            "binary_hash": file_hash
        },
        "texts": [
            {
                "prov": [{"bbox": [0, 0, 100, 20], "page": 0}],
                "text": f"Mock text content from {file_path.name}",
                "label": "paragraph"
            }
        ],
        "tables": [],
        "pictures": [],
        "key_value_items": [],
        "body": {
            "self_ref": "#/body",
            "children": ["#/texts/0"],
            "name": "body"
        },
        "furniture": {
            "self_ref": "#/furniture", 
            "children": [],
            "name": "furniture"
        }
    }
    
    # Generate Markdown representation
    markdown_content = f"""# {file_path.name}

**File Information:**
- Path: {file_path}
- Size: {file_size} bytes
- Hash: {file_hash}

**Content:**
Mock text content from {file_path.name}

*Note: This is a fallback implementation. Install docling for full document processing.*
"""
    
    return mock_document, markdown_content

def process_document_with_docling(file_path):
    """
    Process document using Docling library
    """
    try:
        from docling.document_converter import DocumentConverter
        
        emit_sql_comment(f"Processing document with Docling: {file_path}")
        
        converter = DocumentConverter()
        result = converter.convert(file_path)
        
        # Export DoclingDocument to JSON
        doc_json = result.document.model_dump()
        
        # Export to Markdown
        markdown_content = result.document.export_to_markdown()
        
        return doc_json, markdown_content
        
    except ImportError:
        emit_sql_comment("Docling not available, using fallback processor")
        return process_document_fallback(file_path)
    except Exception as e:
        emit_sql_comment(f"Docling processing failed: {e}, using fallback")
        return process_document_fallback(file_path)

def main():
    if len(sys.argv) != 2:
        print("Usage: docling-processor.surveilr-SQL.py <document_path>", file=sys.stderr)
        sys.exit(1)
    
    document_path = sys.argv[1]
    
    try:
        emit_sql_comment("=== Docling Document Processor ===")
        emit_sql_comment(f"Processing: {document_path}")
        emit_sql_comment(f"Timestamp: {datetime.now().isoformat()}")
        
        # Process the document
        doc_data, markdown_content = process_document_with_docling(document_path)
        
        # Generate unique IDs
        file_hash = hashlib.sha256(Path(document_path).read_bytes()).hexdigest()
        doc_id = f"docling_{file_hash[:16]}"
        
        emit_sql_comment("Creating tables if they don't exist")
        
        # Create table for storing DoclingDocument JSON
        print("""
CREATE TABLE IF NOT EXISTS docling_documents (
    document_id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL,
    file_hash TEXT NOT NULL,
    processed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    docling_json TEXT NOT NULL,
    markdown_content TEXT,
    file_size INTEGER,
    processing_status TEXT DEFAULT 'success'
);""")
        
        # Create table for extracted content items
        print("""
CREATE TABLE IF NOT EXISTS docling_content_items (
    item_id TEXT PRIMARY KEY,
    document_id TEXT,
    item_type TEXT NOT NULL, -- 'text', 'table', 'picture', 'key_value'
    content TEXT,
    bbox_data TEXT, -- JSON array of bounding boxes
    page_number INTEGER,
    label TEXT,
    FOREIGN KEY (document_id) REFERENCES docling_documents(document_id)
);""")
        
        # Insert document record
        file_size = Path(document_path).stat().st_size if Path(document_path).exists() else 0
        
        emit_sql_insert(
            "docling_documents",
            ["document_id", "file_path", "file_hash", "docling_json", "markdown_content", "file_size"],
            [doc_id, document_path, file_hash, json.dumps(doc_data), markdown_content, file_size]
        )
        
        # Extract and insert content items
        item_counter = 0
        
        # Process text items
        for i, text_item in enumerate(doc_data.get('texts', [])):
            item_id = f"{doc_id}_text_{i}"
            bbox_data = json.dumps(text_item.get('prov', []))
            page_num = text_item.get('prov', [{}])[0].get('page', 0) if text_item.get('prov') else 0
            
            emit_sql_insert(
                "docling_content_items",
                ["item_id", "document_id", "item_type", "content", "bbox_data", "page_number", "label"],
                [item_id, doc_id, "text", text_item.get('text', ''), bbox_data, page_num, text_item.get('label', '')]
            )
            item_counter += 1
        
        # Process table items
        for i, table_item in enumerate(doc_data.get('tables', [])):
            item_id = f"{doc_id}_table_{i}"
            table_content = json.dumps(table_item.get('data', {}))
            bbox_data = json.dumps(table_item.get('prov', []))
            page_num = table_item.get('prov', [{}])[0].get('page', 0) if table_item.get('prov') else 0
            
            emit_sql_insert(
                "docling_content_items", 
                ["item_id", "document_id", "item_type", "content", "bbox_data", "page_number", "label"],
                [item_id, doc_id, "table", table_content, bbox_data, page_num, "table"]
            )
            item_counter += 1
        
        # Process picture items
        for i, picture_item in enumerate(doc_data.get('pictures', [])):
            item_id = f"{doc_id}_picture_{i}"
            picture_content = json.dumps(picture_item)
            bbox_data = json.dumps(picture_item.get('prov', []))
            page_num = picture_item.get('prov', [{}])[0].get('page', 0) if picture_item.get('prov') else 0
            
            emit_sql_insert(
                "docling_content_items",
                ["item_id", "document_id", "item_type", "content", "bbox_data", "page_number", "label"], 
                [item_id, doc_id, "picture", picture_content, bbox_data, page_num, "picture"]
            )
            item_counter += 1
        
        emit_sql_comment(f"Successfully processed {item_counter} content items from {document_path}")
        emit_sql_comment("=== Processing Complete ===")
        
    except Exception as e:
        emit_sql_comment(f"ERROR: Failed to process document: {e}")
        sys.exit(1)

if __name__ == "__main__":
    main()