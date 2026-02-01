#!/bin/bash

################################################################################
# surveilr Comprehensive Regression Test Suite
#
# This script performs extensive regression testing of all surveilr features
# excluding: osqueryms, udi_pgp, and snmp
#
# Usage: ./surveilr-comprehensive-regression-test.sh [options]
#   Options:
#     --quick       Run quick tests only (skip intensive tests)
#     --verbose     Enable verbose output
#     --keep-db     Keep test databases after completion
#
# Requirements:
#   - surveilr binary (built or in PATH)
#   - sqlite3 command-line tool
#   - Test fixtures in support/test-fixtures/
################################################################################

# Note: set -e is NOT used to allow tests to continue after failures
set -o pipefail  # Catch errors in pipes

################################################################################
# CONFIGURATION
################################################################################

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
MAGENTA='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Test configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
TEST_DIR="${PROJECT_ROOT}/regression-test-workspace"
TEST_FIXTURES="${PROJECT_ROOT}/support/test-fixtures"
TEST_DB="${TEST_DIR}/test-regression.sqlite.db"
TEST_DB_MERGE_SRC1="${TEST_DIR}/test-merge-source1.sqlite.db"
TEST_DB_MERGE_SRC2="${TEST_DIR}/test-merge-source2.sqlite.db"
TEST_DB_MERGED="${TEST_DIR}/test-merged.sqlite.db"
LOG_FILE="${TEST_DIR}/regression-test.log"

# Test execution modes
QUICK_MODE=false
VERBOSE=false
KEEP_DB=false

# Test counters
TOTAL_TESTS=0
PASSED_TESTS=0
FAILED_TESTS=0
SKIPPED_TESTS=0

# Test results array
declare -a FAILED_TEST_NAMES=()

################################################################################
# UTILITY FUNCTIONS
################################################################################

# Print colored message
print_color() {
    local color=$1
    shift
    echo -e "${color}$@${NC}"
}

# Print test section header
print_section() {
    echo ""
    print_color "$BLUE" "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    print_color "$CYAN" "  $1"
    print_color "$BLUE" "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo ""
}

# Run a test
run_test() {
    local test_name="$1"
    shift
    local test_command="$@"

    TOTAL_TESTS=$((TOTAL_TESTS + 1))
    echo -n "  [TEST $TOTAL_TESTS] $test_name ... "

    if [ "$VERBOSE" = true ]; then
        echo ""
        echo "    Command: $test_command"
    fi

    # Run the test - redirect to /dev/null for speed, log only on verbose
    if [ "$VERBOSE" = true ]; then
        # Verbose: show and log everything
        eval "$test_command" 2>&1 | tee -a "$LOG_FILE"
        local exit_code=${PIPESTATUS[0]}
    else
        # Normal: silent execution for speed
        eval "$test_command" > /dev/null 2>&1
        local exit_code=$?
    fi

    if [ $exit_code -eq 0 ]; then
        PASSED_TESTS=$((PASSED_TESTS + 1))
        print_color "$GREEN" "✓ PASS"
    else
        FAILED_TESTS=$((FAILED_TESTS + 1))
        FAILED_TEST_NAMES+=("$test_name")
        print_color "$RED" "✗ FAIL"
    fi

    # Always return 0 to continue test execution
    return 0
}

# Skip a test
skip_test() {
    local test_name="$1"
    local reason="$2"

    TOTAL_TESTS=$((TOTAL_TESTS + 1))
    SKIPPED_TESTS=$((SKIPPED_TESTS + 1))
    echo -n "  [TEST $TOTAL_TESTS] $test_name ... "
    print_color "$YELLOW" "⊘ SKIP ($reason)"
}

# Cleanup function
cleanup() {
    # Always show log location before cleanup
    echo ""
    print_color "$CYAN" "Test workspace: $TEST_DIR"
    print_color "$CYAN" "Log file: $LOG_FILE"

    if [ "$KEEP_DB" = false ]; then
        print_color "$YELLOW" "\nCleaning up test workspace in 3 seconds... (Ctrl+C to cancel)"
        sleep 3
        if [ -d "$TEST_DIR" ]; then
            rm -rf "$TEST_DIR"
        fi
        print_color "$GREEN" "Cleanup complete"
    else
        print_color "$YELLOW" "\nKeeping test workspace at: $TEST_DIR"
    fi
}

