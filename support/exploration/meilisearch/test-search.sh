#!/bin/bash
# Test search queries against Meilisearch index

MEILISEARCH_URL="${MEILISEARCH_URL:-http://127.0.0.1:7700}"
INDEX_NAME="${INDEX_NAME:-surveilr_resources}"
QUERY="${1:-test}"

echo "Testing search in index '$INDEX_NAME'"
echo "Query: '$QUERY'"
echo ""

# Basic search
echo "=== Basic Search ==="
curl -s -X POST "$MEILISEARCH_URL/indexes/$INDEX_NAME/search" \
  -H 'Content-Type: application/json' \
  --data-binary "{
    \"q\": \"$QUERY\",
    \"limit\": 10
  }" | jq '{
    hits: .hits | length,
    processingTimeMs: .processingTimeMs,
    results: .hits[0:3] | map({id, uri, nature})
  }'

echo ""
echo "=== Search with Typo Tolerance ==="
# Test typo tolerance (intentional typo)
curl -s -X POST "$MEILISEARCH_URL/indexes/$INDEX_NAME/search" \
  -H 'Content-Type: application/json' \
  --data-binary "{
    \"q\": \"${QUERY}x\",
    \"limit\": 5
  }" | jq '{
    query: .query,
    hits: .hits | length,
    processingTimeMs: .processingTimeMs
  }'

echo ""
echo "=== Faceted Search by Nature ==="
# Faceted search
curl -s -X POST "$MEILISEARCH_URL/indexes/$INDEX_NAME/search" \
  -H 'Content-Type: application/json' \
  --data-binary '{
    "q": "*",
    "facets": ["nature"],
    "limit": 1
  }' | jq '{
    totalHits: .estimatedTotalHits,
    facetDistribution: .facetDistribution
  }'

echo ""
echo "=== Filter by Nature ==="
# Filtered search
curl -s -X POST "$MEILISEARCH_URL/indexes/$INDEX_NAME/search" \
  -H 'Content-Type: application/json' \
  --data-binary '{
    "q": "*",
    "filter": "nature = \"file\"",
    "limit": 5
  }' | jq '{
    hits: .hits | length,
    results: .hits[0:3] | map({uri, nature})
  }'
