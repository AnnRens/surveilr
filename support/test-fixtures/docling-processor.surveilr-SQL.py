#!/usr/bin/env python3
"""
Docling Capturable Executable for surveilr
Type-safe implementation using SQLAlchemy ORM for better maintainability and security
"""

import sys
import json
import hashlib
import os
from datetime import datetime
from pathlib import Path
from typing import List, Dict, Any, Optional

# SQLAlchemy imports - best Python ORM with full type safety
try:
    from sqlalchemy import create_engine, String, Integer, Text, DateTime, ForeignKey
    from sqlalchemy.orm import DeclarativeBase, Mapped, mapped_column, Session, relationship
    from sqlalchemy.sql import text
    from sqlalchemy.dialects.sqlite import insert
    SQLALCHEMY_AVAILABLE = True
    
    class Base(DeclarativeBase):
        """SQLAlchemy declarative base"""
        pass

    class DoclingDocument(Base):
        """Type-safe SQLAlchemy model for Docling documents"""
        __tablename__ = 'docling_documents'

        document_id: Mapped[str] = mapped_column(String(50), primary_key=True)
        file_path: Mapped[str] = mapped_column(String(500), nullable=False)
        file_hash: Mapped[str] = mapped_column(String(64), nullable=False)
        processed_at: Mapped[str] = mapped_column(Text, nullable=False)
        docling_json: Mapped[str] = mapped_column(Text, nullable=False)
        markdown_content: Mapped[Optional[str]] = mapped_column(Text)
        file_size: Mapped[Optional[int]] = mapped_column(Integer)
        processing_status: Mapped[str] = mapped_column(String(20), default='success')
        
        content_items: Mapped[List["DoclingContentItem"]] = relationship(
            "DoclingContentItem", back_populates="document", cascade="all, delete-orphan"
        )

    class DoclingContentItem(Base):
        """Type-safe SQLAlchemy model for extracted content items"""
        __tablename__ = 'docling_content_items'

        item_id: Mapped[str] = mapped_column(String(100), primary_key=True)
        document_id: Mapped[str] = mapped_column(String(50), ForeignKey('docling_documents.document_id'), nullable=False)
        item_type: Mapped[str] = mapped_column(String(20), nullable=False)
        content: Mapped[Optional[str]] = mapped_column(Text)
        bbox_data: Mapped[Optional[str]] = mapped_column(Text)
        page_number: Mapped[Optional[int]] = mapped_column(Integer)
        label: Mapped[Optional[str]] = mapped_column(String(100))
        
        document: Mapped["DoclingDocument"] = relationship("DoclingDocument", back_populates="content_items")

except ImportError:
    SQLALCHEMY_AVAILABLE = False
    print("-- WARNING: SQLAlchemy not available, falling back to string-based SQL")
    
    # Create dummy classes for fallback
    class Base:
        pass
    
    class DoclingDocument:
        pass
    
    class DoclingContentItem:
        pass

def emit_sql_comment(message):
    """Emit SQL comment for debugging"""
    print(f"-- {message}")

def emit_sql_insert(table, columns, values):
    """Legacy SQL string method - kept for fallback"""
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

def emit_create_tables_sqlalchemy():
    """Emit CREATE TABLE statements using SQLAlchemy models"""
    if not SQLALCHEMY_AVAILABLE:
        # Fallback to original string-based approach
        emit_sql_comment("Using fallback string-based table creation")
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
        print("""
CREATE TABLE IF NOT EXISTS docling_content_items (
    item_id TEXT PRIMARY KEY,
    document_id TEXT,
    item_type TEXT NOT NULL,
    content TEXT,
    bbox_data TEXT,
    page_number INTEGER,
    label TEXT,
    FOREIGN KEY (document_id) REFERENCES docling_documents(document_id)
);""")
        return
    
    # Type-safe table creation with SQLAlchemy
    emit_sql_comment("Creating tables with SQLAlchemy-generated DDL")
    engine = create_engine("sqlite:///:memory:", echo=False)
    
    from sqlalchemy.schema import CreateTable
    for table in Base.metadata.tables.values():
        create_stmt = CreateTable(table, if_not_exists=True)
        print(str(create_stmt.compile(dialect=engine.dialect)).strip() + ";")

