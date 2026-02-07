# Meilisearch Integration Exploration

This directory contains scripts and documentation for exploring Meilisearch integration with surveilr.

## Quick Start

### Prerequisites

- Meilisearch installed (✓ v1.35.0 detected)
- An existing RSSD database
- `jq` for JSON processing (`brew install jq`)

### Step 1: Start Meilisearch Server

```bash
cd support/exploration/meilisearch
./start-meilisearch.sh
```

Keep this terminal open. Meilisearch will run on http://localhost:7700

### Step 2: Export Sample Data from RSSD

In a new terminal:

```bash
cd support/exploration/meilisearch

# Export 100 records (default)
./export-rssd-data.sh ../../resource-surveillance.sqlite.db

# Export more records for testing
./export-rssd-data.sh ../../resource-surveillance.sqlite.db sample-data.json 1000

# Export from a different RSSD
./export-rssd-data.sh /path/to/your/rssd.db
```

### Step 3: Index Data in Meilisearch

```bash
./index-data.sh sample-data.json
```

This will:
- Create the `surveilr_resources` index
- Configure searchable/filterable attributes
- Index all documents
- Show timing and statistics

### Step 4: Test Search

```bash
# Basic search
./test-search.sh "your search query"

# Test typo tolerance
./test-search.sh "surveilr"

# View all tests (basic, typo, facets, filters)
./test-search.sh "test"
```

## Manual Testing

You can also test directly via the Meilisearch API or dashboard:

**Dashboard:** http://localhost:7700

**API Examples:**

```bash
# Search
curl -X POST 'http://localhost:7700/indexes/surveilr_resources/search' \
  -H 'Content-Type: application/json' \
  --data-binary '{"q": "query", "limit": 10}'

# Get index stats
curl 'http://localhost:7700/indexes/surveilr_resources/stats'

# List all indexes
curl 'http://localhost:7700/indexes'
```

## Exploration Workflow

Follow the structured 4-hour exploration plan in `EXPLORATION_NOTES.md`:

1. **Hour 1:** Complete setup, indexing, and initial search tests
2. **Hour 2:** Analyze architecture options and data sync strategies
3. **Hour 3:** Design CLI interface and UX mockups
4. **Hour 4:** Evaluate technical feasibility and document trade-offs

Fill in all metrics and benchmarks in the notes document as you go.

## Files

- `start-meilisearch.sh` - Start Meilisearch server
- `export-rssd-data.sh` - Export RSSD data to JSON
- `index-data.sh` - Index JSON data in Meilisearch
- `test-search.sh` - Run search tests
- `EXPLORATION_NOTES.md` - Structured exploration document (fill this in!)
- `sample-data.json` - Exported RSSD data (generated)
- `data.ms/` - Meilisearch database directory (generated)

## Cleanup

```bash
# Stop Meilisearch (Ctrl+C in the server terminal)

# Remove Meilisearch data
rm -rf data.ms dumps snapshots

# Remove exported JSON
rm sample-data.json
```

## Next Steps

After completing the 4-hour exploration:

1. Review and finalize `EXPLORATION_NOTES.md`
2. Create demo/presentation materials
3. Discuss findings before implementing in Rust
4. If approved, begin Rust implementation starting with:
   - `meilisearch-sdk` crate integration
   - CLI command structure (`surveilr search-ux`)
   - Data sync logic