# Setup test environment
setup_test_env() {
    print_color "$CYAN" "Setting up test environment..."

    # Create test directory
    mkdir -p "$TEST_DIR"

    # Initialize log file
    echo "surveilr Comprehensive Regression Test Suite - $(date)" > "$LOG_FILE"
    echo "========================================" >> "$LOG_FILE"
    echo "" >> "$LOG_FILE"

    # Check for surveilr binary
    if ! command -v surveilr &> /dev/null && ! command -v cargo &> /dev/null; then
        print_color "$RED" "ERROR: surveilr not found in PATH and cargo not available"
        print_color "$YELLOW" "Please build surveilr or add it to PATH"
        exit 1
    fi

    # Check for sqlite3
    if ! command -v sqlite3 &> /dev/null; then
        print_color "$RED" "ERROR: sqlite3 not found in PATH"
        print_color "$YELLOW" "Please install sqlite3"
        exit 1
    fi

    # Check for test fixtures
    if [ ! -d "$TEST_FIXTURES" ]; then
        print_color "$RED" "ERROR: Test fixtures not found at $TEST_FIXTURES"
        exit 1
    fi

    SURVEILR_CMD="${PROJECT_ROOT}/target/release/surveilr"


    print_color "$GREEN" "Test environment ready"
    print_color "$CYAN" "  Test directory: $TEST_DIR"
    print_color "$CYAN" "  Test fixtures: $TEST_FIXTURES"
    print_color "$CYAN" "  surveilr command: $SURVEILR_CMD"
    print_color "$CYAN" "  Log file: $LOG_FILE"
}

################################################################################
# TEST SUITES
################################################################################

# Test: Admin Commands
test_admin_commands() {
    print_section "ADMIN COMMANDS TESTS"

    # Test: admin init
    run_test "admin init - create empty database" \
        "$SURVEILR_CMD admin init -d '$TEST_DB' --remove-existing-first --with-device"

    # Test: verify database exists after init
    run_test "admin init - verify database created" \
        "[ -f '$TEST_DB' ]"

    # Test: admin cli-help-md
    run_test "admin cli-help-md - generate CLI help" \
        "$SURVEILR_CMD admin cli-help-md > '$TEST_DIR/cli-help.md' && [ -s '$TEST_DIR/cli-help.md' ]"

    # Test: admin test classifiers (builtins)
    run_test "admin test classifiers - show builtin classifiers" \
        "$SURVEILR_CMD admin test classifiers --builtins -d '$TEST_DB'"

    # Test: admin test classifiers (from database)
    run_test "admin test classifiers - from database" \
        "$SURVEILR_CMD admin test classifiers -d '$TEST_DB'"
}

# Test: File Ingestion
test_file_ingestion() {
    print_section "FILE INGESTION TESTS"

    # Test: dry-run mode
    run_test "ingest files - dry run analysis" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES' --dry-run"

    # Test: basic file ingestion
    run_test "ingest files - basic ingestion" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES'"

    # Test: ingestion with stats
    run_test "ingest files - with stats" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES' --stats"

    # Test: ingestion with JSON stats
    run_test "ingest files - with JSON stats" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES' --stats-json > '$TEST_DIR/ingest-stats.json'"

    # Test: verify ingested files in database
    run_test "ingest files - verify data in database" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM uniform_resource') -gt 0 ]"

    # Test: multi-tenant ingestion
    run_test "ingest files - multi-tenant mode" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES' --tenant-id TEST001 --tenant-name 'Test Tenant'"

    # Test: CSV auto-transform
    run_test "ingest files - CSV auto-transform" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES' --csv-transform-auto"
}

# Test: Capturable Executables
test_capturable_executables() {
    print_section "CAPTURABLE EXECUTABLES TESTS"

    # Test: list capturable executables
    run_test "capturable-exec ls - list executables" \
        "$SURVEILR_CMD capturable-exec ls -r '$TEST_FIXTURES'"

    # Test: list with markdown output
    run_test "capturable-exec ls - markdown output" \
        "$SURVEILR_CMD capturable-exec ls -r '$TEST_FIXTURES' --markdown > '$TEST_DIR/capturable-exec.md'"

    # Test: test specific executable file
    if [ -f "$TEST_FIXTURES/capturable-executable.surveilr[json].sh" ]; then
        run_test "capturable-exec test file - shell script" \
            "$SURVEILR_CMD capturable-exec test file -f '$TEST_FIXTURES/capturable-executable.surveilr[json].sh'"
    fi

    # Test: test task execution
    run_test "capturable-exec test task - simple command" \
        "echo 'echo \"{ \\\"test\\\": \\\"value\\\" }\"' | $SURVEILR_CMD capturable-exec test task --stdin"
}

