#!/usr/bin/env python3
"""
OCR Capturable Executable with SQL Output

Outputs SQL INSERT statements that surveilr can execute directly
into the RSSD database. Results are stored in a custom ocr_results table.

Usage:
    ./ocr-to-sql.surveilr-SQL.py <image-or-pdf-file> [language]

Requirements:
    pip install pytesseract Pillow

Output: SQL CREATE TABLE and INSERT statements
"""

import sys
import json
import hashlib
import os
import uuid
from datetime import datetime
from pathlib import Path
from typing import Dict, Any, Optional

try:
    import pytesseract
    from PIL import Image
    PYTESSERACT_AVAILABLE = True
except ImportError:
    PYTESSERACT_AVAILABLE = False
    print("-- ERROR: pytesseract or Pillow not installed", file=sys.stderr)
    print("-- Install with: pip install pytesseract Pillow", file=sys.stderr)
    sys.exit(1)


def sql_escape(value: Any) -> str:
    """Escape value for SQL"""
    if value is None:
        return 'NULL'
    if isinstance(value, (int, float)):
        return str(value)
    # Escape single quotes by doubling them
    return f"'{str(value).replace(chr(39), chr(39) + chr(39))}'"


def emit_sql_comment(message: str):
    """Print SQL comment"""
    print(f"-- {message}")


def emit_create_table():
    """Emit CREATE TABLE statement for OCR results"""
    print("""
-- Create OCR results table if it doesn't exist
CREATE TABLE IF NOT EXISTS ocr_results (
    ocr_id TEXT PRIMARY KEY,
    file_path TEXT NOT NULL,
    file_hash TEXT NOT NULL,
    file_size INTEGER,
    file_type TEXT,
    ocr_text TEXT NOT NULL,
    confidence_score REAL,
    char_count INTEGER,
    word_count INTEGER,
    line_count INTEGER,
    language TEXT DEFAULT 'eng',
    ocr_tool TEXT DEFAULT 'tesseract',
    tool_version TEXT,
    processed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    preprocessing_applied INTEGER DEFAULT 0,
    image_width INTEGER,
    image_height INTEGER
);

-- Create index for faster lookups
CREATE INDEX IF NOT EXISTS idx_ocr_results_file_hash ON ocr_results(file_hash);
CREATE INDEX IF NOT EXISTS idx_ocr_results_file_path ON ocr_results(file_path);
""")


def process_and_emit_sql(
    file_path: Path,
    language: str = 'eng',
    preprocess: bool = False
):
    """
    Process file with OCR and emit SQL INSERT statement

    Args:
        file_path: Path to image/PDF file
        language: Tesseract language code
        preprocess: Whether to apply preprocessing
    """
    emit_sql_comment(f"Processing file: {file_path}")

    try:
        # Load image
        image = Image.open(file_path)
        image_width, image_height = image.size

        # Convert to grayscale if preprocessing
        if preprocess and image.mode != 'L':
            image = image.convert('L')

        # Get file metadata
        file_stats = file_path.stat()
        file_size = file_stats.st_size
        file_hash = hashlib.sha256(file_path.read_bytes()).hexdigest()

        # Detect file type
        file_ext = file_path.suffix.lower()
        if file_ext == '.pdf':
            file_type = 'pdf'
        else:
            file_type = 'image'

        # Perform OCR
        ocr_text = pytesseract.image_to_string(image, lang=language)

        # Get confidence score
        try:
            ocr_data = pytesseract.image_to_data(
                image,
                lang=language,
                output_type=pytesseract.Output.DICT
            )

            confidences = [
                int(conf) for conf in ocr_data['conf']
                if conf != '-1' and str(conf).strip()
            ]

            avg_confidence = round(sum(confidences) / len(confidences), 2) if confidences else None
        except:
            avg_confidence = None

        # Get Tesseract version
        try:
            tool_version = str(pytesseract.get_tesseract_version())
        except:
            tool_version = "unknown"

        # Generate unique ID
        ocr_id = str(uuid.uuid4())

        # Calculate text statistics
        char_count = len(ocr_text)
        word_count = len(ocr_text.split())
        line_count = len(ocr_text.splitlines())

        # Emit INSERT statement
        print(f"""
INSERT INTO ocr_results (
    ocr_id,
    file_path,
    file_hash,
    file_size,
    file_type,
    ocr_text,
    confidence_score,
    char_count,
    word_count,
    line_count,
    language,
    ocr_tool,
    tool_version,
    processed_at,
    preprocessing_applied,
    image_width,
    image_height
) VALUES (
    {sql_escape(ocr_id)},
    {sql_escape(str(file_path))},
    {sql_escape(file_hash)},
    {sql_escape(file_size)},
    {sql_escape(file_type)},
    {sql_escape(ocr_text)},
    {sql_escape(avg_confidence)},
    {sql_escape(char_count)},
    {sql_escape(word_count)},
    {sql_escape(line_count)},
    {sql_escape(language)},
    {sql_escape('pytesseract')},
    {sql_escape(tool_version)},
    {sql_escape(datetime.utcnow().isoformat() + 'Z')},
    {sql_escape(1 if preprocess else 0)},
    {sql_escape(image_width)},
    {sql_escape(image_height)}
);
""")

        emit_sql_comment(f"Successfully processed: {file_path}")
        emit_sql_comment(f"OCR ID: {ocr_id}")
        emit_sql_comment(f"Extracted {word_count} words, {char_count} characters")
        emit_sql_comment(f"Confidence: {avg_confidence}%")

    except Exception as e:
        emit_sql_comment(f"ERROR processing {file_path}: {str(e)}")
        # Optionally emit error record
        error_id = str(uuid.uuid4())
        print(f"""
-- Error record
INSERT INTO ocr_results (
    ocr_id,
    file_path,
    file_hash,
    file_size,
    file_type,
    ocr_text,
    confidence_score,
    language,
    ocr_tool,
    processed_at
) VALUES (
    {sql_escape(error_id)},
    {sql_escape(str(file_path))},
    {sql_escape('error')},
    {sql_escape(0)},
    {sql_escape('error')},
    {sql_escape(f'ERROR: {str(e)}')},
    {sql_escape(0)},
    {sql_escape(language)},
    {sql_escape('pytesseract')},
    {sql_escape(datetime.utcnow().isoformat() + 'Z')}
);
""")


def main():
    """Main entry point"""
    if not PYTESSERACT_AVAILABLE:
        sys.exit(1)

    # Parse arguments
    if len(sys.argv) < 2:
        emit_sql_comment("Usage: ocr-to-sql.surveilr-SQL.py <file> [language]")
        sys.exit(1)

    file_path = Path(sys.argv[1])
    language = sys.argv[2] if len(sys.argv) > 2 else 'eng'

    # Validate file exists
    if not file_path.exists():
        emit_sql_comment(f"ERROR: File not found: {file_path}")
        sys.exit(1)

    # Emit schema
    emit_sql_comment("=" * 60)
    emit_sql_comment("OCR Capturable Executable - SQL Output")
    emit_sql_comment(f"File: {file_path}")
    emit_sql_comment(f"Language: {language}")
    emit_sql_comment(f"Timestamp: {datetime.utcnow().isoformat()}Z")
    emit_sql_comment("=" * 60)
    print()

    emit_create_table()
    print()

    # Process file
    process_and_emit_sql(file_path, language=language, preprocess=True)

    print()
    emit_sql_comment("End of OCR processing")


if __name__ == '__main__':
    main()
