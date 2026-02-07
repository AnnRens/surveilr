w# Meilisearch Integration Exploration

**Date Started:** 2026-02-07
**Time Budget:** 4 hours
**Goal:** Evaluate Meilisearch integration with surveilr for automatic full-text search UX

## Environment Setup

- **Meilisearch Version:** 1.35.0
- **Platform:** macOS (darwin)
- **Installation:** Homebrew

## Hour 1: Setup & Initial Testing (60 min)

### Installation & Startup ✓
- [ ] Start Meilisearch server (`./start-meilisearch.sh`)
- [ ] Verify dashboard access at http://localhost:7700
- [ ] Verify API health endpoint

### Data Export & Indexing
- [ ] Export sample data from RSSD (`./export-rssd-data.sh [path-to-rssd]`)
- [ ] Index data in Meilisearch (`./index-data.sh sample-data.json`)
- [ ] Record indexing performance metrics

**Metrics to Record:**
- Number of documents indexed: ___
- Indexing time: ___ seconds
- Index size on disk: ___ MB
- Memory usage: ___ MB

### Search Quality Testing
- [ ] Test basic keyword search (`./test-search.sh [query]`)
- [ ] Test typo tolerance (intentional misspellings)
- [ ] Test relevance ranking
- [ ] Test faceted search by `nature` field
- [ ] Test filtering by date/size

**Search Performance:**
- Average search response time: ___ ms
- Search with filters: ___ ms
- Faceted search: ___ ms

**Comparison with SQLite FTS5:**
```sql
-- Run this in RSSD for comparison
SELECT COUNT(*) FROM uniform_resource
WHERE content LIKE '%query%';
-- Time: ___ ms
```

---

## Hour 2: Architecture Design (60 min)

### Integration Approach Analysis

#### Option A: Embedded Sidecar
**Pros:**
- Automatic lifecycle management
- No user setup required
- Consistent experience

**Cons:**
- Larger binary distribution
- Increased resource usage
- Need to manage Meilisearch process

#### Option B: Standalone Service
**Pros:**
- Separation of concerns
- User controls resource allocation
- Can share across multiple RSSDs

**Cons:**
- Additional setup burden
- Requires documentation
- Service discovery complexity

#### Option C: Hybrid (Auto-start if detected)
**Pros:**
- Flexibility
- Works for both simple and advanced users

**Cons:**
- More complex implementation
- Potential version conflicts

**Recommended Approach:** ___

### Data Sync Strategy

#### Real-time Sync
- Hook into `surveilr ingest` operations
- Update Meilisearch during file system walks
- **Pros:** Always up-to-date
- **Cons:** Slower ingestion, coupling

#### Batch Sync
- Periodic sync via daemon/cron
- Incremental updates based on `created_at`
- **Pros:** Decoupled, efficient
- **Cons:** Search lag, complexity

#### On-demand Sync
- Sync when `surveilr search-ux` is invoked
- **Pros:** Simple, explicit
- **Cons:** Delay before search available

**Recommended Strategy:** ___

### RSSD Schema Mapping

**Fields to Index:**
- [ ] `uri` - Full path/URL
- [ ] `content` - File/email content (text extraction needed for blobs)
- [ ] `nature` - File type/classification
- [ ] `frontmatter` - Structured metadata
- [ ] `device_id` - For multi-device filtering
- [ ] Other: ___

**Filterable Attributes:**
- [ ] `nature`
- [ ] `device_id`
- [ ] `size_bytes`
- [ ] `last_modified_at`
- [ ] `created_at`

**Sortable Attributes:**
- [ ] `last_modified_at`
- [ ] `size_bytes`
- [ ] `created_at`

---

## Hour 3: API & UX Design (60 min)

### Command Interface Design

```bash
# Proposed CLI commands
surveilr search-ux                              # Start search UI + API (auto-sync)
surveilr search-ux --sync-only                  # Sync RSSD → Meilisearch, then exit
surveilr search-ux --port 8080                  # Custom port
surveilr search-ux --host 0.0.0.0               # Bind to all interfaces
surveilr search-ux --meilisearch-url <url>      # Use external Meilisearch instance
surveilr search-ux --no-ui                      # API only (no web interface)
surveilr search-ux --index-name <name>          # Custom index name
surveilr search-ux --incremental                # Only sync new/changed resources
```

### Web UI Options

**Option 1: Meilisearch InstantSearch UI**
- Use official React/Vue/vanilla JS components
- Quick to implement
- Modern, polished interface

**Option 2: Custom SQLPage UI**
- Consistent with existing surveilr web-ui
- SQL-based, no JavaScript needed
- More control over styling

**Option 3: Hybrid**
- SQLPage for navigation/integration
- Meilisearch components embedded for search

**Recommended:** ___

### REST API Endpoints

```
GET  /api/search?q=query&filter=nature:file&limit=20
GET  /api/search/facets
GET  /api/search/stats
POST /api/sync                    # Trigger manual sync
GET  /api/sync/status            # Get sync status
```

### Multi-RSSD Support

**Scenarios:**
1. Single RSSD per index (simple)
2. Multiple RSSDs in one index (federated search)
3. Multiple indexes, one per RSSD (isolated)

**Approach:** ___

---

## Hour 4: Technical Feasibility & Trade-offs (60 min)