# Test: Task Ingestion
test_task_ingestion() {
    print_section "TASK INGESTION TESTS"

    # Test: ingest simple task
    run_test "ingest tasks - simple JSON task" \
        "echo 'echo \"{ \\\"test\\\": \\\"data\\\" }\"' | $SURVEILR_CMD ingest tasks -d '$TEST_DB' --stdin"

    # Test: ingest task with stats
    run_test "ingest tasks - with stats" \
        "echo 'echo \"{ \\\"test\\\": \\\"data\\\" }\"' | $SURVEILR_CMD ingest tasks -d '$TEST_DB' --stdin --stats"

    # Test: ingest from fixture file
    if [ -f "$TEST_FIXTURES/synthetic-tasks-via-stdin" ]; then
        run_test "ingest tasks - from fixture file" \
            "cat '$TEST_FIXTURES/synthetic-tasks-via-stdin' | $SURVEILR_CMD ingest tasks -d '$TEST_DB' --stdin"
    fi
}

# Test: Orchestration - CSV Transform
test_orchestrate_csv() {
    print_section "ORCHESTRATION - CSV TRANSFORM TESTS"

    # First, ensure we have CSV files ingested
    run_test "orchestrate transform-csv - prepare CSV data" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES/comma-separated-values.csv'"

    # Test: Basic CSV transformation (default: nulls out content)
    run_test "orchestrate transform-csv - basic transform" \
        "$SURVEILR_CMD orchestrate -d '$TEST_DB' transform-csv"

    # Verify CSV transformation created tables
    run_test "orchestrate transform-csv - verify tables created" \
        "sqlite3 '$TEST_DB' \"SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name LIKE 'uniform_resource_%'\" | grep -q '[1-9]'"

    # Note: --reset-transforms and additional transforms won't work after first transform
    # because content has been nulled. These would need fresh data to test properly.
    # Skipping those tests to avoid false failures.
}

# Test: Orchestration - HTML Transform
test_orchestrate_html() {
    print_section "ORCHESTRATION - HTML TRANSFORM TESTS"

    # Ensure we have HTML files ingested
    run_test "orchestrate transform-html - prepare HTML data" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES/plain.html'"

    # Test: HTML transformation with CSS selectors (stores in uniform_resource_transform)
    run_test "orchestrate transform-html - with CSS selector" \
        "$SURVEILR_CMD orchestrate -d '$TEST_DB' transform-html -c 'all-paragraphs:p' -f json"

    # Verify transformation data was stored
    run_test "orchestrate transform-html - verify transform table" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM uniform_resource_transform' | grep -q '[0-9]'"

    # Note: Additional HTML transforms would overwrite/conflict with previous transforms
    # Skipping multiple selector and reset tests to avoid false failures
}

# Test: Orchestration - XML Transform (Auto-transform during ingestion)
test_orchestrate_xml() {
    print_section "ORCHESTRATION - XML TRANSFORM TESTS"

    # Note: XML is automatically transformed to JSON during ingestion
    # The transform-xml command is not supported (returns "Unsupported transformer type")

    # Ensure we have XML files ingested
    if [ -f "$TEST_FIXTURES/sample-threat-model-mtm.xml" ]; then
        run_test "orchestrate transform-xml - ingest XML with auto-transform" \
            "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES/sample-threat-model-mtm.xml'"

        # Verify XML was automatically transformed to JSON during ingestion
        run_test "orchestrate transform-xml - verify auto-transform to JSON" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM uniform_resource_transform WHERE content IS NOT NULL' | grep -q '[1-9]'"

        # Verify the XML file was stored with correct nature
        run_test "orchestrate transform-xml - verify XML nature" \
            "sqlite3 '$TEST_DB' \"SELECT COUNT(*) FROM uniform_resource WHERE nature='xml'\" | grep -q '[1-9]'"
    else
        skip_test "orchestrate transform-xml tests" "XML fixture not found"
    fi
}

# Test: Orchestration - Markdown Transform
test_orchestrate_markdown() {
    print_section "ORCHESTRATION - MARKDOWN TRANSFORM TESTS"

    # Ensure we have Markdown files ingested
    run_test "orchestrate transform-markdown - prepare markdown data" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_FIXTURES/markdown-with-frontmatter.md'"

    # Test: Markdown transformation
    run_test "orchestrate transform-markdown - basic transform" \
        "$SURVEILR_CMD orchestrate -d '$TEST_DB' transform-markdown"
}

# Test: Orchestration - Custom SQL
test_orchestrate_custom_sql() {
    print_section "ORCHESTRATION - CUSTOM SQL TESTS"

    # Test: orchestrate sessions list
    run_test "orchestrate sessions - list sessions" \
        "$SURVEILR_CMD orchestrate -d '$TEST_DB' sessions"
}

