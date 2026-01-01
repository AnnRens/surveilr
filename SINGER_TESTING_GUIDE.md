# Singer Integration Testing Guide for ODC

This guide explains how to test the complete Singer integration pipeline from data ingestion through transformation to SQL view generation.

## Prerequisites

1. **Install surveilr** (ensure you have the latest build with `--capex-stdin` support)
2. **Create .env file** in the `singerio-surveilr-poc-github-tap/` directory:

```env
# GitHub credentials
GITHUB_ACCESS_TOKEN=your_github_token
GITHUB_REPOSITORY=owner/repo-name
GITHUB_START_DATE=2024-01-01T00:00:00Z

# GitLab credentials  
GITLAB_PRIVATE_TOKEN=your_gitlab_token
GITLAB_PROJECTS=your-project-id
GITLAB_API_URL=https://gitlab.com/api/v4
GITLAB_START_DATE=2024-01-01T00:00:00Z

# Jira credentials
JIRA_USERNAME=your-email@company.com
JIRA_PASSWORD=your_api_token
JIRA_BASE_URL=https://your-company.atlassian.net
JIRA_START_DATE=2024-01-01
```

## Configuration Approach: Why Hybrid .env + stdin?

The Singer integration uses a **hybrid configuration approach** for security and flexibility:

### Static Configuration (.env file)
- **Credentials** (tokens, passwords) stay in `.env` files
- **Never passed via command line** (prevents exposure in process lists/logs)
- **Static dates** can also be set in `.env` as fallback values

### Dynamic Configuration (stdin via --capex-stdin parameters)
- **Dynamic dates** passed via `--capex-stdin-key` and `--capex-stdin-sql`
- **Integrates with surveilr session management** for automated date handling
- **Overrides .env dates** when provided
- **Enables session-based data collection** without manual date specification

### Date Priority Order:
1. **stdin date** (from `--capex-stdin-sql`) - highest priority
2. **.env date** (e.g., `GITLAB_START_DATE`) - fallback
3. **Default date** (`2023-01-01`) - last resort

This approach allows both manual testing (using .env dates) and automated session-driven collection (using stdin dates).

## Testing Steps

### Step 1: Test Singer Data Ingestion

Navigate to the surveilr directory and run:

#### Option A: Using Dynamic Dates (stdin)

You have **flexible date options** - you don't need exact dates:

```bash
# Option A1: Specific date
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/gitlab.surveilr[singer].py --capex-stdin-key "start_date" --capex-stdin-sql "SELECT '2024-01-01T00:00:00Z' as start_date" 

# Option A2: Last 30 days (recommended for testing)
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/gitlab.surveilr[singer].py --capex-stdin-key "start_date" --capex-stdin-sql "SELECT date('now', '-30 days') || 'T00:00:00Z' as start_date" 

# Option A3: Last 7 days (smaller data set)
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/github.surveilr[singer].py --capex-stdin-key "start_date" --capex-stdin-sql "SELECT date('now', '-7 days') || 'T00:00:00Z' as start_date" 

# Option A4: Start of current month
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/github.surveilr[singer].py --capex-stdin-key "start_date" --capex-stdin-sql "SELECT date('now', 'start of month') || 'T00:00:00Z' as start_date" 

# Option A5: Using session-based dates (for production)
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/gitlab.surveilr[singer].py --capex-stdin-key "start_date" --capex-stdin-sql "SELECT finished_at as start_date FROM ur_ingest_session ORDER BY finished_at DESC LIMIT 1" 

# For Jira (different date format - no time component)
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/jira.surveilr[singer].py --capex-stdin-key "start_date" --capex-stdin-sql "SELECT date('now', '-30 days') as start_date" 
```

#### Option B: Using .env Dates (simpler for testing)
If you've set the `*_START_DATE` values in your `.env` file, you can run without stdin parameters:

```bash
# Test using .env dates - much simpler!
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/gitlab.surveilr[singer].py
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/github.surveilr[singer].py  
surveilr ingest files -r ./singerio-surveilr-poc-github-tap/jira.surveilr[singer].py
```

**Date Flexibility Notes:**
- **For testing**: Use recent dates (last 7-30 days) to get manageable data volumes
- **Date formats**: GitHub/GitLab need `YYYY-MM-DDTHH:MM:SSZ`, Jira needs `YYYY-MM-DD`
- **Singer behavior**: Collects all data from the start date forward to present
- **API considerations**: Recent dates avoid rate limits and return faster results

**Expected Results:**
- Python scripts auto-install required Singer taps in virtual environments
- JSON data streams to stdout and gets stored in the database
- Success message: "Streamed and stored X lines (Y JSON, Z bytes) from capturable executable"

### Step 2: Verify Data Storage

Check that data was captured correctly:

```bash
# Check latest ingestion sessions
surveilr shell "SELECT ur_ingest_session_id, finished_at FROM ur_ingest_session ORDER BY finished_at DESC LIMIT 5"

# Check captured Singer data
surveilr shell "SELECT uri, nature, size_bytes FROM uniform_resource WHERE uri LIKE '%singer%' ORDER BY last_modified_at DESC LIMIT 10"

# View actual Singer JSON content
surveilr shell "SELECT content FROM uniform_resource WHERE uri LIKE '%gitlab.surveilr[singer].py%' AND nature = 'jsonl' LIMIT 3"
```

### Step 3: Transform Singer Data into SQL Views

Generate SQL views from the Singer JSON data:

```bash
# Create GitLab views with gitlab_ prefix
surveilr orchestrate adapt-singer --stream-prefix gitlab_

# Create GitHub views with github_ prefix  
surveilr orchestrate adapt-singer --stream-prefix github_

# Create Jira views with jira_ prefix
surveilr orchestrate adapt-singer --stream-prefix jira_
```

### Step 4: Verify Generated Views

Check that SQL views were created:

```bash
# List all Singer-generated views
surveilr shell "SELECT name FROM sqlite_master WHERE type='view' AND (name LIKE 'gitlab_%' OR name LIKE 'github_%' OR name LIKE 'jira_%') ORDER BY name"

# Test GitLab views
surveilr shell "SELECT COUNT(*) as project_count FROM gitlab_projects"
surveilr shell "SELECT name, web_url FROM gitlab_projects LIMIT 3"

# Test GitHub views  
surveilr shell "SELECT COUNT(*) as issue_count FROM github_issues"
surveilr shell "SELECT title, state FROM github_issues LIMIT 3"

# Test Jira views
surveilr shell "SELECT COUNT(*) as issue_count FROM jira_issues"
surveilr shell "SELECT key, summary FROM jira_issues LIMIT 3"
```

## Troubleshooting

### Common Issues:

1. **Missing credentials**: Ensure `.env` file has all required tokens
2. **Virtual environment errors**: Python scripts automatically handle this, but ensure Python 3.8+ is available
3. **API rate limits**: Use appropriate date ranges to avoid hitting API limits
4. **Empty views**: Check that the Singer taps returned data and the `--stream-prefix` matches your data

### Debug Commands:

```bash
# Check ingestion logs
surveilr shell "SELECT uri, ur_status, ur_diagnostics FROM uniform_resource WHERE ur_status = 'ERROR'"

# View session details
surveilr shell "SELECT ur_ingest_session_id, behavior_json FROM ur_ingest_session ORDER BY created_at DESC LIMIT 1"
```

## Expected Outcomes

After successful testing, you should have:

- ✅ Singer JSON data stored in `uniform_resource` table
- ✅ SQL views like `gitlab_projects`, `github_issues`, `jira_issues` 
- ✅ Queryable data ready for analysis and reporting
- ✅ Automated credential management via .env files
- ✅ Dynamic date handling via stdin parameters

The pipeline enables automated data collection from multiple sources with proper security and session management.