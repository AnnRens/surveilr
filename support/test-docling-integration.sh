#!/bin/bash

# Test script for Docling integration with surveilr
# This script tests the Docling Capturable Executable

set -e

echo "=== Testing Docling Integration with surveilr ==="
echo

# Test with a sample PDF document
TEST_DOC="./test-fixtures/sample.pdf"

if [ ! -f "$TEST_DOC" ]; then
    echo "Sample document not found: $TEST_DOC"
    echo "Testing with fallback mode using an existing document..."
    TEST_DOC="./test-fixtures/demo_doc.docx"
fi

if [ ! -f "$TEST_DOC" ]; then
    echo "No test documents found. Creating a dummy file for testing..."
    echo "This is a test document content" > ./test-fixtures/test-docling.txt
    TEST_DOC="./test-fixtures/test-docling.txt"
fi

echo "Testing Docling Capturable Executable with: $TEST_DOC"
echo "=============================================="

# Run the Docling processor and output to console
echo "Output to console:"
python3 ./test-fixtures/docling-processor.surveilr-SQL.py "$TEST_DOC"

echo
echo "=============================================="
echo "Output to file:"

# Run the Docling processor and output to file
python3 ./test-fixtures/docling-processor.surveilr-SQL.py "$TEST_DOC" > docling-test-output.sql
echo "SQL output saved to: docling-test-output.sql"
echo "File size: $(wc -l < docling-test-output.sql) lines"

echo
echo "=== Test completed successfully! ==="
echo
echo "Next steps:"
echo "1. Install Docling dependencies: pip install -r docling-requirements.txt"
echo "2. Execute the SQL file: sqlite3 ../resource-surveillance.sqlite.db < docling-test-output.sql"
echo "3. Test with real documents using: surveilr ingest files ./path/to/documents/"
echo "4. Verify data with: sqlite3 ../resource-surveillance.sqlite.db \"SELECT * FROM docling_documents;\""