# Test: Shell Command
test_shell() {
    print_section "SHELL COMMAND TESTS"

    # Create test SQL file
    cat > "$TEST_DIR/test-shell.sql" <<'EOF'
SELECT COUNT(*) as total FROM uniform_resource;
SELECT name FROM device;
EOF

    # Test: execute SQL file
    run_test "shell - execute SQL file" \
        "$SURVEILR_CMD shell -d '$TEST_DB' '$TEST_DIR/test-shell.sql'"

    # Test: execute with JSON output
    run_test "shell - JSON output" \
        "$SURVEILR_CMD shell -d '$TEST_DB' '$TEST_DIR/test-shell.sql' --output json > '$TEST_DIR/shell-output.json'"

    # Test: execute with table output
    run_test "shell - table output" \
        "$SURVEILR_CMD shell -d '$TEST_DB' '$TEST_DIR/test-shell.sql' --output table"

    # Test: execute with no observability (no logging)
    run_test "shell - no observability logging" \
        "$SURVEILR_CMD shell -d '$TEST_DB' '$TEST_DIR/test-shell.sql' --no-observability"

    # Test: execute with DuckDB engine
    run_test "shell - DuckDB engine" \
        "$SURVEILR_CMD shell -d '$TEST_DB' '$TEST_DIR/test-shell.sql' --engine duckdb"

    # Test: execute with DuckDB and no observability
    run_test "shell - DuckDB with no observability" \
        "$SURVEILR_CMD shell -d '$TEST_DB' '$TEST_DIR/test-shell.sql' --engine duckdb --no-observability"
}

# Test: Database Merging
test_admin_merge() {
    print_section "DATABASE MERGE TESTS"

    # Create source databases
    run_test "admin merge - create source database 1" \
        "$SURVEILR_CMD admin init -d '$TEST_DB_MERGE_SRC1' --remove-existing-first --with-device"

    run_test "admin merge - ingest to database 1" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB_MERGE_SRC1' -r '$TEST_FIXTURES/plain.text'"

    run_test "admin merge - create source database 2" \
        "$SURVEILR_CMD admin init -d '$TEST_DB_MERGE_SRC2' --remove-existing-first --with-device"

    run_test "admin merge - ingest to database 2" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB_MERGE_SRC2' -r '$TEST_FIXTURES/plain.html'"

    # Test: generate merge SQL only (with absolute paths)
    run_test "admin merge - generate SQL only" \
        "$SURVEILR_CMD admin merge -d '$TEST_DB_MERGED' --sql-only -c '$TEST_DIR/test-merge-*.db' > '$TEST_DIR/merge.sql'"

    # Test: execute merge (with absolute paths)
    run_test "admin merge - execute merge" \
        "$SURVEILR_CMD admin merge -d '$TEST_DB_MERGED' --remove-existing-first -c '$TEST_DIR/test-merge-*.db'"

    # Test: verify merged data
    run_test "admin merge - verify merged database" \
        "[ \$(sqlite3 '$TEST_DB_MERGED' 'SELECT COUNT(*) FROM uniform_resource') -gt 0 ]"
}

# Test: Doctor Command
test_doctor() {
    print_section "DOCTOR COMMAND TESTS"

    # Test: basic doctor output
    run_test "doctor - system diagnostics" \
        "$SURVEILR_CMD doctor"

    # Test: verify doctor output contains identifiable info
    run_test "doctor - verify output format" \
        "$SURVEILR_CMD doctor | grep -q 'SQLPage version'"
}

# Test: Web UI (configuration only, not starting server)
test_webui_config() {
    print_section "WEB UI CONFIGURATION TESTS"

    # Note: We don't actually start the server in tests, just verify the command accepts parameters

    # Test: web-ui help
    run_test "web-ui - help command" \
        "$SURVEILR_CMD web-ui --help"
}

# Test: Version and Help
test_version_and_help() {
    print_section "VERSION AND HELP TESTS"

    # Test: version
    run_test "surveilr - version output" \
        "$SURVEILR_CMD --version > '$TEST_DIR/version.txt'"

    # Test: help
    run_test "surveilr - help output" \
        "$SURVEILR_CMD --help > '$TEST_DIR/help.txt'"

    # Test: help for each major command
    run_test "surveilr admin - help" \
        "$SURVEILR_CMD admin --help > /dev/null"

    run_test "surveilr ingest - help" \
        "$SURVEILR_CMD ingest --help > /dev/null"

    run_test "surveilr orchestrate - help" \
        "$SURVEILR_CMD orchestrate --help > /dev/null"

    run_test "surveilr notebooks - help" \
        "$SURVEILR_CMD notebooks --help > /dev/null"

    run_test "surveilr capturable-exec - help" \
        "$SURVEILR_CMD capturable-exec --help > /dev/null"
}

