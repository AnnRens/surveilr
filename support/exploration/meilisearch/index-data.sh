#!/bin/bash
# Index sample data into Meilisearch

MEILISEARCH_URL="${MEILISEARCH_URL:-http://127.0.0.1:7700}"
INDEX_NAME="${INDEX_NAME:-surveilr_resources}"
DATA_FILE="${1:-sample-data.json}"

if [ ! -f "$DATA_FILE" ]; then
    echo "Error: Data file not found at $DATA_FILE"
    echo "Usage: $0 [data-file.json]"
    echo ""
    echo "Run export-rssd-data.sh first to generate sample data"
    exit 1
fi

echo "Meilisearch URL: $MEILISEARCH_URL"
echo "Index name: $INDEX_NAME"
echo "Data file: $DATA_FILE"
echo ""

# Check if Meilisearch is running
if ! curl -s "$MEILISEARCH_URL/health" > /dev/null 2>&1; then
    echo "Error: Meilisearch is not running at $MEILISEARCH_URL"
    echo "Run ./start-meilisearch.sh first"
    exit 1
fi

echo "✓ Meilisearch is running"
echo ""

# Create/update index
echo "Creating index '$INDEX_NAME'..."
curl -s -X POST "$MEILISEARCH_URL/indexes" \
  -H 'Content-Type: application/json' \
  --data-binary "{
    \"uid\": \"$INDEX_NAME\",
    \"primaryKey\": \"id\"
  }" | jq '.'

echo ""

# Configure searchable attributes
echo "Configuring searchable attributes..."
curl -s -X PUT "$MEILISEARCH_URL/indexes/$INDEX_NAME/settings/searchable-attributes" \
  -H 'Content-Type: application/json' \
  --data-binary '["uri", "content", "nature", "frontmatter"]' | jq '.'

echo ""

# Configure filterable attributes
echo "Configuring filterable attributes..."
curl -s -X PUT "$MEILISEARCH_URL/indexes/$INDEX_NAME/settings/filterable-attributes" \
  -H 'Content-Type: application/json' \
  --data-binary '["nature", "device_id", "size_bytes", "last_modified_at"]' | jq '.'

echo ""

# Configure sortable attributes
echo "Configuring sortable attributes..."
curl -s -X PUT "$MEILISEARCH_URL/indexes/$INDEX_NAME/settings/sortable-attributes" \
  -H 'Content-Type: application/json' \
  --data-binary '["last_modified_at", "size_bytes", "created_at"]' | jq '.'

echo ""

# Index documents
echo "Indexing documents..."
START_TIME=$(date +%s)

TASK_RESPONSE=$(curl -s -X POST "$MEILISEARCH_URL/indexes/$INDEX_NAME/documents" \
  -H 'Content-Type: application/json' \
  --data-binary "@$DATA_FILE")

TASK_UID=$(echo "$TASK_RESPONSE" | jq -r '.taskUid')

echo "$TASK_RESPONSE" | jq '.'
echo ""

# Wait for indexing to complete
if [ "$TASK_UID" != "null" ]; then
    echo "Waiting for indexing task $TASK_UID to complete..."
    while true; do
        TASK_STATUS=$(curl -s "$MEILISEARCH_URL/tasks/$TASK_UID" | jq -r '.status')
        if [ "$TASK_STATUS" == "succeeded" ]; then
            END_TIME=$(date +%s)
            DURATION=$((END_TIME - START_TIME))
            echo "✓ Indexing completed in ${DURATION}s"
            break
        elif [ "$TASK_STATUS" == "failed" ]; then
            echo "✗ Indexing failed"
            curl -s "$MEILISEARCH_URL/tasks/$TASK_UID" | jq '.'
            exit 1
        fi
        echo "  Status: $TASK_STATUS"
        sleep 1
    done
fi

# Get index stats
echo ""
echo "Index statistics:"
curl -s "$MEILISEARCH_URL/indexes/$INDEX_NAME/stats" | jq '.'
