#!/bin/bash
# Start Meilisearch server for exploration
# Server will run on http://localhost:7700

echo "Starting Meilisearch server..."
echo "Dashboard: http://localhost:7700"
echo "API: http://localhost:7700/indexes"
echo ""
echo "Press Ctrl+C to stop"

meilisearch \
  --http-addr 127.0.0.1:7700 \
  --db-path ./data.ms \
  --dump-dir ./dumps \
  --snapshot-dir ./snapshots \
  --env development