### Dependencies

**Rust Crates:**
- `meilisearch-sdk = "0.27"` - Official Rust client
- Size impact: ___ KB

**Binary Distribution:**
- Meilisearch binary size: ~90MB
- Should we bundle? ___
- Alternative: Download on first use? ___

### Resource Requirements

**Memory:**
- Meilisearch baseline: ~100MB
- Per 10k documents: ~___ MB
- RSSD with 100k files: estimated ___ MB total

**Disk:**
- Index size vs source data: ~___% ratio
- 1GB RSSD → ~___ MB Meilisearch index

**CPU:**
- Indexing: ___ cores utilized
- Search: Negligible

### Feature Comparison Matrix

| Feature | SQLite FTS5 | Meilisearch | Winner |
|---------|-------------|-------------|--------|
| Setup complexity | None (built-in) | Service required | SQLite |
| Indexing speed | ___ docs/sec | ___ docs/sec | ___ |
| Search speed (simple) | ___ ms | ___ ms | ___ |
| Search speed (complex) | ___ ms | ___ ms | ___ |
| Typo tolerance | No | Yes | Meilisearch |
| Faceted search | Manual SQL | Built-in | Meilisearch |
| Relevance ranking | Basic | Advanced | Meilisearch |
| Multi-language | Limited | Excellent | Meilisearch |
| Highlighting | Manual | Built-in | Meilisearch |
| Filtering | SQL WHERE | DSL | ___ |
| Memory usage | Minimal | Moderate | SQLite |
| Cross-platform | Built-in | Binary required | SQLite |

### Challenges & Solutions

**Challenge 1: Binary Content Handling**
- Problem: `uniform_resource.content` contains blobs (PDFs, images, etc.)
- Solution options:
  - [ ] Extract text during sync (using existing surveilr transformers)
  - [ ] Index only text-based resources
  - [ ] Use Meilisearch document pre-processing
  - Chosen: ___

**Challenge 2: Keeping Index in Sync**
- Problem: RSSD changes during normal operations
- Solution options:
  - [ ] SQLite triggers → webhook → Meilisearch
  - [ ] Periodic background sync daemon
  - [ ] Manual sync before search
  - [ ] Event-driven sync via surveilr hooks
  - Chosen: ___

**Challenge 3: Multi-device/Multi-RSSD**
- Problem: Users may have multiple RSSDs (per-device or merged)
- Solution: ___

**Challenge 4: Meilisearch Lifecycle Management**
- Problem: Start/stop/upgrade Meilisearch service
- Solution options:
  - [ ] User manages manually
  - [ ] surveilr manages as subprocess
  - [ ] systemd/launchd integration
  - Chosen: ___

### Open Questions

1. Should Meilisearch be required or optional enhancement?
2. How to handle Meilisearch version compatibility?
3. Should we support hybrid vector + keyword search?
4. What's the migration path from SQLite FTS5?
5. How to handle authentication/API keys?
6. Other: ___

---

## Benchmarks & Metrics

### Indexing Performance

| Document Count | Indexing Time | Throughput | Index Size |
|----------------|---------------|------------|------------|
| 100            | ___ sec       | ___ docs/s | ___ MB     |
| 1,000          | ___ sec       | ___ docs/s | ___ MB     |
| 10,000         | ___ sec       | ___ docs/s | ___ MB     |

### Search Performance

| Query Type | Response Time | Results |
|------------|---------------|---------|
| Simple keyword | ___ ms | ___ |
| Multi-term | ___ ms | ___ |
| With filters | ___ ms | ___ |
| Faceted | ___ ms | ___ |
| Typo tolerance | ___ ms | ___ |

---

## Recommendations

### Should We Proceed?

**Yes, if:**
- [ ] Performance gains are significant (>2x faster)
- [ ] Search quality is noticeably better
- [ ] Deployment complexity is acceptable
- [ ] User demand for advanced search exists

**No, if:**
- [ ] SQLite FTS5 is sufficient for most use cases
- [ ] Deployment burden outweighs benefits
- [ ] Resource requirements are too high

### MVP Scope (if proceeding)

**Phase 1: Basic Integration**
- [ ] `surveilr search-ux --sync` command
- [ ] Simple web UI (can be Meilisearch default UI)
- [ ] Index `uri`, `content`, `nature` fields
- [ ] Support single RSSD only

**Phase 2: Enhanced Features**
- [ ] Auto-sync on ingest
- [ ] Custom SQLPage-based UI
- [ ] Multi-RSSD support
- [ ] Advanced filtering/facets

**Phase 3: Advanced**
- [ ] Hybrid semantic search
- [ ] Real-time sync
- [ ] Distributed search

### Next Steps

1. **Complete this 4-hour exploration** and fill in all metrics above
2. **Create demo** showing:
   - Sample RSSD indexed in Meilisearch
   - 3-5 example search queries demonstrating capabilities
   - Performance comparison with SQLite FTS5
3. **Prepare presentation** with:
   - Architecture decision recommendations
   - UX mockups/wireframes
   - Implementation estimate (avoid time estimates per instructions)
4. **Discuss with stakeholders** before writing Rust code

---

## Notes & Observations

_Use this section for freeform notes during exploration_

### Findings:

### Surprises:

### Concerns:

### Ideas:
