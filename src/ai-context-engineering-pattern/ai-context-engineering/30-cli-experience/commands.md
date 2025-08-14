---
title: "Surveilr CLI Commands: Complete Reference and Usage Guide"
audience: ["Developer", "DevOps Engineer", "System Administrator"]
domain: ["CLI", "Operations", "Automation"]
expertise_level: "Technical"
document_type: "cli_reference"
retrieval_priority: high
version: "v1.0"
---

## Core Commands Overview

Surveilr provides a comprehensive command-line interface for evidence collection, orchestration, analysis, and system management. All commands follow consistent patterns with standardized options for session management, output formatting, and error handling.

## Evidence Collection Commands

### `surveilr ingest`

Primary command for collecting evidence from various sources.

#### File System Ingestion
```bash
# Basic file system monitoring
surveilr ingest fs-path \
    --path "/var/log/application" \
    --session-name "app-logs" \
    --device-name "web-server-01"

# Advanced file system monitoring with filtering
surveilr ingest fs-path \
    --path "/app/config" \
    --pattern "*.{json,yaml,conf}" \
    --exclude "*.tmp,*.bak" \
    --recursive \
    --watch-changes \
    --session-name "config-monitoring"

# Batch file ingestion with metadata extraction
surveilr ingest fs-path \
    --path "/documents/policies" \
    --extract-frontmatter \
    --content-analysis \
    --compliance-tags "sox,gdpr" \
    --session-name "policy-docs"
```

**Parameters:**
- `--path`: Source directory or file path (required)
- `--pattern`: File matching pattern (glob syntax)
- `--exclude`: Exclusion patterns
- `--recursive`: Include subdirectories
- `--watch-changes`: Monitor for real-time changes
- `--extract-frontmatter`: Parse YAML/JSON frontmatter
- `--content-analysis`: Enable content classification
- `--session-name`: Ingestion session identifier

#### Database Ingestion
```bash
# PostgreSQL audit trail collection
surveilr ingest database \
    --connection "postgresql://user:pass@localhost/audit_db" \
    --tables "audit_log,user_actions" \
    --incremental-column "created_at" \
    --session-name "db-audit"

# SQL Server change tracking
surveilr ingest database \
    --connection "sqlserver://server/database?trusted_connection=yes" \
    --query-file "./queries/compliance-extract.sql" \
    --schedule "0 */6 * * *" \
    --session-name "sql-compliance"

# Multi-database federation
surveilr ingest database \
    --config-file "./db-sources.yaml" \
    --parallel-connections 5 \
    --session-name "multi-db-ingest"
```

**Parameters:**
- `--connection`: Database connection string (required)
- `--tables`: Comma-separated table list
- `--query-file`: Custom SQL query file
- `--incremental-column`: Column for incremental updates
- `--schedule`: Cron expression for scheduled execution
- `--parallel-connections`: Concurrent connection limit

#### API and Web Service Ingestion
```bash
# REST API monitoring
surveilr ingest api \
    --endpoints-config "./api-endpoints.json" \
    --interval 60s \
    --auth-header "Authorization: Bearer ${API_TOKEN}" \
    --session-name "api-monitoring"

# GraphQL endpoint monitoring
surveilr ingest api graphql \
    --endpoint "https://api.example.com/graphql" \
    --query-file "./queries/health-check.graphql" \
    --variables '{"limit": 100}' \
    --session-name "gql-health"

# Webhook endpoint setup
surveilr ingest webhook \
    --listen-port 8080 \
    --path "/webhooks/github" \
    --verify-signature \
    --session-name "github-webhooks"
```

#### Email and Communication Ingestion
```bash
# IMAP email collection
surveilr ingest imap \
    --server "imap.company.com" \
    --username "compliance@company.com" \
    --password-env "IMAP_PASSWORD" \
    --folders "INBOX,Compliance,Audit" \
    --session-name "email-compliance"

# Microsoft Exchange integration
surveilr ingest exchange \
    --server "exchange.company.com" \
    --auth-method "oauth2" \
    --client-id "${EXCHANGE_CLIENT_ID}" \
    --mailboxes "compliance@company.com,audit@company.com" \
    --session-name "exchange-audit"
```

### `surveilr session`

Manage ingestion sessions and their lifecycle.

```bash
# List active sessions
surveilr session list \
    --status "active" \
    --device "web-server-*" \
    --format table

# Show session details
surveilr session show \
    --session-id "session-12345" \
    --include-stats \
    --include-errors

# Stop running session
surveilr session stop \
    --session-id "session-12345" \
    --graceful-timeout 30s

# Archive completed sessions
surveilr session archive \
    --older-than "30d" \
    --status "completed" \
    --compress
```

## Analysis and Query Commands

### `surveilr query`

Execute SQL queries against collected evidence.

```bash
# Interactive query execution
surveilr query \
    --sql "SELECT * FROM uniform_resource WHERE nature='file' LIMIT 10" \
    --format table \
    --output query-results.csv

# Query from file with parameters
surveilr query \
    --file "./queries/compliance-check.sql" \
    --param device_id="web-server-01" \
    --param start_date="2024-01-01" \
    --format json

# Streaming query for large results
surveilr query \
    --sql "SELECT * FROM uniform_resource WHERE created_at >= datetime('now', '-24 hours')" \
    --stream \
    --batch-size 1000 \
    --output evidence-export.jsonl
```

**Parameters:**
- `--sql`: SQL query string (mutually exclusive with --file)
- `--file`: SQL query file path
- `--param`: Query parameters (key=value format)
- `--format`: Output format (table, csv, json, jsonl)
- `--output`: Output file path
- `--stream`: Enable streaming for large results
- `--batch-size`: Results per batch in streaming mode

### `surveilr analytics`

Pre-built analytics and reporting functions.

```bash
# Evidence collection statistics
surveilr analytics summary \
    --time-range "7d" \
    --group-by "device,nature" \
    --include-trends

# Compliance framework analysis
surveilr analytics compliance \
    --framework "sox" \
    --time-range "30d" \
    --report-format "executive" \
    --output compliance-report.md

# Performance analysis
surveilr analytics performance \
    --metric "response_time" \
    --service "user-api" \
    --percentiles "50,95,99" \
    --time-range "24h"

# Security event analysis
surveilr analytics security \
    --event-types "failed_login,privilege_escalation" \
    --threshold-analysis \
    --anomaly-detection \
    --time-range "7d"
```

## Orchestration Commands

### `surveilr orchestrate`

Execute complex workflows and automation.

```bash
# Notebook execution
surveilr orchestrate notebooks \
    --notebook-name "Compliance*Validation*" \
    --parallel-execution \
    --max-concurrent 5 \
    --timeout 30m \
    --on-failure "continue"

# Custom workflow execution
surveilr orchestrate workflow \
    --definition-file "./workflows/monthly-audit.yaml" \
    --parameters '{"month": "2024-01", "business_unit": "finance"}' \
    --notify-on-completion \
    --session-name "monthly-audit-jan"

# Evidence transformation pipeline
surveilr orchestrate transform \
    --source-filter "nature=email AND created_at >= '2024-01-01'" \
    --transformation "pii_deidentification" \
    --output-format "anonymized_json" \
    --session-name "email-deidentification"
```

**Parameters:**
- `--notebook-name`: Notebook pattern for execution
- `--parallel-execution`: Enable parallel cell execution
- `--max-concurrent`: Maximum concurrent executions
- `--timeout`: Maximum execution time
- `--on-failure`: Failure handling (stop, continue, retry)
- `--definition-file`: Workflow definition file
- `--parameters`: Execution parameters as JSON
- `--notify-on-completion`: Send completion notifications

### `surveilr notebooks`

Manage and execute code notebooks.

```bash
# List available notebooks
surveilr notebooks list \
    --kernel-type "sql" \
    --tags "compliance,security" \
    --status "active"

# Show notebook details
surveilr notebooks show \
    --notebook-name "Security Policy Validation" \
    --include-cells \
    --include-history

# Execute specific notebook
surveilr notebooks execute \
    --notebook-name "Daily Compliance Check" \
    --parameters '{"date": "2024-01-15"}' \
    --save-results \
    --output-format "markdown"

# Create new notebook from template
surveilr notebooks create \
    --name "Custom Audit Check" \
    --template "compliance_validation" \
    --kernel "sql" \
    --description "Custom audit validation notebook"
```

## Configuration and Management Commands

### `surveilr config`

System configuration management.

```bash
# Show current configuration
surveilr config show \
    --section "ingestion" \
    --format yaml

# Set configuration values
surveilr config set \
    --key "ingestion.batch_size" \
    --value "1000"

surveilr config set \
    --key "database.connection_pool_size" \
    --value "20"

# Load configuration from file
surveilr config load \
    --file "./config/production.yaml" \
    --merge \
    --backup-existing

# Export configuration
surveilr config export \
    --output "./backup/surveilr-config.yaml" \
    --include-secrets
```

### `surveilr device`

Device registration and management.

```bash
# Register new device
surveilr device register \
    --name "web-server-03" \
    --type "application_server" \
    --location "datacenter-east" \
    --description "Production web server"

# List registered devices
surveilr device list \
    --type "database_server" \
    --status "active" \
    --format table

# Update device configuration
surveilr device update \
    --device-id "device-12345" \
    --status "maintenance" \
    --metadata '{"maintenance_window": "2024-01-15T02:00:00Z"}'

# Remove device registration
surveilr device remove \
    --device-id "device-12345" \
    --archive-evidence \
    --confirm
```

### `surveilr admin`

Administrative operations and maintenance.

```bash
# Database maintenance
surveilr admin maintenance \
    --vacuum \
    --reindex \
    --analyze-statistics \
    --backup-before

# Evidence cleanup
surveilr admin cleanup \
    --older-than "90d" \
    --evidence-types "log_entry,api_response" \
    --dry-run \
    --preserve-audit-trail

# System health check
surveilr admin health \
    --check-database \
    --check-storage \
    --check-services \
    --report-format "detailed"

# Backup and restore
surveilr admin backup \
    --output "/backup/surveilr-$(date +%Y%m%d).db" \
    --compress \
    --verify-integrity

surveilr admin restore \
    --backup-file "/backup/surveilr-20240115.db" \
    --verify-before-restore \
    --create-checkpoint
```

## Output Formatting and Export

### Format Options
```bash
# Table format (default for terminal)
surveilr query --sql "SELECT * FROM device LIMIT 5" --format table

# CSV export
surveilr query --sql "SELECT * FROM uniform_resource" --format csv --output evidence.csv

# JSON output
surveilr analytics summary --format json --pretty

# JSON Lines for streaming
surveilr query --sql "SELECT * FROM uniform_resource" --format jsonl --stream

# Markdown reports
surveilr analytics compliance --framework sox --format markdown --output report.md

# YAML configuration export
surveilr config show --format yaml --output config.yaml
```

### Filtering and Pagination
```bash
# Basic filtering
surveilr query \
    --sql "SELECT * FROM uniform_resource" \
    --filter "nature=file" \
    --filter "created_at>=2024-01-01" \
    --limit 100

# Pagination support
surveilr query \
    --sql "SELECT * FROM uniform_resource ORDER BY created_at DESC" \
    --page 2 \
    --page-size 50

# Column selection
surveilr query \
    --sql "SELECT * FROM uniform_resource" \
    --columns "uri,nature,created_at,size_bytes" \
    --format csv
```

## Error Handling and Debugging

### Verbose Output and Logging
```bash
# Enable verbose output
surveilr --verbose ingest fs-path --path "/var/log"

# Debug mode with detailed logging
surveilr --debug query --sql "SELECT COUNT(*) FROM uniform_resource"

# Custom log level
surveilr --log-level trace analytics summary

# Log to file
surveilr --log-file "/var/log/surveilr.log" ingest database --connection "..."
```

### Validation and Testing
```bash
# Validate configuration
surveilr config validate \
    --file "./config/production.yaml" \
    --strict \
    --report-warnings

# Test database connectivity
surveilr admin test-connection \
    --connection "postgresql://user:pass@localhost/db" \
    --timeout 30s

# Validate SQL queries
surveilr query validate \
    --file "./queries/compliance-check.sql" \
    --check-syntax \
    --check-permissions

# Dry-run operations
surveilr ingest fs-path \
    --path "/sensitive/data" \
    --dry-run \
    --show-matches
```

## Environment Variables and Authentication

### Common Environment Variables
```bash
# Database configuration
export SURVEILR_DB_PATH="/data/surveilr.db"
export SURVEILR_DB_CONNECTION_POOL_SIZE="20"

# Authentication tokens
export SURVEILR_API_TOKEN="your-api-token"
export GITHUB_TOKEN="ghp_xxxxxxxxxxxx"
export SLACK_WEBHOOK_URL="https://hooks.slack.com/..."

# Notification settings
export SURVEILR_NOTIFICATION_EMAIL="ops@company.com"
export SURVEILR_SMTP_SERVER="smtp.company.com"

# Proxy and network settings
export SURVEILR_HTTP_PROXY="http://proxy.company.com:8080"
export SURVEILR_HTTPS_PROXY="https://proxy.company.com:8080"
```

### Authentication Methods
```bash
# API key authentication
surveilr ingest api \
    --endpoint "https://api.example.com/data" \
    --auth-method "api_key" \
    --api-key-header "X-API-Key" \
    --api-key-env "API_KEY"

# OAuth2 authentication
surveilr ingest api \
    --endpoint "https://api.example.com/data" \
    --auth-method "oauth2" \
    --client-id "${OAUTH_CLIENT_ID}" \
    --client-secret-env "OAUTH_CLIENT_SECRET" \
    --token-url "https://auth.example.com/token"

# Certificate-based authentication
surveilr ingest api \
    --endpoint "https://secure-api.example.com/data" \
    --auth-method "certificate" \
    --cert-file "/path/to/client.crt" \
    --key-file "/path/to/client.key" \
    --ca-file "/path/to/ca.crt"
```

## Automation and Scripting

### Batch Operations
```bash
#!/bin/bash
# Automated daily evidence collection script

set -euo pipefail

DATE=$(date +%Y%m%d)
SESSION_NAME="daily-collection-${DATE}"

# Start comprehensive evidence collection
surveilr ingest fs-path \
    --path "/var/log" \
    --session-name "${SESSION_NAME}-logs" &

surveilr ingest database \
    --connection "${DB_CONNECTION}" \
    --tables "audit_log,user_actions" \
    --session-name "${SESSION_NAME}-db" &

surveilr ingest api \
    --endpoints-config "/config/api-endpoints.json" \
    --session-name "${SESSION_NAME}-api" &

# Wait for all background jobs
wait

# Generate compliance report
surveilr analytics compliance \
    --framework "sox" \
    --time-range "24h" \
    --output "/reports/daily-compliance-${DATE}.md"

echo "Daily evidence collection completed successfully"
```

### Integration with CI/CD
```yaml
# .github/workflows/compliance-check.yml
name: Compliance Validation
on: [push, pull_request]

jobs:
  compliance:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Setup Surveilr
        run: |
          curl -sSL https://install.surveilr.com | bash
          surveilr --version
          
      - name: Validate Configuration
        run: |
          surveilr config validate --file ./config/production.yaml
          
      - name: Run Compliance Checks
        run: |
          surveilr orchestrate notebooks \
            --notebook-name "Security*Compliance*" \
            --output-format "json" \
            --fail-on-violations
            
      - name: Upload Results
        uses: actions/upload-artifact@v3
        with:
          name: compliance-results
          path: compliance-results.json
```

## AI Questions This Document Should Answer

- What are the core Surveilr CLI commands for evidence collection from different sources?
- How do you configure file system monitoring with specific patterns and filters?
- What database ingestion options are available for different database types?
- How can you execute SQL queries against collected evidence using the CLI?
- What orchestration commands enable automated compliance workflows?
- How do you manage device registration and configuration through the CLI?
- What output formats are supported for data export and reporting?
- How can Surveilr CLI commands be integrated into CI/CD pipelines?
- What authentication methods are supported for API and database connections?
- How do you troubleshoot and debug CLI operations with verbose logging?