def process_with_sqlalchemy(document_path: str, doc_data: Dict[str, Any], markdown_content: str):
    """Process document using type-safe SQLAlchemy ORM"""
    if not SQLALCHEMY_AVAILABLE:
        return process_with_strings(document_path, doc_data, markdown_content)
    
    emit_sql_comment("Using type-safe SQLAlchemy ORM processing")
    
    # Create in-memory engine for SQL generation
    engine = create_engine("sqlite:///:memory:", echo=False)
    
    # Generate unique IDs
    file_hash = hashlib.sha256(Path(document_path).read_bytes()).hexdigest()
    doc_id = f"docling_{file_hash[:16]}"
    file_size = Path(document_path).stat().st_size if Path(document_path).exists() else 0
    
    # Create type-safe document record
    document = DoclingDocument(
        document_id=doc_id,
        file_path=document_path,
        file_hash=file_hash,
        processed_at=datetime.now().strftime('%Y-%m-%d %H:%M:%S'),
        docling_json=json.dumps(doc_data),
        markdown_content=markdown_content,
        file_size=file_size,
        processing_status='success'
    )
    
    # Generate type-safe INSERT for document
    doc_insert = insert(DoclingDocument.__table__).values(
        document_id=document.document_id,
        file_path=document.file_path,
        file_hash=document.file_hash,
        processed_at=document.processed_at,
        docling_json=document.docling_json,
        markdown_content=document.markdown_content,
        file_size=document.file_size,
        processing_status=document.processing_status
    )
    
    doc_sql = str(doc_insert.compile(dialect=engine.dialect, compile_kwargs={"literal_binds": True}))
    print(doc_sql + ";")
    
    # Process content items with type safety
    item_counter = 0
    
    # Process text items
    for i, text_item in enumerate(doc_data.get('texts', [])):
        item = DoclingContentItem(
            item_id=f"{doc_id}_text_{i}",
            document_id=doc_id,
            item_type="text",
            content=text_item.get('text', ''),
            bbox_data=json.dumps(text_item.get('prov', [])),
            page_number=text_item.get('prov', [{}])[0].get('page', 0) if text_item.get('prov') else 0,
            label=text_item.get('label', '')
        )
        
        item_insert = insert(DoclingContentItem.__table__).values(
            item_id=item.item_id,
            document_id=item.document_id,
            item_type=item.item_type,
            content=item.content,
            bbox_data=item.bbox_data,
            page_number=item.page_number,
            label=item.label
        )
        
        item_sql = str(item_insert.compile(dialect=engine.dialect, compile_kwargs={"literal_binds": True}))
        print(item_sql + ";")
        item_counter += 1
    
    # Process table items
    for i, table_item in enumerate(doc_data.get('tables', [])):
        item = DoclingContentItem(
            item_id=f"{doc_id}_table_{i}",
            document_id=doc_id,
            item_type="table",
            content=json.dumps(table_item.get('data', {})),
            bbox_data=json.dumps(table_item.get('prov', [])),
            page_number=table_item.get('prov', [{}])[0].get('page', 0) if table_item.get('prov') else 0,
            label="table"
        )
        
        item_insert = insert(DoclingContentItem.__table__).values(
            item_id=item.item_id,
            document_id=item.document_id,
            item_type=item.item_type,
            content=item.content,
            bbox_data=item.bbox_data,
            page_number=item.page_number,
            label=item.label
        )
        
        item_sql = str(item_insert.compile(dialect=engine.dialect, compile_kwargs={"literal_binds": True}))
        print(item_sql + ";")
        item_counter += 1
    
    # Process picture items
    for i, picture_item in enumerate(doc_data.get('pictures', [])):
        item = DoclingContentItem(
            item_id=f"{doc_id}_picture_{i}",
            document_id=doc_id,
            item_type="picture",
            content=json.dumps(picture_item),
            bbox_data=json.dumps(picture_item.get('prov', [])),
            page_number=picture_item.get('prov', [{}])[0].get('page', 0) if picture_item.get('prov') else 0,
            label="picture"
        )
        
        item_insert = insert(DoclingContentItem.__table__).values(
            item_id=item.item_id,
            document_id=item.document_id,
            item_type=item.item_type,
            content=item.content,
            bbox_data=item.bbox_data,
            page_number=item.page_number,
            label=item.label
        )
        
        item_sql = str(item_insert.compile(dialect=engine.dialect, compile_kwargs={"literal_binds": True}))
        print(item_sql + ";")
        item_counter += 1
    
    return item_counter

def process_with_strings(document_path: str, doc_data: Dict[str, Any], markdown_content: str):
    """Legacy string-based processing (fallback)"""
    emit_sql_comment("Using legacy string-based SQL generation")
    
    # Generate unique IDs
    file_hash = hashlib.sha256(Path(document_path).read_bytes()).hexdigest()
    doc_id = f"docling_{file_hash[:16]}"
    file_size = Path(document_path).stat().st_size if Path(document_path).exists() else 0
    
    # Insert document record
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
    
    return item_counter

def main():
    if len(sys.argv) != 2:
        print("Usage: docling-processor.surveilr-SQL.py <document_path>", file=sys.stderr)
        sys.exit(1)
    
    document_path = sys.argv[1]
    
    try:
        if SQLALCHEMY_AVAILABLE:
            emit_sql_comment("=== Type-Safe Docling Document Processor (SQLAlchemy) ===")
        else:
            emit_sql_comment("=== Docling Document Processor (Fallback) ===")
        
        emit_sql_comment(f"Processing: {document_path}")
        emit_sql_comment(f"Timestamp: {datetime.now().isoformat()}")
        emit_sql_comment(f"SQLAlchemy Available: {SQLALCHEMY_AVAILABLE}")
        
        # Process the document
        doc_data, markdown_content = process_document_with_docling(document_path)
        
        emit_sql_comment("Creating tables")
        emit_create_tables_sqlalchemy()
        
        # Process with appropriate method
        item_counter = process_with_sqlalchemy(document_path, doc_data, markdown_content)
        
        emit_sql_comment(f"Successfully processed {item_counter} content items from {document_path}")
        if SQLALCHEMY_AVAILABLE:
            emit_sql_comment("✅ Type-safe processing completed with SQLAlchemy ORM")
        else:
            emit_sql_comment("⚠️  Fallback processing completed with string-based SQL")
        emit_sql_comment("=== Processing Complete ===")
        
    except Exception as e:
        emit_sql_comment(f"ERROR: Failed to process document: {e}")
        sys.exit(1)

if __name__ == "__main__":
    main()