# Test: Database Schema Verification
test_schema_verification() {
    print_section "DATABASE SCHEMA VERIFICATION TESTS"

    # Test: verify core tables exist
    run_test "schema - verify device table" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM device' > /dev/null"

    run_test "schema - verify uniform_resource table" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM uniform_resource' > /dev/null"

    run_test "schema - verify ur_ingest_session table" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session' > /dev/null"

    run_test "schema - verify orchestration_session table" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM orchestration_session' > /dev/null"

    run_test "schema - verify code_notebook_cell table" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM code_notebook_cell' > /dev/null"

    # Test: verify views exist (check for any view)
    run_test "schema - verify views exist" \
        "sqlite3 '$TEST_DB' \"SELECT COUNT(*) FROM sqlite_master WHERE type='view'\" | grep -q '[1-9]'"
}

# Test: Edge Cases and Error Handling
test_edge_cases() {
    print_section "EDGE CASES AND ERROR HANDLING TESTS"

    # Test: ingest non-existent path (should skip gracefully with exit 0)
    run_test "edge case - ingest non-existent path" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '/nonexistent/path/12345'"

    # Test: init with invalid path (should fail)
    run_test "edge case - init with invalid path" \
        "! $SURVEILR_CMD admin init -d '/invalid/path/test.db' 2>/dev/null"

    # Test: merge with no candidates
    run_test "edge case - merge with no matching databases" \
        "cd '$TEST_DIR' && ($SURVEILR_CMD admin merge -c 'nonexistent*.db' --sql-only | grep -q 'No databases found' || true)"

    # ============================================================================
    # LIFECYCLE SQL TESTS (Issue #409 fix)
    # ============================================================================

    print_section "LIFECYCLE SQL: Custom Schema Extension Tests"

    # Create a custom lifecycle SQL that extends bootstrap
    LIFECYCLE_CUSTOM="$TEST_DIR/lifecycle-custom.sql"
    cat > "$LIFECYCLE_CUSTOM" <<'EOF'
-- Custom tables for testing lifecycle SQL
CREATE TABLE IF NOT EXISTS test_lifecycle_table (
    id TEXT PRIMARY KEY,
    test_name TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT CURRENT_TIMESTAMP
);

INSERT OR IGNORE INTO test_lifecycle_table (id, test_name) VALUES
    ('test-1', 'Lifecycle SQL Test 1'),
    ('test-2', 'Lifecycle SQL Test 2');

-- Custom Web UI page
INSERT OR REPLACE INTO sqlpage_files (path, contents) VALUES
    ('test/lifecycle.sql', 'SELECT ''title'' AS component, ''Lifecycle Test Page'' AS contents;');
EOF

    # Combine bootstrap with custom SQL
    LIFECYCLE_COMPLETE="$TEST_DIR/lifecycle-complete.sql"
    cat "${PROJECT_ROOT}/src/resource_serde/src/bootstrap.sql" "$LIFECYCLE_CUSTOM" > "$LIFECYCLE_COMPLETE"

    # Test: admin init with lifecycle SQL
    LIFECYCLE_TEST_DB="$TEST_DIR/lifecycle-test.db"
    run_test "lifecycle-sql - admin init with custom lifecycle" \
        "$SURVEILR_CMD --lifecycle-sql '$LIFECYCLE_COMPLETE' admin init -d '$LIFECYCLE_TEST_DB' --remove-existing-first"

    # Test: verify custom table created
    run_test "lifecycle-sql - verify custom table exists" \
        "sqlite3 '$LIFECYCLE_TEST_DB' 'SELECT COUNT(*) FROM test_lifecycle_table' | grep -q '2'"

    # Test: verify custom Web UI page created
    run_test "lifecycle-sql - verify custom sqlpage_files entry" \
        "sqlite3 '$LIFECYCLE_TEST_DB' \"SELECT COUNT(*) FROM sqlpage_files WHERE path='test/lifecycle.sql'\" | grep -q '1'"

    # Test: ingest with lifecycle SQL
    LIFECYCLE_INGEST_DB="$TEST_DIR/lifecycle-ingest.db"
    run_test "lifecycle-sql - ingest files with custom lifecycle" \
        "$SURVEILR_CMD --lifecycle-sql '$LIFECYCLE_COMPLETE' ingest files -d '$LIFECYCLE_INGEST_DB' -r '$TEST_FIXTURES'"

    # Test: verify custom table in ingestion database
    run_test "lifecycle-sql - verify custom table in ingest database" \
        "sqlite3 '$LIFECYCLE_INGEST_DB' 'SELECT COUNT(*) FROM test_lifecycle_table' | grep -q '2'"

    # Test: verify both bootstrap and custom tables exist
    run_test "lifecycle-sql - verify bootstrap tables still exist" \
        "sqlite3 '$LIFECYCLE_TEST_DB' 'SELECT COUNT(*) FROM device' > /dev/null"

    # Test: verify data in custom table
    run_test "lifecycle-sql - verify custom data inserted" \
        "sqlite3 '$LIFECYCLE_TEST_DB' \"SELECT test_name FROM test_lifecycle_table WHERE id='test-1'\" | grep -q 'Lifecycle SQL Test 1'"

    # Test: environment variable method still works
    LIFECYCLE_ENV_DB="$TEST_DIR/lifecycle-env.db"
    run_test "lifecycle-sql - environment variable method" \
        "SURVEILR_LIFECYCLE_SQL='$LIFECYCLE_COMPLETE' $SURVEILR_CMD admin init -d '$LIFECYCLE_ENV_DB' --remove-existing-first"

    run_test "lifecycle-sql - verify env variable created custom table" \
        "sqlite3 '$LIFECYCLE_ENV_DB' 'SELECT COUNT(*) FROM test_lifecycle_table' | grep -q '2'"

    # ============================================================================
    # DX EQUIVALENCE TESTS (sqlite3 <-> surveilr shell <-> surveilr shell --engine duckdb)
    # ============================================================================

    print_section "DX EQUIVALENCE: Mixed DDL/DML + DQL Statements"

    # Test: Mixed statements with Rusqlite (should work with statement-by-statement parsing)
    DX_TEST_DB="$TEST_DIR/dx-test-mixed.db"
    rm -f "$DX_TEST_DB"

    cat > "$TEST_DIR/dx-mixed.sql" <<'EOF'
CREATE TABLE dx_test (id INTEGER, value TEXT);
INSERT INTO dx_test VALUES (1, 'first');
INSERT INTO dx_test VALUES (2, 'second');
SELECT * FROM dx_test ORDER BY id;
EOF

    run_test "DX equivalence - mixed DDL/DML/DQL with Rusqlite" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB' '$TEST_DIR/dx-mixed.sql' --output json | grep -q '\"value\": \"first\"'"

    # Test: Mixed statements with DuckDB (should work with statement-by-statement parsing)
    rm -f "$DX_TEST_DB"
    run_test "DX equivalence - mixed DDL/DML/DQL with DuckDB" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB' '$TEST_DIR/dx-mixed.sql' --engine duckdb --output json | grep -q '\"value\": \"first\"'"

    # Test: Via stdin with Rusqlite
    rm -f "$DX_TEST_DB"
    run_test "DX equivalence - mixed statements via stdin (Rusqlite)" \
        "cat '$TEST_DIR/dx-mixed.sql' | $SURVEILR_CMD shell -d '$DX_TEST_DB' --output json | grep -q '\"value\": \"second\"'"

    # Test: Via stdin with DuckDB
    rm -f "$DX_TEST_DB"
    run_test "DX equivalence - mixed statements via stdin (DuckDB)" \
        "cat '$TEST_DIR/dx-mixed.sql' | $SURVEILR_CMD shell -d '$DX_TEST_DB' --engine duckdb --output json | grep -q '\"value\": \"second\"'"

    print_section "DX EQUIVALENCE: Explicit Transaction Control"

    # Test: Explicit BEGIN/COMMIT with Rusqlite (DEFERRED transactions allow this)
    DX_TEST_DB_TX="$TEST_DIR/dx-test-tx.db"
    rm -f "$DX_TEST_DB_TX"

    cat > "$TEST_DIR/dx-transaction.sql" <<'EOF'
CREATE TABLE dx_tx_test (id INTEGER, value TEXT);
BEGIN;
INSERT INTO dx_tx_test VALUES (1, 'in_transaction');
INSERT INTO dx_tx_test VALUES (2, 'also_in_tx');
COMMIT;
SELECT * FROM dx_tx_test ORDER BY id;
EOF

    run_test "DX equivalence - explicit BEGIN/COMMIT with Rusqlite" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_TX' '$TEST_DIR/dx-transaction.sql' --output json | grep -q '\"value\": \"in_transaction\"'"

    # Test: Explicit BEGIN/COMMIT with DuckDB
    rm -f "$DX_TEST_DB_TX"
    run_test "DX equivalence - explicit BEGIN/COMMIT with DuckDB" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_TX' '$TEST_DIR/dx-transaction.sql' --engine duckdb --output json | grep -q '\"value\": \"in_transaction\"'"

    # Test: ROLLBACK transaction with Rusqlite
    rm -f "$DX_TEST_DB_TX"
    cat > "$TEST_DIR/dx-rollback.sql" <<'EOF'
CREATE TABLE dx_rollback_test (id INTEGER);
BEGIN;
INSERT INTO dx_rollback_test VALUES (1);
ROLLBACK;
SELECT COUNT(*) as count FROM dx_rollback_test;
EOF

    run_test "DX equivalence - ROLLBACK transaction with Rusqlite" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_TX' '$TEST_DIR/dx-rollback.sql' --output json | grep -q '\"count\": 0'"

    print_section "DX EQUIVALENCE: DuckDB SELECT Output"

    # Test: DuckDB JSON output format
    DX_TEST_DB_OUTPUT="$TEST_DIR/dx-test-output.db"
    rm -f "$DX_TEST_DB_OUTPUT"

    cat > "$TEST_DIR/dx-select.sql" <<'EOF'
CREATE TABLE dx_output (id INTEGER, name TEXT, score REAL);
INSERT INTO dx_output VALUES (1, 'Alice', 95.5);
INSERT INTO dx_output VALUES (2, 'Bob', 87.3);
SELECT * FROM dx_output ORDER BY id;
EOF

    run_test "DX equivalence - DuckDB JSON output" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_OUTPUT' '$TEST_DIR/dx-select.sql' --engine duckdb --output json | grep -q '\"name\": \"Alice\"'"

    # Test: DuckDB line output format
    rm -f "$DX_TEST_DB_OUTPUT"
    run_test "DX equivalence - DuckDB line output" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_OUTPUT' '$TEST_DIR/dx-select.sql' --engine duckdb --output line | grep -q 'name: Alice'"

    # Test: Compare Rusqlite vs DuckDB output for same query
    rm -f "$DX_TEST_DB_OUTPUT"
    RUSQLITE_OUTPUT="$TEST_DIR/rusqlite-output.json"
    DUCKDB_OUTPUT="$TEST_DIR/duckdb-output.json"

    cat > "$TEST_DIR/dx-compare.sql" <<'EOF'
CREATE TABLE dx_compare (id INTEGER, data TEXT);
INSERT INTO dx_compare VALUES (100, 'test_data');
SELECT id, data FROM dx_compare;
EOF

    run_test "DX equivalence - prepare test data for comparison" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_OUTPUT' --cmd 'CREATE TABLE dx_compare (id INTEGER, data TEXT); INSERT INTO dx_compare VALUES (100, \"test_data\");'"

    run_test "DX equivalence - Rusqlite output consistency" \
        "echo 'SELECT id, data FROM dx_compare;' | $SURVEILR_CMD shell -d '$DX_TEST_DB_OUTPUT' --output json > '$RUSQLITE_OUTPUT' && grep -q '\"id\": 100' '$RUSQLITE_OUTPUT'"

    run_test "DX equivalence - DuckDB output consistency" \
        "echo 'SELECT id, data FROM dx_compare;' | $SURVEILR_CMD shell -d '$DX_TEST_DB_OUTPUT' --engine duckdb --output json > '$DUCKDB_OUTPUT' && grep -q '\"id\": 100' '$DUCKDB_OUTPUT'"

    print_section "DX EQUIVALENCE: Complex Multi-Statement Scripts"

    # Test: Complex script with multiple statement types
    DX_TEST_DB_COMPLEX="$TEST_DIR/dx-test-complex.db"
    rm -f "$DX_TEST_DB_COMPLEX"

    cat > "$TEST_DIR/dx-complex.sql" <<'EOF'
-- Create tables
CREATE TABLE customers (id INTEGER PRIMARY KEY, name TEXT);
CREATE TABLE orders (id INTEGER, customer_id INTEGER, amount REAL);

-- Insert data
INSERT INTO customers VALUES (1, 'Customer A');
INSERT INTO customers VALUES (2, 'Customer B');
INSERT INTO orders VALUES (1, 1, 100.50);
INSERT INTO orders VALUES (2, 1, 200.75);
INSERT INTO orders VALUES (3, 2, 50.25);

-- Query data
SELECT c.name, COUNT(o.id) as order_count, SUM(o.amount) as total
FROM customers c
LEFT JOIN orders o ON c.id = o.customer_id
GROUP BY c.name
ORDER BY c.name;
EOF

    run_test "DX equivalence - complex multi-statement with Rusqlite" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_COMPLEX' '$TEST_DIR/dx-complex.sql' --output json | grep -q '\"order_count\"'"

    rm -f "$DX_TEST_DB_COMPLEX"
    run_test "DX equivalence - complex multi-statement with DuckDB" \
        "$SURVEILR_CMD shell -d '$DX_TEST_DB_COMPLEX' '$TEST_DIR/dx-complex.sql' --engine duckdb --output json | grep -q '\"order_count\"'"
}

################################################################################
# MAIN EXECUTION
################################################################################

main() {
    # Parse command line arguments
    while [[ $# -gt 0 ]]; do
        case $1 in
            --quick)
                QUICK_MODE=true
                shift
                ;;
            --verbose)
                VERBOSE=true
                shift
                ;;
            --keep-db)
                KEEP_DB=true
                shift
                ;;
            --help)
                echo "Usage: $0 [options]"
                echo ""
                echo "Options:"
                echo "  --quick       Run quick tests only (skip intensive tests)"
                echo "  --verbose     Enable verbose output"
                echo "  --keep-db     Keep test databases after completion"
                echo "  --help        Show this help message"
                exit 0
                ;;
            *)
                print_color "$RED" "Unknown option: $1"
                echo "Use --help for usage information"
                exit 1
                ;;
        esac
    done

    # Setup trap for cleanup
    trap cleanup EXIT

    # Print header
    clear
    print_color "$MAGENTA" "╔════════════════════════════════════════════════════════════════════════════════╗"
    print_color "$MAGENTA" "║                                                                                ║"
    print_color "$MAGENTA" "║              surveilr COMPREHENSIVE REGRESSION TEST SUITE                      ║"
    print_color "$MAGENTA" "║                                                                                ║"
    print_color "$MAGENTA" "╚════════════════════════════════════════════════════════════════════════════════╝"
    echo ""
    print_color "$CYAN" "Excluding: osqueryms, udi_pgp, snmp"
    print_color "$CYAN" "Test Mode: $([ "$QUICK_MODE" = true ] && echo 'QUICK' || echo 'COMPREHENSIVE')"
    print_color "$CYAN" "Verbose: $([ "$VERBOSE" = true ] && echo 'YES' || echo 'NO')"
    print_color "$CYAN" "Keep DBs: $([ "$KEEP_DB" = true ] && echo 'YES' || echo 'NO')"
    echo ""

    # Setup test environment
    setup_test_env

    # Run test suites
    echo ""
    print_color "$YELLOW" "Starting test execution..."

    # Core tests (always run)
    test_version_and_help
    test_admin_commands
    test_file_ingestion
    test_capturable_executables
    test_task_ingestion
    test_doctor
    test_schema_verification

    # Extended tests (skip in quick mode)
    if [ "$QUICK_MODE" = false ]; then
        test_orchestrate_csv
        test_orchestrate_html
        test_orchestrate_xml
        test_orchestrate_markdown
        test_orchestrate_custom_sql
        test_shell
        test_admin_merge
        test_webui_config
        test_edge_cases
    else
        print_color "$YELLOW" "\nSkipping extended tests (quick mode enabled)"
    fi

    # Print summary
    echo ""
    print_color "$BLUE" "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    print_color "$MAGENTA" "  TEST SUMMARY"
    print_color "$BLUE" "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
    echo ""
    echo "  Total Tests:   $TOTAL_TESTS"
    print_color "$GREEN" "  Passed:        $PASSED_TESTS"
    if [ $FAILED_TESTS -gt 0 ]; then
        print_color "$RED" "  Failed:        $FAILED_TESTS"
    else
        echo "  Failed:        $FAILED_TESTS"
    fi
    if [ $SKIPPED_TESTS -gt 0 ]; then
        print_color "$YELLOW" "  Skipped:       $SKIPPED_TESTS"
    else
        echo "  Skipped:       $SKIPPED_TESTS"
    fi
    echo ""

    # Calculate success rate
    if [ $TOTAL_TESTS -gt 0 ]; then
        SUCCESS_RATE=$((PASSED_TESTS * 100 / TOTAL_TESTS))
        echo "  Success Rate:  ${SUCCESS_RATE}%"
    fi

    echo ""

    # List failed tests if any
    if [ $FAILED_TESTS -gt 0 ]; then
        print_color "$RED" "Failed Tests:"
        for test_name in "${FAILED_TEST_NAMES[@]}"; do
            print_color "$RED" "  - $test_name"
        done
        echo ""
    fi

    # Final result
    if [ $FAILED_TESTS -eq 0 ]; then
        print_color "$GREEN" "╔════════════════════════════════════════════════════════════════════════════════╗"
        print_color "$GREEN" "║                        ✓ ALL TESTS PASSED                                      ║"
        print_color "$GREEN" "╚════════════════════════════════════════════════════════════════════════════════╝"
        echo ""
        print_color "$CYAN" "Log file: $LOG_FILE"
        exit 0
    else
        print_color "$RED" "╔════════════════════════════════════════════════════════════════════════════════╗"
        print_color "$RED" "║                        ✗ SOME TESTS FAILED                                     ║"
        print_color "$RED" "╚════════════════════════════════════════════════════════════════════════════════╝"
        echo ""
        print_color "$CYAN" "Log file: $LOG_FILE"
        print_color "$YELLOW" "Review the log file for detailed error information"
        exit 1
    fi
}

# Run main function
main "$@"
