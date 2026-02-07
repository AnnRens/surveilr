#!/bin/bash
# Export sample data from RSSD for Meilisearch indexing

RSSD_PATH="${1:-resource-surveillance.sqlite.db}"
OUTPUT_FILE="${2:-sample-data.json}"
LIMIT="${3:-100}"

if [ ! -f "$RSSD_PATH" ]; then
    echo "Error: RSSD database not found at $RSSD_PATH"
    echo "Usage: $0 [rssd-path] [output-file] [limit]"
    exit 1
fi

echo "Exporting data from RSSD: $RSSD_PATH"
echo "Output file: $OUTPUT_FILE"
echo "Limit: $LIMIT records"
echo ""

# Export uniform_resource data to JSON format for Meilisearch
sqlite3 "$RSSD_PATH" <<EOF | jq -s '.' > "$OUTPUT_FILE"
.mode json
SELECT
    uniform_resource_id as id,
    uri,
    CAST(content AS TEXT) as content,
    nature,
    size_bytes,
    datetime(last_modified_at) as last_modified_at,
    frontmatter,
    device_id,
    ingest_session_id,
    datetime(created_at) as created_at
FROM uniform_resource
WHERE content IS NOT NULL
  AND length(content) < 100000  -- Skip very large files
LIMIT $LIMIT;
EOF

if [ $? -eq 0 ]; then
    RECORD_COUNT=$(jq 'length' "$OUTPUT_FILE")
    echo "✓ Successfully exported $RECORD_COUNT records to $OUTPUT_FILE"
    echo ""
    echo "Sample record:"
    jq '.[0]' "$OUTPUT_FILE" | head -20
else
    echo "✗ Export failed"
    exit 1
fi
