<p align="center">
  <img src="support/surveilr-logo-with-text-264x66px.png" width="264" height="66"/>
</p>

# Turn Anything Into a Queryable SQLite Database

**surveilr** is a local-first universal SQL layer that ingests operational data and outputs standard SQLite databases.

Turn your files, emails, and APIs into queryable databases you own—forever.

- 📂 **File system indexing** — Any directory becomes queryable metadata with content transformation (CSV→SQL tables, HTML→JSON)
- 📧 **Email ingestion** — IMAP to SQLite (Gmail, Outlook, any IMAP server)
- 🔌 **API extraction** — 600+ Singer taps (GitHub, Jira, Salesforce, Stripe, databases)
- 🔍 **Standard SQL** — No custom DSL, just SQLite you can query with any tool
- 🏠 **Local-first** — Everything runs on your machine, offline-capable
- 🔒 **You own the data** — Portable `.db` files you control forever

The SQLite databases `surveilr` creates are called _Resource Surveillance State Databases_ (**RSSD**). Once generated, they're standard SQLite files—independent of surveilr and usable by any SQLite tool, service, or application forever.

**Learn more:** [surveilr.com](https://surveilr.com/) | [Documentation](https://surveilr.com/docs) | [GitHub](https://github.com/surveilr/packages)

![Architecture](support/docs/architecture.drawio.svg)

## Quick Start

Install surveilr and immediately query your filesystem:

```bash
# Install (macOS/Linux)
brew tap surveilr/tap && brew install surveilr

# Create a database and scan your Documents folder
surveilr admin init -d my-data.db
surveilr ingest files -r ~/Documents -d my-data.db

# Query it
surveilr shell -d my-data.db
```

```sql
-- Find all PDFs modified in the last 30 days
SELECT file_path, size_bytes, last_modified
FROM uniform_resource u
JOIN ur_ingest_session_fs_path_entry e
  ON u.uniform_resource_id = e.uniform_resource_id
WHERE e.file_extn = 'pdf'
  AND u.last_modified_at > datetime('now', '-30 days');
```

Your filesystem is now a queryable database you own forever.

## Why surveilr?

Most operational data ends up in one of three dead ends:
1. **SaaS dashboards** you can't query your way
2. **One-off scripts** that become unmaintainable
3. **CSV exports** that lose context over time

surveilr gives you a different option: **permanent, queryable SQLite databases**.

### The SQLite Advantage

surveilr doesn't invent a new database format. It uses **SQLite**—the world's most deployed database.

- **Inspectable** — Open any `.db` file with DB Browser, VS Code, or `sqlite3`
- **Durable** — SQLite files last decades
- **Interoperable** — Works with Datasette, DuckDB, pandas, Observable, Grafana
- **Portable** — One file, zero dependencies
- **Permanent** — Your data doesn't disappear when a vendor shuts down

Years from now, you'll still be able to open that `.db` file with any SQLite client and run new queries you haven't thought of yet.

### Local-First. No Cloud. You Own It.

- ✅ **All data stays on your machine** — No upload, no sync, no cloud dependency
- ✅ **Works completely offline** — Internet not required
- ✅ **Inspectable** — Open the `.db` file with any SQLite client
- ✅ **Portable** — Copy the file, query it anywhere
- ✅ **No vendor lock-in** — Standard SQLite format, not proprietary
- ✅ **Privacy-first** — Your data never leaves your control

### High-Performance Analytics with DuckDB

surveilr supports **hybrid orchestration** using DuckDB for high-performance analytical workloads while maintaining SQLite for reliable storage. This provides the best of both worlds: SQLite's reliability and DuckDB's columnar processing power.

```bash
# Standard SQLite orchestration (default)
surveilr shell script.sql

# High-performance DuckDB orchestration for analytics
surveilr shell --engine duckdb script.sql
```

Use DuckDB orchestration for:
- Large dataset analytics (multi-GB data processing)
- Complex analytical queries (aggregations, window functions)
- Performance-critical workflows
- OLAP workloads requiring fast query execution

See [DuckDB Orchestration](#duckdb-orchestration-high-performance-analytics) for details.

## Installation

### macOS / Linux (Recommended)

```bash
brew tap surveilr/tap && brew install surveilr
```

### Alternative Installation Methods

```bash
# Using curl
curl -sL https://raw.githubusercontent.com/opsfolio/releases.opsfolio.com/main/surveilr/install.sh | sh

# Custom install path
SURVEILR_HOME="$HOME/bin" curl -sL https://raw.githubusercontent.com/opsfolio/releases.opsfolio.com/main/surveilr/install.sh | sh

# Using eget
eget opsfolio/releases.opsfolio.com --asset tar.gz
```

### Verify Installation

```bash
surveilr --version                      # version information
surveilr doctor                          # check environment
surveilr --help                         # get CLI help (pay special attention to ENV var names)
surveilr --completions fish | source    # setup shell completions to reduce typing
```

For other platforms and detailed installation instructions, see the [installation guide](https://surveilr.com/docs/installation).

See [CLI Help](support/docs/CLI-help.md) for summary of what `surveilr --help`
provides. Though [CLI Help](support/docs/CLI-help.md) is a good reference, it's
best to depend on `surveilr --help` and `surveilr <command> --help` because it
will be more accurate for the latest version.

## Exit Codes

`surveilr` uses standardized exit codes to make it easy for AI agents and scripts to determine what went wrong and how to recover. Instead of parsing error messages, agents can check the exit code to understand the failure type.

```bash
$ surveilr ingest files -r /nonexistent
$ echo $?  # Check exit code
3  # Resource not found
```

### Exit Code Reference

| Code | Meaning | Example Scenarios |
|------|---------|-------------------|
| `0` | Success | Command completed without errors |
| `1` | General error | Unclassified error condition |
| `2` | Invalid arguments or command usage | Missing required argument, invalid flag combination |
| `3` | Resource not found | File doesn't exist, database not found, path invalid |
| `4` | Permission denied | Cannot read file, cannot write to directory |
| `5` | Database operation failed | SQL error, connection failed, schema mismatch |
| `6` | Network operation failed | HTTP request failed, connection timeout |
| `64` | Configuration error | Invalid config file, missing required configuration |
| `65` | Data format error | Invalid JSON, malformed CSV, unparseable data |
| `66` | I/O error | Read failure, write failure, disk full |
| `78` | Invalid state or precondition not met | Database not initialized, service not running |

### Agent-Friendly Design

These standardized exit codes make `surveilr` particularly useful for:
- **Automation scripts** that need to handle errors programmatically
- **AI agents** that can determine next steps based on failure type
- **CI/CD pipelines** that need clear success/failure signals
- **Monitoring systems** that track command execution health

Example handling in a script:
```bash
if ! surveilr ingest files -r /data; then
    exit_code=$?
    case $exit_code in
        3) echo "Path not found - creating directory"; mkdir -p /data ;;
        4) echo "Permission denied - checking permissions"; ls -la /data ;;
        5) echo "Database error - checking database integrity" ;;
        *) echo "Unknown error occurred" ;;
    esac
fi
```

## osquery Integration (osqueryctl)

`surveilr` includes built-in osquery integration for endpoint monitoring and security analysis. The `osqueryctl` command provides a streamlined way to configure and run osquery with surveilr's TLS-based server integration.

### Prerequisites

First, install osquery on your system:

```bash
# macOS
$ brew install --cask osquery

# Ubuntu/Debian  
$ sudo apt install osquery

# Windows
$ choco install osquery
```

### Quick Start

The `osqueryctl` command handles certificate download, configuration generation, and daemon startup in a single operation:

```bash
# Configure and start osquery with surveilr integration
$ surveilr osqueryctl --uri https://your-surveilr-server.com

# Setup configuration only (no daemon start)
$ surveilr osqueryctl --uri https://your-surveilr-server.com --setup-only

# With authentication
$ surveilr osqueryctl --uri https://server.com --username user --password pass
```

### What osqueryctl Does

1. **Downloads certificates** from `<server>/asset/enroll/cert-prime.pem`
2. **Downloads enrollment secrets** from `<server>/asset/enroll/secret-prime`  
3. **Generates osquery configuration** file with TLS endpoints
4. **Starts osquery daemon** with surveilr-specific configuration

### Configuration Files

The command creates configuration files in `~/.surveilr/osquery/`:

- `cert-prime.pem` - TLS certificate for secure communication
- `enroll-secret.txt` - Enrollment secret for authentication
- `osquery.flags` - Complete osquery configuration with TLS endpoints

### Manual osquery Control

After running `osqueryctl --setup-only`, you can manually control osquery:

```bash
# Start osquery with generated configuration
$ osqueryd --flagfile=~/.surveilr/osquery/osquery.flags

# Check osquery status
$ pgrep osqueryd  # Unix/Linux/macOS
$ tasklist | findstr osqueryd  # Windows

# Stop osquery
$ pkill osqueryd  # Unix/Linux/macOS  
$ taskkill /IM osqueryd.exe /F  # Windows
```

### Migration from surveilrctl

If you were previously using the standalone `surveilrctl` tool, the functionality is now integrated:

```bash
# Old surveilrctl approach
$ surveilrctl setup --uri https://server.com
$ surveilrctl start

# New integrated approach  
$ surveilr osqueryctl --uri https://server.com
```

### Preview File Ingestion (Dry Run)

Before ingesting files into your RSSD, preview what will be captured using `--dry-run`:

```bash
# Show stats for current working directory
surveilr ingest files --dry-run

# Test specific directories
surveilr ingest files --dry-run -r /path/to/docs -r /path/to/data
```

This shows file counts, total size, and other statistics without creating a database.

## File System Ingestion

surveilr walks directories and captures file metadata into SQLite. Beyond basic file indexing, it can **transform structured content** from CSV, HTML, Markdown, and XML files into queryable formats.

Unless you set the `SURVEILR_STATEDB_FS_PATH` env var, the default _Resource
Surveillance State Database_ ("RSSD") will be `resource-surveillance.sqlite.db`.

If you have many surveillance state SQLite databases and you want to query them
as one database instead of individual `RSSD`s, you should use a pattern like
this so they can be easily merged using `surveilr admin merge-sql`. Add any
kind of _identifying_ or _differentiating_ field(s) like `$(hostname)` into the
`RSSD` filename.

```bash
export SURVEILR_STATEDB_FS_PATH="resource-surveillance-$(hostname).sqlite.db"
```

### Device Identification in Docker and Multi-Environment Deployments

By default, `surveilr` identifies each device by its hostname. In containerized environments
(Docker, Kubernetes), this can cause duplicate entries when containers are recreated because
each new container gets a different hostname, leading to a new device ID.

To ensure consistent device identification across container rebuilds or when moving RSSDs
between environments, set the `SURVEILR_DEVICE_NAME` environment variable:

```bash
# Local environment
$ export SURVEILR_DEVICE_NAME="production-server"
$ surveilr ingest files -r /data
```

**When to use SURVEILR_DEVICE_NAME:**
- Docker/container deployments where containers are frequently recreated
- Production environments where consistent device identity is required
- When sharing RSSD files across different machines
- CI/CD pipelines where the same logical environment runs on different hosts

**Benefits:**
- Prevents duplicate resource entries after container rebuilds
- Maintains consistent device tracking across deployments
- Enables proper resource deduplication based on content

### Basic File Ingestion

```bash
# Get help
surveilr ingest files --help

# Scan current working directory
surveilr ingest files

# Scan specific directories
surveilr ingest files -r ~/Documents -r ~/Projects

# Show statistics after ingestion
surveilr ingest files --stats

# Specify a custom database file
surveilr ingest files -r ~/Documents -d my-files.db
```

Each ingestion creates a new **session** with a timestamp. Run multiple times to track file changes over time—surveilr uses content-based deduplication (SHA-256 hashes) so unchanged files are automatically deduplicated.

### File Watching Daemon Mode

`surveilr` includes a powerful file watching daemon that automatically ingests files as they are created or modified. This enables real-time surveillance of file system changes.

```bash
# Basic file watching - monitors current directory
$ surveilr ingest files --watch

# Watch specific directories
$ surveilr ingest files --root-fs-path /path/to/watch --watch

# Advanced file watching with filters
$ surveilr ingest files --root-fs-path /documents --watch \
  --watch-include "*.pdf,*.docx,*.md" \
  --watch-ignore "*.tmp,*.log" \
  --watch-debounce 2 \
  --watch-concurrency 4
```

**File Watching Features:**
- **Real-time ingestion**: Files are automatically ingested when created/modified
- **Initial scan**: Existing files are ingested when the daemon starts
- **Pattern filtering**: Include/ignore specific file types using glob patterns
- **Debouncing**: Prevents rapid-fire ingestion during file editing (configurable delay)
- **Concurrency control**: Limits number of simultaneous ingestion operations
- **Cross-platform**: Works on Windows, macOS, and Linux

The file watching daemon runs until interrupted with Ctrl+C, continuously monitoring for changes and maintaining an up-to-date RSSD.

## OCR (Optical Character Recognition) for Documents and Images

`surveilr` includes built-in OCR capabilities powered by [Tesseract](https://github.com/tesseract-ocr/tesseract) to automatically extract text from scanned PDFs and images during ingestion. This enables full-text search and analysis of documents that don't have embedded text layers.

### Supported File Types

- **Scanned PDFs**: PDFs without embedded text layers (automatically detected)
- **Images**: JPG, JPEG, PNG, TIFF, TIF files

### Prerequisites

Before using OCR features, download the required Tesseract language models:

```bash
# Download English language models (required for OCR)
$ ./scripts/download-tessdata.sh
```

This downloads the trained data files (~15MB) to `support/tessdata/`:
- `eng.traineddata` - English language model
- `osd.traineddata` - Orientation and script detection

### How It Works

OCR processing happens automatically during file ingestion:

1. **Automatic Detection**: Surveilr checks if PDFs have embedded text (by sampling the first 3 pages)
2. **OCR Processing**: Files with less than 50 characters are processed through Tesseract OCR
3. **Text Extraction**: Extracted text is stored in the `uniform_resource_transform` table as markdown
4. **Metadata Preservation**: Original files remain in `uniform_resource` with full metadata

### Basic Usage

```bash
# Ingest files with automatic OCR processing
$ surveilr ingest files -r /path/to/documents

# Check OCR results in the database
$ sqlite3 resource-surveillance.sqlite.db \
  "SELECT uri, LENGTH(content) as text_length
   FROM uniform_resource_transform
   WHERE nature = 'md'
   ORDER BY created_at DESC
   LIMIT 10"
```

### OCR Performance

- **Speed**: Depends on document complexity and image resolution
- **Accuracy**: Best with clear, high-contrast text
- **Cache**: OCR results are cached in `.kreuzberg/` to avoid reprocessing
- **Threading**: OCR runs on separate OS threads to avoid blocking the main runtime

### Troubleshooting

**OCR not working?**
1. Ensure tessdata files are downloaded: `ls support/tessdata/`
2. Check file permissions on the tessdata directory

**Poor OCR accuracy?**
- Use higher resolution images (300 DPI recommended)
- Ensure images have good contrast
- Avoid skewed or rotated text
- Consider pre-processing images with tools like ImageMagick

**Memory issues?**
- OCR processes large files one at a time
- The `.kreuzberg/` cache directory can be safely deleted to free up space
- Consider processing files in smaller batches

### Advanced Configuration

OCR behavior can be customized through the database resource pattern rules. See `uniform_resource_transform` documentation for details on transformation pipelines.

## API Data Ingestion with Singer Taps

`surveilr` ingests data from APIs using [Singer taps](https://hub.meltano.com/)—Python scripts that follow the Singer protocol. There are **600+ pre-built Singer taps** for sources like GitHub, GitLab, Jira, Salesforce, Stripe, databases, and more.

### How It Works

1. **Create a capturable executable** — A script with the naming pattern `<name>.surveilr[singer].<ext>`
2. **Run the tap** — surveilr executes the script and captures Singer JSONL output
3. **Transform to SQL** — Use `orchestrate adapt-singer` to create queryable views

### Example: GitHub API to SQL

```bash
# 1. Create github.surveilr[singer].py (see example below)
chmod +x github.surveilr[singer].py

# 2. Set environment variables
export GITHUB_ACCESS_TOKEN="ghp_yourtoken"
export GITHUB_REPOSITORY="microsoft/vscode"

# 3. Initialize database and ingest
surveilr admin init -d project.db
surveilr ingest files -r ./github.surveilr[singer].py -d project.db

# 4. Transform to SQL views
surveilr orchestrate adapt-singer -d project.db --stream-prefix github_

# 5. Query your data
surveilr shell -d project.db
```

```sql
-- Query GitHub commits from the last 7 days
SELECT commit_sha, author, message, timestamp
FROM github_commits
WHERE timestamp > datetime('now', '-7 days')
ORDER BY timestamp DESC;
```

### Example Capturable Executable

```python
#!/usr/bin/env python3
# github.surveilr[singer].py
import subprocess
import os
import json

config = {
    "access_token": os.getenv("GITHUB_ACCESS_TOKEN"),
    "repository": os.getenv("GITHUB_REPOSITORY"),
    "start_date": os.getenv("GITHUB_START_DATE", "2024-01-01T00:00:00Z")
}

subprocess.run([
    "tap-github",
    "--config", "-"
], input=json.dumps(config), text=True)
```

**Singer Tap Features:**
- **600+ pre-built taps** — GitHub, Jira, Salesforce, Stripe, MySQL, PostgreSQL, and more
- **Automatic table creation** — Views are created from Singer `SCHEMA` messages
- **Incremental syncs** — Singer STATE messages enable bookmark-based updates
- **Standard SQL output** — Each stream becomes a queryable view like `github_commits`

Visit the [Singer Hub](https://hub.meltano.com/) to find taps for your data sources. For detailed examples, see the [API ingestion guide](https://surveilr.com/docs/guides/api-ingestion).

## Creating `RSSD`s by executing shell tasks

The `surveilr ingest tasks` commands accepts one or more lines of Deno Task
Shell commands / tasks through STDIN, executes them one by one, and inserts each
output as JSON into `uniform_resource`.

Each line in STDIN can be one of the following:

- **Simple text**. A line of text that is not in `JSONL` format will be treated
  as an "anonymous" (unidentified) command string, executed with the assumption
  that the command output is in JSON, and stored in `uniform_resource`.
- **JSONL**. A line of text that is in `JSONL` format will be treated as an JSON
  object of the type `{ key: string, nature?: string }`, parsed, the value of
  `key` is executed, and stored in `uniform_resource` using `key` is the
  identifier with an optional `nature`. If `nature` is not supplied, the output
  of the command is assumed to be JSON.

Examples:

```bash
# single command without identifier or nature, surveilr expects JSON
$ echo "osqueryi \"select * from users\" --json" | surveilr ingest tasks

# single command with identifier and nature
$ echo "{ \"my-osquery-test\": \"osqueryi 'select * from users'\", \"nature\": \"txt\" }" | surveilr ingest tasks

# multiple commands whether each line can be a JSONL formatted object;
# the following runs Deno to grab a locak package.json file, extract all scripts
# starting with `surveilr-` and sends them to surveilr to execute and store.
$ deno eval "Deno.readTextFile('package.json').then(text => { \
      const data = JSON.parse(text);                          \
      console.log(                                            \
        Object.entries(data.scripts ?? {})                    \
          .filter(([k]) => k.startsWith('surveilr-'))         \
          .map(([k, v]) => ({ [k]: v }))                      \
          .map((line) => JSON.stringify(line)).join('\n'),    \
      )                                                       \
    }).catch((err) => console.error(err));"                   \
  | surveilr ingest tasks

# multiple commands whether each line can be a JSONL formatted object;
# the following runs Deno to grab a remote deno.jsonc file, extract all tasks
# starting with `surveilr-` and sends them to surveilr to execute and store.
$ deno eval "fetch(                                                                  \
      'https://raw.githubusercontent.com/netspective-labs/sql-aide/main/deno.jsonc', \
    ).then((res) => res.json()).then((data) =>                                       \
      console.log(                                                                   \
        Object.entries(data.tasks ?? {})                                             \
          .filter(([k]) => k.startsWith('surveilr-'))                                \
          .map(([k, v]) => ({ [k]: v }))                                             \
          .map((line) => JSON.stringify(line)).join('\n'),                           \
      )                                                                              \
    ).catch((err) => console.error(err));"                                           \
  | surveilr ingest tasks
```

### Testing shell tasks

If you want to test the output of shell tasks without persisting with
`ingest tasks`:

```bash
$ surveilr capturable-exec test task --help
$ surveilr capturable-exec test task -t 'osqueryi "select * from users" --json'
$ surveilr capturable-exec test task -t 'osqueryi "select * from users"'
$ surveilr capturable-exec test task -t '{ "osquery result as plain text": "osqueryi \"SELECT * from users\" --json" }'
$ surveilr capturable-exec test task -t '{ "osquery result as plain text": "osqueryi \"SELECT * from users\"", "nature": "text/plain" }'

$ echo 'osqueryi "select * from users" --json' | surveilr capturable-exec test task --stdin
$ echo '{ "osquery result as plain text": "osqueryi \"SELECT * from users\"", "nature": "text/plain" }' | surveilr capturable-exec test task --stdin
$ cat support/test-fixtures/synthetic-tasks-via-stdin | surveilr capturable-exec test task --stdin
```

See examples
[in this test fixture](support/test-fixtures/synthetic-tasks-via-stdin).

## DuckDB Orchestration (High-Performance Analytics)

`surveilr` supports **hybrid orchestration** using DuckDB for high-performance analytical workloads while maintaining SQLite for reliable storage. This architecture provides the best of both worlds: SQLite's reliability for data storage and DuckDB's columnar processing power for complex analytics.

### When to Use DuckDB Orchestration

- **Large dataset analytics** (multi-GB data processing)
- **Complex analytical queries** (aggregations, window functions, joins)
- **Performance-critical workflows** (DRH EDGE, clinical data analysis)
- **OLAP workloads** requiring fast query execution

### Basic Usage

```bash
# Standard SQLite orchestration (default)
surveilr shell script.sql
surveilr orchestrate transform-csv

# High-performance DuckDB orchestration
surveilr shell --engine duckdb script.sql
surveilr orchestrate --engine duckdb transform-csv

# Performance optimized (skip orchestration logging)
surveilr shell --engine duckdb --no-observability script.sql
```

### DRH EDGE Performance Optimization

For DRH EDGE clinical data workflows experiencing slow execution times:

```bash
# Before (slow - 30+ minutes)
surveilr shell ./dataset-specific-package/anderson.sql.ts

# After (fast - DuckDB analytics)
surveilr shell --engine duckdb ./dataset-specific-package/anderson.sql.ts
surveilr shell --engine duckdb --no-observability ./dataset-specific-package/anderson.sql.ts

# Complete DRH EDGE workflow
surveilr ingest files -r ctr-study-files/ --tenant-id CTR001 --tenant-name "CTR001"
surveilr orchestrate transform-csv
surveilr shell --engine duckdb ./dataset-specific-package/anderson.sql.ts
```

### How It Works

1. **DuckDB Engine**: Creates an in-memory DuckDB instance for analytics
2. **SQLite Attachment**: Automatically attaches your SQLite RSSD database
3. **Hybrid Processing**: Stores data in SQLite, processes with DuckDB
4. **Transparent Usage**: Same SQL interface, dramatically improved performance

## Merging multiple `RSSD`s into one using `surveilr` (`admin merge`)

> **⚠️ Important: Always backup your databases before merging**

Merging multiple _Resource Surveillance State SQLite Databases_ into one using
`surveilr` _without_ running external `sqlite3`:

```bash
$ surveilr admin merge --help                  # explain the `admin merge` subcommand
$ surveilr admin merge                         # execute merge SQL for all files in the current path
$ surveilr admin merge --candidates "**/*.db"  # execute merge SQL for specific globs in the current path
```

The `surveilr admin merge` above prepares the SQL to merge multiple databases
into one and executes it automatically creating
`resource-surveillance-aggregated.sqlite.db` (you can override the name using
`-d`).

Generating SQL to merge multiple _Resource Surveillance State SQLite Databases_
into one, inspecting it, and then executing _using_ `sqlite3`:

```bash
$ surveilr admin merge --sql-only
$ surveilr admin merge --candidates "**/*.db" --sql-only
$ surveilr admin merge --candidates "**/*.db" -i "x*.db" --sql-only # -i ignores certain candidates
$ surveilr admin merge --sql-only > merge.sql
```

### Merging multiple `RSSD`s into one using `sqlite3` (`admin merge --sql-only`)

Because merging multiple database can sometimes fail due to unforseen data
issues, you can use `sqlite3` to merge multiple databases using
`surveilr`-generated SQL after inspecting it. Here's how:

```bash
$ surveilr admin init -d target.sqlite.db -r \
  && surveilr admin merge -d target.sqlite.db --sql-only \
   | sqlite3 target.sqlite.db
```

The CLI multi-command pipe above does three things:

1. `surveilr admin init` initializes an empty `target.sqlite.db` (`-r` removes
   it if it exists)
2. `surveilr admin merge --sql-only` generates the merge SQL for all databases
   except `target.sqlite.db`; to inspect the SQL you can save it to a file
   `surveilr admin merge -d target.sqlite.db --sql-only > merge.sql`.
3. `sqlite3` pipe at the end just executes the generated SQL using SQLite 3
   shell and produces merged `target.sqlite.db`

Once `target.sqlite.db` is created after step 3, none of the original
device-specific `RSSD`s are required and `target.sqlite.db` is independent of
`surveilr` as well.

## Files as Resources vs. Capturable Executables as Resources

When `ingest` command runs, it's main job is to find files and store them in
`uniform_resource` table as records. If the content of a file is already stored
in the file system this works well. However, sometimes we need to generate the
content of a file (or group of files) and store the output of the generated
files. That's where the idea of _Capturable Executables_ (`CEs`) comes in.

CEs allow you to pass in arguments or behaviors to the `ingest` command that
allows certain patterns of files to be executed in a safe shell, and their
STDOUT and STDERR captured and stored in `uniform_resource`. These scripts are
referred to as _capturable executables_ or `CE`s and are influenced through
_Processing Instructions_ (`PI`s) in file names.

For example, if we want `ingest`, as it encounters a `abc.surveilr.sh` file to
execute it, we can pass in `--capture_exec "surverilr[json]"` and it will
execute the script, treat the output as JSON, and store it in
`uniform_resource`. `surverilr[json]` becomes what is known as a `CE` Resource
Surveillance _Processing Instruction_ (`PI`) and the pattern is arbitrary so
long as the _nature_ is a named Rust reg ex capture group liked
`surveilr\[(?P<nature>[^]]*)\]` (focus on `nature`, you can test this regular
expressions at https://regex101.com/r/sVroiN/1).

This _Capturable Executables_ functionality is available:

- Calls an executable without any parameters and assumes the output is whatever
  is in `[xyz]` PI as the `uniform_resource` _nature_.
- If the filename is something like `myfile.surveilr-SQL.sh` it means that the
  output of the command will be treated as batch SQL and executed on the target
  SQLite database in the same transaction as the primary database. If we pass in
  everything through STDIN (see below), `INSERT INTO` should be easy.
- Need to capture status code from the executable and STDERR from subprocess and
  pass it back so it can be stored in
  `walk_session_path_fs_entry`.`captured_executable` JSON column along with
  `args` and `stdin`.
- Pass in the device, behavior, and other context information through CLI
  parameters or STDIN to the shell script. The input (STDIN) should look like
  this and contain a reasonably complete context so that executables know how to
  generate their output:

```json
{
  "surveilr-ingest": {
    "args": {
      "state_db_fs_path": "./e2e-test-state.sqlite.db"
    },
    "behavior": {
      "capturable_executables": [
        "surveilr\\[(?P<nature>[^\\]]*)\\]"
      ],
      "compute_digests": [".*"],
      "ignore_regexs": [
        "/(\\.git|node_modules)/"
      ],
      "ingest_content": [
        "\\.(md|mdx|html|json|jsonc|toml|yaml)$",
        "surveilr\\[(?P<nature>[^\\]]*)\\]"
      ],
      "root_paths": ["./support/test-fixtures"]
    },
    "device": { "device_id": "01HFHZGEZC763PWRBV2WKXBJH0" },
    "env": {
      "current_dir": "/home/snshah/workspaces/github.com/opsfolio/resource-surveillance"
    },
    "session": {
      "entry": {
        "path": "/home/snshah/workspaces/github.com/opsfolio/resource-surveillance/support/test-fixtures/echo-stdin.surveilr[json].sh"
      },
      "walk-path-id": "01HFHZGEZEDTW29BWWSEDE46WH",
      "walk-session-id": "01HFHZGEZD31S0V1EYBW4TT530"
    }
  }
}
```

### Testing Capturable Executables

Try to keep CEs individually testable as independent scripts. You can validate
capturable executables by using `surveilr capturable-exec` subcommands.

```bash
$ surveilr capturable-exec ls --help                    # see all the options (arguments are same as `ingest`)
$ surveilr capturable-exec ls                           # scan for CEs and show a table of what's found
$ surveilr capturable-exec ls --markdown > capturable-exec.md  # find CEs, try to execute them, store their output in a Markdown
```

Running `capturable-exec ls` should show something similar to this:

```
| Executable                                                                     | Nature                        | Issue             |
|:------------------------------------------------------------------------------:|:-----------------------------:|:-----------------:|
| ./support/test-fixtures/idempotent.surveilr-SQL.sh                             | batched SQL                   |                   |
| ./support/test-fixtures/capturable-executable.surveilr[json].sh                | json                          |                   |
| ./support/test-fixtures/capturable-executable.surveilr[json].ts                | json                          |                   |
| ./support/test-fixtures/echo-stdin.surveilr[json].sh                           | json                          |                   |
| ./support/test-fixtures/capturable-executable-bad-exit-status.surveilr[txt].sh | txt                           |                   |
| ./support/test-fixtures/capturable-executable-no-permissions.surveilr[json].sh | Executable Permission Not Set | chmod +x required |
```

Running `capturable-exec ls --markdown` generates a Markdown document that you
can use to learn more about what `STDIN`, `STDOUT`, and `STDERR` streams will be
created during `ingest`.

### Capturable Executables Examples

See these examples in `support/test-fixtures`:

- `capturable-executable.surveilr[json].ts` shows how to use simple JSON output
  from a Deno script and store it in `uniform_resource`
- `capturable-executable.surveilr[json].sh` shows how to use simple JSON output
  from a Bash script and store it in `uniform_resource`
- `echo-stdin.surveilr[json].sh` shows how to accept STDIN and emit JSON as
  STDOUT -- this allows more complex processing by getting additional context
  from surveilr and doing something special in a script.
- `idempotent.surveilr-SQL.sh` shows how a script can generate SQL and
  `surveilr` will execute the SQL as a batch in the same transaction (WARNING:
  SQL is unsanitized and this might be a security hole so be careful turning it
  on).

How to control the behavior of _Capturable Executables_ filenames:

- `surveilr ingest --captured-fs-exec-sql` Regexp(s) control which files are
  considered capturable executables who output will be captured and executed as
  "SQL batch"
- `surveilr ingest --capture-fs-exec` Regexp(s) control which files are
  considered capturable executables

Full diagnostics of STDIN, STDOUT, STDERR, etc. are present in the
`ur_session_path_fs_entry` row for all scripts as they're encountered. If you
need more features, submit tickets.

## Code Notebooks

In order to ensure that the Resource Surveillance agent is extensible, we
leverage SQLite heavily for both storage of data but also storing the SQL it
needs to bootstrap itself, perform migrations, and conduct regular
administrative and query operations.

```bash
$ surveilr notebooks ls                                     # list all notebooks and cells available, with migrations status
$ surveilr notebooks cat --cell infoSchemaOsQueryATCs       # export the information schema as osQuery ATC
$ surveilr notebooks cat --cell notebooksInfoSchemaDiagram  # show the notebooks admin PlanUML ERD stored in the database
$ surveilr notebooks cat --cell surveilrInfoSchemaDiagram   # show the surveilr PlanUML ERD stored in the database
```

The key to that extensibility is the `code_notebook_cell` table which stores SQL
(called _SQL notebook cells_) or other interpretable code in the database so
that once the database is created, all SQL and related code is part of the
database and may be executed like this from the CLI using any environment that
supports SQLite shell or SQLite drivers:

```bash
$ sqlite3 xyz.db "select sql from code_notebook_cell where code_notebook_cell_id = 'infoSchemaMarkdown'" | sqlite3 xyz.db
```

You can pass in arguments using `.parameter` or `sql_parameters` table, like:

```bash
$ echo ".parameter set X Y; $(sqlite3 xyz.db \"SELECT sql FROM code_notebook_cell where code_notebook_cell_id = 'init'\")" | sqlite3 xyz.db
```

Anywhere you see `surveilr notebooks cat` those can be run directly through
SQLite, the following two commands do the same thing:

```bash
$ surveilr notebooks cat --cell infoSchemaOsQueryATCs | sqlite3 resource-surveillance.sqlite.db
$ sqlite3 resource-surveillance.sqlite.db "select interpretable_code from stored_notebook_cell where cell_name = 'infoSchemaOsQueryATCs'" | sqlite3 device-content.sqlite.db
```

## Email Ingestion (IMAP)

Turn your email inbox into a queryable SQL database. The `surveilr ingest imap` command ingests emails from IMAP servers (Gmail, Outlook, etc.) into structured tables you can query with SQL.

### Quick Start

```bash
# Initialize database
surveilr admin init -d email.db

# Ingest from Gmail
surveilr ingest imap -u user@gmail.com -p 'app-password' -a "imap.gmail.com" -d email.db

# Query your emails
surveilr shell -d email.db
```

```sql
-- Find all emails from a specific sender
SELECT subject, from_addr, date
FROM ur_ingest_session_imap_acct_folder_message
WHERE from_addr LIKE '%example.com%'
ORDER BY date DESC;

-- Find emails with attachments
SELECT subject, from_addr, attachment_count
FROM ur_ingest_session_imap_acct_folder_message
WHERE attachment_count > 0;
```

### Requirements

- **Supported Services**: Gmail, Outlook, and any IMAP-compatible email server
- **App Passwords**: Use an App Password (not your account password) for authentication
  - [Gmail App Passwords](https://support.google.com/accounts/answer/185833)
  - [Outlook App Passwords](https://support.microsoft.com/account-billing/using-app-passwords-with-apps-that-dont-support-two-step-verification-5896ed9b-4263-e681-128a-a6f2979a7944)

**Note**: Attachment ingestion is currently in development.

### IMAP Watch Mode (Daemon)

`surveilr` supports automatic email monitoring through IMAP watch mode, which periodically polls for new emails based on cron expressions.

```bash
# Basic IMAP watching - polls every 5 minutes (default)
$ surveilr ingest imap --watch -u user@gmail.com -p 'apppassword' -a "imap.gmail.com"

# Custom polling interval - every minute
$ surveilr ingest imap --watch --watch-interval "0 */1 * * * * *" -u user@gmail.com -p 'apppassword' -a "imap.gmail.com"

# Poll twice daily at 9 AM and 5 PM
$ surveilr ingest imap --watch --watch-interval "0 0 9,17 * * * *" -u user@outlook.com -p 'apppassword' -a "outlook.office365.com"
```

**IMAP Watch Features:**
- **Cron-based scheduling**: Use standard cron expressions for flexible polling intervals
- **Automatic email ingestion**: New emails are detected and ingested automatically  
- **Error resilience**: Failed polling attempts are logged but don't stop the daemon
- **Real-time logging**: Shows next scheduled poll time and ingestion status

### Advanced Options

```bash
# Ingest specific folders using regex
surveilr ingest imap -u user@outlook.com -p 'apppassword' \
  -a "outlook.office365.com" -f="inb*"  # Default is "*" (all folders)

# Batch processing for large mailboxes
surveilr ingest imap -u user@gmail.com -p 'apppassword' \
  -a "imap.gmail.com" --batch-size=10000

# Outlook/Office365
surveilr ingest imap -u user@outlook.com -p 'apppassword' \
  -a "outlook.office365.com" -d email.db
```

For detailed examples and SQL queries, see the [email ingestion guide](https://surveilr.com/docs/guides/email-ingestion).

## Content Transformation

`surveilr` can transform structured content from ingested files into queryable formats. This is particularly powerful for CSV, HTML, Markdown, and XML files.

### Transform CSV Files Into SQL Tables

```bash
# Ingest directory with CSV files
surveilr ingest files -r ~/data -d my-data.db

# Transform all CSVs into queryable tables
surveilr orchestrate transform-csv -d my-data.db

# Query the CSV data
surveilr shell -d my-data.db
```

```sql
-- If you ingested sales-2024.csv, you can now query it
SELECT * FROM sales_2024 WHERE revenue > 10000;
```

### Extract Data from HTML with CSS Selectors

```bash
# Extract all paragraphs inside divs
surveilr orchestrate transform-html -d my-data.db \
  --css-select "paragraphs:div > p"

# Extract all links
surveilr orchestrate transform-html -d my-data.db \
  --css-select "links:a[href]"

# Extract multiple elements
surveilr orchestrate transform-html -d my-data.db \
  --css-select "headers:h1, h2, h3" \
  --css-select "images:img[src]"
```

The extracted data is stored in `uniform_resource_transform` table as JSON:

```sql
SELECT
    file_path,
    json_extract(transformed_content, '$.paragraphs') AS paragraphs
FROM uniform_resource_transform
WHERE nature = 'html';
```

### Transform Markdown Files

```bash
# Extract all headers
surveilr orchestrate transform-markdown -d my-data.db \
  --md-select "headers:# *"

# Extract code blocks
surveilr orchestrate transform-markdown -d my-data.db \
  --md-select "code:```*```"
```

### Transform XML Files

```bash
# Parse XML into queryable JSON
surveilr orchestrate transform-xml -d my-data.db
```

```sql
SELECT
    file_path,
    json_extract(transformed_content, '$.root.item[0].name') AS item_name
FROM uniform_resource_transform
WHERE nature = 'xml';
```

**Note**: The `css-select` and `md-select` arguments require a name for the query and the corresponding selector, separated by a ":". You can specify multiple selectors by passing multiple arguments.

For detailed examples, see the [file ingestion guide](https://surveilr.com/docs/guides/file-ingestion).

## Microsoft 365
For enterprise Microsoft accounts, app passwords have been disabled and emails can only be accessed through an oauth method. `surveilr` now supports signing in to an enterprise account through two main methods.

**Note**: Before utilizing the new authentication methods, you'll need to register an application in the Azure App Directory. This process involves generating a `client_id` and `client_secret`, which are essential for authenticating with Microsoft 365.
  - Navigate to your Azure console and access the Azure App Directory.
  - Create a new application registration.
  - If you intend to use the Device Code method on headless devices, ensure the application is configured to support them.

### Authentication Methods
Surveilr supports two primary methods for signing into your enterprise account:

1. **Authentication Code**: Ideal for scenarios where `surveilr` is running on a device with browser access. This method involves Surveilr initiating an authentication process in a browser, facilitating the secure login and subsequent email fetching from the Microsoft 365 inbox.

- When setting up the redirect_uri in Azure, it must match the one used in Surveilr and adhere to HTTPS protocols.
- For local or demonstration purposes, tools like ngrok or nginx can be used to proxy requests to the designated port.

```bash
surveilr ingest imap microsoft-365 -i="<client_id>" -s="<client_secret>" -m auth-code -a "https://641c92d93b6f.ngrok.app"
```
In the event that you don't want to pass your credentials in the terminal, `surveilr` provides a utility command to emit the credentials and then you can source them into your current shell.
```bash
$ surveilr admin credentials microsoft-365 -i="<client_id>" -s"<client_secret>" -r="https://641c92d93b6f.ngrok.app" --env ## Prints the credentials to stdout
```

```bash
$ surveilr admin credentials microsoft-365 -i="<client_id>" -s"<client_secret>" -r="https://641c92d93b6f.ngrok.app" --export | source  ## adds the credentials as env variables to the current shell execution
```
then
```bash
surveilr ingest imap microsoft-365 -m auth-code
```

2. **Device Code**: Provides a user-friendly way to authenticate without direct browser access on the host machine. This method displays a code and URL, prompting the user to manually complete the authentication process.

```bash
surveilr ingest imap microsoft-365 -i="<client_id>" -m device-code
```
If you've added the credntials to the current shell:
```bash
surveilr ingest imap microsoft-365 -m device-code
```

## Database Documentation

- [SQLite State Schema Documentation](support/docs/surveilr-state-schema/README.md)
- [SQLite Notebooks Schema Documentation](support/docs/surveilr-code-notebooks-schema/README.md)

To generate schema docs:

```bash
$ just tbls
```

### AI-Powered Natural Language to SQL (ask-ai)

Surveilr now includes `ask-ai`, an AI-powered feature that converts natural language queries into SQL and executes them against your Resource Surveillance State Database (RSSD). This makes database querying accessible to users without SQL expertise.

### Quick Start with ask-ai

```bash
# Set your LLM API key – For detailed information on supported AI engines, 
# see ureq HTTP client documentation: https://crates.io/crates/ureq
# and OpenAI-compatible endpoints: https://docs.litellm.ai/docs/providers/openai_compatible
export SURVEILR_LLM_API_KEY="your-api-key-here"

# Ask questions in natural language
surveilr ask-ai sql "show me all files ingested in the last week"
surveilr ask-ai sql "what devices have been scanned?"
surveilr ask-ai sql "find all JSON files larger than 1MB"
```

### Features

- **Natural Language Processing**: Convert English questions into optimized SQL queries
- **AI Context Integration**: Leverages Surveilr's AI context documentation stored in notebook cells for domain-specific knowledge
- **Multiple Output Formats**: Results can be displayed as tables, JSON, CSV, or Markdown
- **Database Schema Awareness**: Automatically understands your database structure and relationships
- **Flexible Integration**: ask-ai works seamlessly with OpenAI or any OpenAI-compatible endpoint and supports multiple output formats (tables, JSON, CSV, Markdown). Compatible AI engines include:
  - **OpenAI**: GPT-4, GPT-3.5-turbo, GPT-4-turbo
  - **Local AI Servers**: Ollama, LM Studio, text-generation-webui
  - **Cloud Providers**: Azure OpenAI, Anthropic Claude (via compatible proxies)
  - **Open Source Models**: Any model served via vLLM, LocalAI, or other OpenAI-compatible servers

### Using Different AI Engines

Surveilr's ask-ai feature uses the [ureq HTTP client](https://crates.io/crates/ureq) to communicate with any OpenAI-compatible API endpoint. Here's how to configure different AI engines:

#### OpenAI (Default)
```bash
export SURVEILR_LLM_API_KEY="sk-your-openai-key"
export SURVEILR_LLM_MODEL="gpt-4"  # or gpt-3.5-turbo, gpt-4-turbo
surveilr ask-ai sql "your query"
```

#### Ollama (Local AI)
```bash
# Start Ollama server: ollama serve
export SURVEILR_LLM_API_KEY="any-value"  # Required but not used by Ollama
export SURVEILR_LLM_ENDPOINT="http://localhost:11434/v1/chat/completions"
export SURVEILR_LLM_MODEL="llama2"  # or any model you've pulled
surveilr ask-ai sql "your query"
```

#### LM Studio (Local AI)
```bash
# Start LM Studio server on port 1234
export SURVEILR_LLM_API_KEY="lm-studio"
export SURVEILR_LLM_ENDPOINT="http://localhost:1234/v1/chat/completions"
export SURVEILR_LLM_MODEL="your-loaded-model"
surveilr ask-ai sql "your query"
```

#### Azure OpenAI
```bash
export SURVEILR_LLM_API_KEY="your-azure-api-key"
export SURVEILR_LLM_ENDPOINT="https://your-resource.openai.azure.com/openai/deployments/your-deployment/chat/completions?api-version=2023-05-15"
export SURVEILR_LLM_MODEL="gpt-4"
surveilr ask-ai sql "your query"
```

#### Other OpenAI-Compatible Servers
```bash
# For text-generation-webui, vLLM, LocalAI, etc.
export SURVEILR_LLM_API_KEY="your-api-key-if-required"
export SURVEILR_LLM_ENDPOINT="http://your-server:port/v1/chat/completions"
export SURVEILR_LLM_MODEL="your-model-name"
surveilr ask-ai sql "your query"
```

For more information on supported endpoints, see the [OpenAI-compatible providers documentation](https://docs.litellm.ai/docs/providers/openai_compatible).

### Configuration Options

```bash
# Custom LLM endpoint (for local or alternative AI providers)
surveilr ask-ai sql "your query" --llm-endpoint "http://localhost:11434/v1/chat/completions"

# Different output formats
surveilr ask-ai sql "your query" --output json
surveilr ask-ai sql "your query" --output csv
surveilr ask-ai sql "your query" --output markdown

# Show the generated SQL query
surveilr ask-ai sql "your query" --show-query

# Generate SQL without executing (for inspection)
surveilr ask-ai sql "your query" --sql-only

# Limit result rows
surveilr ask-ai sql "your query" --limit 50

# Use custom database file
surveilr ask-ai sql "your query" --state-db-fs-path "custom.sqlite.db"
```

### Environment Variables

- `SURVEILR_LLM_API_KEY`: Your LLM API key (required)
- `SURVEILR_LLM_ENDPOINT`: Custom LLM endpoint URL (optional, defaults to OpenAI)
- `SURVEILR_LLM_MODEL`: LLM model to use (optional, defaults to "gpt-3.5-turbo")

### Example Queries

```bash
# File system analysis
surveilr ask-ai sql "what are the largest files in the database?"
surveilr ask-ai sql "show me all markdown files modified this month"
surveilr ask-ai sql "find files with 'config' in their name"

# Device and session analysis
surveilr ask-ai sql "which devices have the most files?"
surveilr ask-ai sql "show me the most recent ingest sessions"

# Content analysis
surveilr ask-ai sql "find all files containing JSON data"
surveilr ask-ai sql "show me files with execution permissions"
```

### Saving Results to Files

For large result sets, redirect output to files using standard shell redirection:

```bash
# Save results to a file
surveilr ask-ai sql "your query" > results.txt

# Append to an existing file
surveilr ask-ai sql "your query" >> results.txt

# Save different formats to files
surveilr ask-ai sql "your query" --output json > results.json
surveilr ask-ai sql "your query" --output csv > results.csv
surveilr ask-ai sql "your query" --output markdown > results.md

# Save both the SQL and results
surveilr ask-ai sql "your query" --show-query > query_and_results.txt
```

### Testing ask-ai

To test the ask-ai functionality:
 Run the ai-context.sql query : ```surveilr shell (https://github.com/opsfolio/resource-surveillance/blob/main/ai-context.sql) ```
1. **Set up your API key:**
   ```bash
   export SURVEILR_LLM_API_KEY="your-openai-api-key"
   ```

2. **Test with a simple query:**
   ```bash
   surveilr ask-ai sql "show me 5 files from the database"
   ```

3. **Test SQL generation only:**
   ```bash
   surveilr ask-ai sql "what tables exist in the database?" --sql-only
   ```

4. **Test with different output formats:**
   ```bash
   surveilr ask-ai sql "show device information" --output json
   ```

### AI Context Integration

The ask-ai feature automatically retrieves relevant AI context from your Surveilr notebook cells to provide domain-specific knowledge about:

- Schema documentation and relationships
- Surveilr-specific terminology and concepts
- Best practices for querying surveillance data
- Context about uniform resources, devices, and ingest processes

This integration ensures more accurate SQL generation that understands the cybersecurity and compliance context of your data.

## AI Prompts

In order to make it easier to understand how to generate `surveilr` SQL, you can
use these prompts stored in the notebooks:

```bash
$ surveilr notebooks cat --cell "%understand service schema%"
$ surveilr notebooks cat --cell "%understand notebooks schema%"
```

The output of the first one is a good way to help ChatGPT or other LLM to
understand the `surveilr` service SQL schema (`device`, `uniform_resource`,
`ingest`, etc) and ask it questions to generate SQL for you. The second one is a
good way to help ChatGPT or other LLM to understand the `surveilr` notebooks
schema and ask it questions to generate SQL specifically for the _code
notebooks_ capability.

## SQLPage

[SQLPage](https://github.com/lovasoa/SQLpage) is a unique tool designed for creating SQL-focused web applications with ease. It serves as a straightforward and efficient way to build and deploy web applications that interact directly with your SQL database.

### Getting Started with SQLPage

SQLPage simplifies the process of setting up a web application connected to a SQL database. Surveilr comes with a default configuration table, named `sqlpage_files`, which is automatically included in all RSSD. This table serves as the initial setup for SQLPage.

```bash
surveilr sql-page -p 5556 
```

Navigate to <http://localhost:5556>.

### Web UI with OIDC/SSO Support (New in v1.8.9)

Surveilr now includes enhanced web UI capabilities with OpenID Connect (OIDC) Single Sign-On (SSO) support for enterprise authentication. The web UI is powered by SQLPage and provides secure access to your Resource Surveillance State Database.

#### OIDC/SSO Configuration
Configure OIDC authentication using command line arguments:

```bash
surveilr web-ui \
  --oidc-issuer-url "https://your-oidc-provider.com" \
  --oidc-client-id "your-client-id" \
  --oidc-client-secret "your-client-secret" \
  --open
```

Or using environment variables:
```bash
export SURVEILR_OIDC_ISSUER_URL="https://your-oidc-provider.com"
export SURVEILR_OIDC_CLIENT_ID="your-client-id"
export SURVEILR_OIDC_CLIENT_SECRET="your-client-secret"
surveilr webui --open
```

#### SQL Evaluation Endpoint (Dynamic SQL Execution)

Surveilr's web UI includes a powerful SQL evaluation endpoint that allows for dynamic SQL execution through SQLPage using the SQLean `eval()` function. This feature enables real-time SQL query execution from web interfaces.

##### Basic Usage
```bash
# Enable SQL eval endpoint at a specific path
surveilr web-ui --allow-sql-eval "/sql-eval.sql"

# Enable with authentication token
surveilr web-ui --allow-sql-eval "/sql-eval.sql" --sql-eval-token "your-secret-token"
```

##### Making Requests to the Eval Endpoint
```bash
# Execute SQL without authentication (when no token is configured)
curl -X POST http://localhost:9000/sql-eval.sql \
  -d "SELECT COUNT(*) as file_count FROM uniform_resource"

# Execute SQL with authentication token
curl -X POST http://localhost:9000/sql-eval.sql \
  -H "Content-Type: text/plain" \
  -d "SELECT device_name FROM device LIMIT 5" \
  --data-urlencode "token=your-secret-token"
```

##### Features
- **Dynamic SQL Execution**: Execute any SQL query against your RSSD in real-time
- **SQLean Integration**: Leverages SQLean extensions including `eval()`, `text`, `math`, and `stats` functions
- **Optional Authentication**: Token-based authentication for secure environments
- **JSON Response Format**: Returns structured JSON with query results and metadata
- **Error Handling**: Comprehensive error responses for invalid requests or authentication failures

##### Security Considerations
- The SQL eval endpoint should only be enabled in trusted environments
- Always use authentication tokens (`--sql-eval-token`) in production
- The endpoint allows execution of any SQL statement, so access should be restricted
- Consider network-level security (firewalls, VPNs) for additional protection

### Updating Content in SQLPage

To update or add new content to SQLPage, you need to modify the SQL statements in the content column of the `sqlpage_files` database table. SQLPage is designed to reflect changes made to these SQL statements in real-time on the web interface.

However, it's important to note that SQLPage relies on timestamp updates to recognize changes. Therefore, every time you modify or add SQL content, you must also update the timestamp associated with these entries. This is a critical step as SQLPage only reloads and displays files that have a registered change in their timestamp.

## UDI-PGP

Check out the documentation [here](./src/udi_pgp/README.md)

## Learn More

### Documentation and Guides

- **[surveilr.com](https://surveilr.com/docs)** — Official website and documentation
- **[Installation Guide](https://surveilr.com/docs/installation)** — Detailed installation instructions for all platforms

### Community and Support

- **[GitHub Issues](https://github.com/surveilr/packages/issues)** — Bug reports and feature requests
- **[GitHub Discussions](https://github.com/surveilr/packages/discussions)** — Community support and questions

## Contributing

Check out [CONTRIBUTING.md](CONTRIBUTING.md).

---

**The Bottom Line:**

Your operational data—files, emails, API responses—should be:
1. **Queryable** (SQL, not grep)
2. **Permanent** (SQLite, not CSVs)
3. **Yours** (local, not SaaS)
4. **Composable** (join across domains)
5. **Inspectable** (open in any tool)

That's what surveilr gives you.

**[Get Started →](https://surveilr.com/)**


<!-- Security scan triggered at 2025-09-02 15:49:18 -->