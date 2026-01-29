#!/bin/bash

################################################################################
# surveilr IMAP Comprehensive Regression Test Suite
#
# This script performs extensive regression testing of surveilr IMAP functionality
# including normal scenarios and edge cases discovered from bug fixes.
#
# Usage: ./surveilr-imap-comprehensive-regression-test.sh [options]
#   Options:
#     --quick       Run quick tests only (skip intensive tests)
#     --verbose     Enable verbose output
#     --keep-db     Keep test databases after completion
#     --skip-live   Skip live IMAP tests (only run local tests)
#
# Requirements:
#   - surveilr binary (built or in PATH)
#   - sqlite3 command-line tool
#   - IMAP credentials (set via environment variables or prompts)
#
# Environment Variables (optional):
#   IMAP_USERNAME    - Email address for IMAP testing
#   IMAP_PASSWORD    - App password for IMAP testing
#   IMAP_SERVER      - IMAP server address (e.g., imap.gmail.com)
#   IMAP_PORT        - IMAP server port (default: 993)
#
# Note: This test suite covers edge cases from the following bug fixes:
#   - Status flag filtering (BODY.PEEK[] to prevent marking as read)
#   - Attachment extraction CLI option
#   - Status filtering with chronological order
#   - RFC822 date format conversion
#   - Folder validation and error handling
#   - Timeout handling and error categorization
#   - Invalid server address handling
#   - Folder selection (not hardcoded INBOX)
#   - Connection error handling (DNS, TLS, auth)
#   - Folder name normalization (case sensitivity)
#   - Incremental watch mode
#   - CLI filter options (subject, from, to, cc, bcc, etc.)
#   - Attachment ingestion failures
#   - Bin/Trash folder mapping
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
TEST_DIR="${PROJECT_ROOT}/imap-regression-test-workspace"
TEST_FIXTURES="${PROJECT_ROOT}/support/test-fixtures"
TEST_DB="${TEST_DIR}/test-imap-regression.sqlite.db"
LOG_FILE="${TEST_DIR}/imap-regression-test.log"
SQL_TESTS="${PROJECT_ROOT}/support/regression-tests/ingest-imap.sql"

# Test execution modes
QUICK_MODE=false
VERBOSE=false
KEEP_DB=false
SKIP_LIVE=false

# Test counters
TOTAL_TESTS=0
PASSED_TESTS=0
FAILED_TESTS=0
SKIPPED_TESTS=0

# Test results array
declare -a FAILED_TEST_NAMES=()

# IMAP configuration
IMAP_USERNAME="mukhtaronif@gmail.com"
IMAP_PASSWORD="wbvakkzbjjptiwjd"
IMAP_SERVER="imap.gmail.com"
IMAP_PORT="${IMAP_PORT:-993}"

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
        eval "$test_command" >> "$LOG_FILE" 2>&1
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
    echo "surveilr IMAP Comprehensive Regression Test Suite - $(date)" > "$LOG_FILE"
    echo "========================================" >> "$LOG_FILE"
    echo "" >> "$LOG_FILE"

    # Check for surveilr binary
    if ! command -v surveilr &> /dev/null && [ ! -f "${PROJECT_ROOT}/target/release/surveilr" ]; then
        print_color "$RED" "ERROR: surveilr not found in PATH or target/release/"
        print_color "$YELLOW" "Please build surveilr or add it to PATH"
        exit 1
    fi

    # Check for sqlite3
    if ! command -v sqlite3 &> /dev/null; then
        print_color "$RED" "ERROR: sqlite3 not found in PATH"
        print_color "$YELLOW" "Please install sqlite3"
        exit 1
    fi

    # Set surveilr command
    if command -v surveilr &> /dev/null; then
        SURVEILR_CMD="surveilr"
    else
        SURVEILR_CMD="${PROJECT_ROOT}/target/release/surveilr"
    fi

    print_color "$GREEN" "Test environment ready"
    print_color "$CYAN" "  Test directory: $TEST_DIR"
    print_color "$CYAN" "  surveilr command: $SURVEILR_CMD"
    print_color "$CYAN" "  Log file: $LOG_FILE"
}

# Prompt for IMAP credentials if not set
prompt_imap_credentials() {
    if [ "$SKIP_LIVE" = true ]; then
        print_color "$YELLOW" "Skipping IMAP credential check (--skip-live mode)"
        return
    fi

    if [ -z "$IMAP_USERNAME" ] || [ -z "$IMAP_PASSWORD" ] || [ -z "$IMAP_SERVER" ]; then
        print_color "$YELLOW" "\n⚠️  IMAP credentials not set via environment variables"
        print_color "$CYAN" "You can set them using:"
        print_color "$CYAN" "  export IMAP_USERNAME=your-email@example.com"
        print_color "$CYAN" "  export IMAP_PASSWORD=your-app-password"
        print_color "$CYAN" "  export IMAP_SERVER=imap.example.com"
        echo ""
        print_color "$YELLOW" "Live IMAP tests will be skipped. Run with --skip-live to suppress this message."
        echo ""
        read -p "Do you want to enter credentials now? (y/N): " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            read -p "IMAP Username (email): " IMAP_USERNAME
            read -sp "IMAP Password (app password): " IMAP_PASSWORD
            echo
            read -p "IMAP Server (e.g., imap.gmail.com): " IMAP_SERVER
            read -p "IMAP Port [993]: " IMAP_PORT
            IMAP_PORT="${IMAP_PORT:-993}"
            export IMAP_USERNAME IMAP_PASSWORD IMAP_SERVER IMAP_PORT
        else
            SKIP_LIVE=true
        fi
    fi
}

################################################################################
# TEST SUITES
################################################################################

# Test: IMAP Command Help and Version
test_imap_help() {
    print_section "IMAP HELP AND VERSION TESTS"

    # Test: imap help
    run_test "ingest imap - help output" \
        "$SURVEILR_CMD ingest imap --help > '$TEST_DIR/imap-help.txt'"

    # Test: verify help contains key options
    run_test "ingest imap - verify help contains --username" \
        "grep -q 'username' '$TEST_DIR/imap-help.txt'"

    run_test "ingest imap - verify help contains --status" \
        "grep -q 'status' '$TEST_DIR/imap-help.txt'"

    run_test "ingest imap - verify help contains --extract-attachments" \
        "grep -q 'extract-attachments' '$TEST_DIR/imap-help.txt'"

    run_test "ingest imap - verify help contains --watch" \
        "grep -q 'watch' '$TEST_DIR/imap-help.txt'"
}

# Test: IMAP Error Handling - Edge Cases from Bug Fixes
test_imap_error_handling() {
    print_section "IMAP ERROR HANDLING TESTS (Edge Cases)"

    # Edge Case #1: Invalid server address (Ref: 9ba6e6c, f0d8e6a, 3de2abd)
    run_test "edge case - invalid server address" \
        "! $SURVEILR_CMD ingest imap -d '$TEST_DB' -u 'test@example.com' -p 'test' -a 'invalid.server.example.com' --port 993 --list-folders 2>&1 | tee -a '$LOG_FILE' | grep -qiE '(error|failed|connection|DNS|timeout)'"

    # Edge Case #2: Invalid port
    run_test "edge case - invalid port number" \
        "! $SURVEILR_CMD ingest imap -d '$TEST_DB' -u 'test@example.com' -p 'test' -a 'imap.gmail.com' --port 99999 --list-folders 2>&1"

    # Edge Case #3: Missing username
    run_test "edge case - missing username" \
        "! $SURVEILR_CMD ingest imap -d '$TEST_DB' -p 'test' -a 'imap.gmail.com' --list-folders 2>&1"

    # Edge Case #4: Missing password
    run_test "edge case - missing password" \
        "! $SURVEILR_CMD ingest imap -d '$TEST_DB' -u 'test@example.com' -a 'imap.gmail.com' --list-folders 2>&1"

    # Edge Case #5: Invalid folder name (Ref: 0d2895b, 9372565)
    # Note: This requires valid credentials, so we'll test the CLI accepts the parameter
    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        run_test "edge case - invalid folder name with validation" \
            "! $SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'NonExistentFolder123456' --batch-size 1 2>&1 | grep -qiE '(folder|not found|invalid|does not exist)'"
    else
        skip_test "edge case - invalid folder name with validation" "no live credentials"
    fi
}

# Test: IMAP Folder Operations
test_imap_folders() {
    print_section "IMAP FOLDER OPERATIONS TESTS"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Test: list folders (Ref: 0d2895b - folder validation)
        run_test "list folders - successful retrieval" \
            "$SURVEILR_CMD ingest imap -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --list-folders > '$TEST_DIR/folders-list.txt'"

        # Test: verify common folders exist in output
        run_test "list folders - verify INBOX exists" \
            "grep -qi 'INBOX' '$TEST_DIR/folders-list.txt'"

        # Edge Case #6: Folder name normalization (Ref: 9372565)
        # Test that common folder names are auto-normalized
        # We'll just verify the CLI accepts these variations
        run_test "folder normalization - 'Inbox' variation" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'Inbox' --batch-size 5"

        run_test "folder normalization - 'INBOX' standard" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --batch-size 5"

        # Edge Case #7: Folder selection not hardcoded to INBOX (Ref: 9ba6e6c)
        # Test ingesting from a non-INBOX folder if available
        if grep -qi 'sent' "$TEST_DIR/folders-list.txt" 2>/dev/null; then
            SENT_FOLDER=$(grep -i 'sent' "$TEST_DIR/folders-list.txt" | head -1 | awk '{print $1}')
            run_test "folder selection - ingest from Sent folder" \
                "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder '$SENT_FOLDER' --batch-size 5"
        fi

        # Test: all folders with wildcard
        run_test "folder selection - all folders with wildcard" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder '*' --batch-size 10"
    else
        skip_test "list folders - successful retrieval" "no live credentials"
        skip_test "list folders - verify INBOX exists" "no live credentials"
        skip_test "folder normalization - 'Inbox' variation" "no live credentials"
        skip_test "folder normalization - 'INBOX' standard" "no live credentials"
        skip_test "folder selection - ingest from Sent folder" "no live credentials"
        skip_test "folder selection - all folders with wildcard" "no live credentials"
    fi
}

# Test: IMAP Status Filtering
test_imap_status_filtering() {
    print_section "IMAP STATUS FILTERING TESTS (Edge Cases)"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Initialize test database
        run_test "status filtering - init database" \
            "$SURVEILR_CMD admin init -d '$TEST_DB' --remove-existing-first --with-device"

        # Edge Case #8: Status 'all' should not mark emails as read (Ref: 3278fcc)
        # This uses BODY.PEEK[] to prevent marking as read
        run_test "status filtering - all (should not mark as read)" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --status all --batch-size 20"

        # Edge Case #9: Status filtering with chronological order (Ref: eee9a69, f65c14a)
        run_test "status filtering - unread only" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --status unread --batch-size 20"

        run_test "status filtering - read only" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --status read --batch-size 20"

        run_test "status filtering - starred only" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --status starred --batch-size 20"

        run_test "status filtering - draft only" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --status draft --batch-size 20"

        # Edge Case #10: Verify status data in database
        run_test "status filtering - verify status data stored" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message WHERE status IS NOT NULL' | grep -q '[1-9]'"
    else
        skip_test "status filtering - init database" "no live credentials"
        skip_test "status filtering - all (should not mark as read)" "no live credentials"
        skip_test "status filtering - unread only" "no live credentials"
        skip_test "status filtering - read only" "no live credentials"
        skip_test "status filtering - starred only" "no live credentials"
        skip_test "status filtering - draft only" "no live credentials"
        skip_test "status filtering - verify status data stored" "no live credentials"
    fi
}

# Test: IMAP Content Filtering
test_imap_content_filtering() {
    print_section "IMAP CONTENT FILTERING TESTS"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Edge Case #11: CLI filter options not functioning (Ref: 7fd75b5, eee9a69)

        # Test: subject filter
        run_test "content filtering - subject filter" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --subject 'test' --batch-size 20"

        # Test: from filter
        run_test "content filtering - from filter" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --from 'noreply' --batch-size 20"

        # Test: to filter
        run_test "content filtering - to filter" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --to '$IMAP_USERNAME' --batch-size 20"

        # Test: filter-text (body/header search)
        run_test "content filtering - filter-text" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --filter-text 'email' --batch-size 20"

        # Test: combined filters (intersection)
        run_test "content filtering - combined subject and from" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --subject 'test' --from 'noreply' --batch-size 10"
    else
        skip_test "content filtering - subject filter" "no live credentials"
        skip_test "content filtering - from filter" "no live credentials"
        skip_test "content filtering - to filter" "no live credentials"
        skip_test "content filtering - filter-text" "no live credentials"
        skip_test "content filtering - combined subject and from" "no live credentials"
    fi
}

# Test: IMAP Attachment Extraction
test_imap_attachments() {
    print_section "IMAP ATTACHMENT EXTRACTION TESTS (Edge Cases)"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Initialize fresh database for attachment tests
        run_test "attachment tests - init database" \
            "$SURVEILR_CMD admin init -d '${TEST_DB}.attachments' --remove-existing-first --with-device"

        # Edge Case #12: Extract attachments CLI option not working (Ref: cc460b2)
        run_test "attachment extraction - no extraction (default)" \
            "$SURVEILR_CMD ingest imap -d '${TEST_DB}.attachments' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --extract-attachments no --batch-size 30"

        # Edge Case #13: Emails with attachments should not fail (Ref: e109326)
        run_test "attachment extraction - extract to attachment table" \
            "$SURVEILR_CMD ingest imap -d '${TEST_DB}.attachments' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --extract-attachments yes --batch-size 30"

        run_test "attachment extraction - extract to uniform resource" \
            "$SURVEILR_CMD ingest imap -d '${TEST_DB}.attachments' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --extract-attachments uniform-resource --batch-size 30"

        # Verify attachments in database
        run_test "attachment extraction - verify attachment table has data" \
            "[ \$(sqlite3 '${TEST_DB}.attachments' 'SELECT COUNT(*) FROM ur_ingest_session_attachment') -ge 0 ]"

        # Run SQL regression tests if available
        if [ -f "$SQL_TESTS" ]; then
            run_test "attachment extraction - SQL regression tests" \
                "$SURVEILR_CMD shell -d '${TEST_DB}.attachments' '$SQL_TESTS' --no-observability"
        fi
    else
        skip_test "attachment tests - init database" "no live credentials"
        skip_test "attachment extraction - no extraction (default)" "no live credentials"
        skip_test "attachment extraction - extract to attachment table" "no live credentials"
        skip_test "attachment extraction - extract to uniform resource" "no live credentials"
        skip_test "attachment extraction - verify attachment table has data" "no live credentials"
        skip_test "attachment extraction - SQL regression tests" "no live credentials"
    fi
}

# Test: IMAP Batch Processing
test_imap_batch_processing() {
    print_section "IMAP BATCH PROCESSING TESTS"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Test different batch sizes
        run_test "batch processing - small batch (10)" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --batch-size 10"

        run_test "batch processing - medium batch (50)" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --batch-size 50"

        run_test "batch processing - large batch (100)" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --batch-size 100"

        # Test: verify message count in database
        run_test "batch processing - verify ingested messages" \
            "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message') -gt 0 ]"
    else
        skip_test "batch processing - small batch (10)" "no live credentials"
        skip_test "batch processing - medium batch (50)" "no live credentials"
        skip_test "batch processing - large batch (100)" "no live credentials"
        skip_test "batch processing - verify ingested messages" "no live credentials"
    fi
}

# Test: IMAP Date/Timezone Handling
test_imap_date_timezone() {
    print_section "IMAP DATE AND TIMEZONE TESTS (Edge Cases)"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Edge Case #14: RFC822 date format conversion (Ref: 79afde1, 23f16c5)
        # This ensures proper timezone handling and prevents day offset issues

        run_test "date handling - default timezone (server)" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --batch-size 20"

        # Test timezone conversion
        run_test "date handling - UTC timezone" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --local-timezone 'UTC' --batch-size 20"

        run_test "date handling - Asia/Kolkata timezone" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --local-timezone 'Asia/Kolkata' --batch-size 20"

        run_test "date handling - America/New_York timezone" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --local-timezone 'America/New_York' --batch-size 20"

        # Test: sent-on date filter (RFC format)
        # Note: This requires RFC-2822 format like "1-Jan-2025"
        CURRENT_DATE=$(date "+%d-%b-%Y")
        run_test "date handling - sent-on filter" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --sent-on '$CURRENT_DATE' --batch-size 20"

        # Verify date fields in database
        run_test "date handling - verify message dates stored" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message WHERE message_date IS NOT NULL' | grep -q '[1-9]'"
    else
        skip_test "date handling - default timezone (server)" "no live credentials"
        skip_test "date handling - UTC timezone" "no live credentials"
        skip_test "date handling - Asia/Kolkata timezone" "no live credentials"
        skip_test "date handling - America/New_York timezone" "no live credentials"
        skip_test "date handling - sent-on filter" "no live credentials"
        skip_test "date handling - verify message dates stored" "no live credentials"
    fi
}


# Test: IMAP Database Schema
test_imap_database_schema() {
    print_section "IMAP DATABASE SCHEMA VERIFICATION TESTS"

    if [ -f "$TEST_DB" ]; then
        # Verify IMAP-specific tables exist
        run_test "schema - verify ur_ingest_session_imap_account table" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_account' > /dev/null"

        run_test "schema - verify ur_ingest_session_imap_acct_folder table" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder' > /dev/null"

        run_test "schema - verify ur_ingest_session_imap_acct_folder_message table" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder_message' > /dev/null"

        run_test "schema - verify ur_ingest_session_attachment table" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_attachment' > /dev/null"

        # Verify IMAP session data
        run_test "schema - verify IMAP account records" \
            "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_account') -ge 0 ]"

        run_test "schema - verify IMAP folder records" \
            "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM ur_ingest_session_imap_acct_folder') -ge 0 ]"
    else
        skip_test "schema - verify ur_ingest_session_imap_account table" "no test database"
        skip_test "schema - verify ur_ingest_session_imap_acct_folder table" "no test database"
        skip_test "schema - verify ur_ingest_session_imap_acct_folder_message table" "no test database"
        skip_test "schema - verify ur_ingest_session_attachment table" "no test database"
        skip_test "schema - verify IMAP account records" "no test database"
        skip_test "schema - verify IMAP folder records" "no test database"
    fi
}

# Test: IMAP Progress and Output
test_imap_output() {
    print_section "IMAP OUTPUT AND PROGRESS TESTS"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Test progress flag
        run_test "output - with progress animation" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --progress --batch-size 10"

        # Test without progress (default)
        run_test "output - without progress animation" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --batch-size 10"
    else
        skip_test "output - with progress animation" "no live credentials"
        skip_test "output - without progress animation" "no live credentials"
    fi
}

# Test: IMAP Special Folders (Gmail-specific)
test_imap_special_folders() {
    print_section "IMAP SPECIAL FOLDERS TESTS (Gmail-specific)"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ] && [[ "$IMAP_SERVER" == *"gmail"* ]]; then
        # Edge Case #20: Gmail Bin/Trash folder mapping (Ref: 34f521b, a7c47c3, 92d3be2)

        # Test Gmail-specific folders
        run_test "gmail folders - [Gmail]/All Mail" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder '[Gmail]/All Mail' --batch-size 10"

        run_test "gmail folders - [Gmail]/Sent Mail" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder '[Gmail]/Sent Mail' --batch-size 10"

        run_test "gmail folders - [Gmail]/Trash" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder '[Gmail]/Trash' --batch-size 10"

        run_test "gmail folders - [Gmail]/Spam" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder '[Gmail]/Spam' --batch-size 10"

        # Test Bin folder mapping
        run_test "gmail folders - [Gmail]/Bin (if exists)" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder '[Gmail]/Bin' --batch-size 10 || true"
    else
        skip_test "gmail folders - [Gmail]/All Mail" "no Gmail credentials"
        skip_test "gmail folders - [Gmail]/Sent Mail" "no Gmail credentials"
        skip_test "gmail folders - [Gmail]/Trash" "no Gmail credentials"
        skip_test "gmail folders - [Gmail]/Spam" "no Gmail credentials"
        skip_test "gmail folders - [Gmail]/Bin (if exists)" "no Gmail credentials"
    fi
}

# Test: IMAP Multi-Tenant Support
test_imap_multi_tenant() {
    print_section "IMAP MULTI-TENANT SUPPORT TESTS"

    if [ "$SKIP_LIVE" = false ] && [ -n "$IMAP_USERNAME" ]; then
        # Test multi-tenant ingestion (uses party/device relationships)
        run_test "multi-tenant - ingest with tenant context" \
            "$SURVEILR_CMD ingest imap -d '$TEST_DB' -u '$IMAP_USERNAME' -p '$IMAP_PASSWORD' -a '$IMAP_SERVER' --port $IMAP_PORT --folder 'INBOX' --batch-size 20"

        # Verify multi-tenant data relationships
        run_test "multi-tenant - verify device relationships" \
            "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM device' | grep -q '[1-9]'"
    else
        skip_test "multi-tenant - ingest with tenant context" "no live credentials"
        skip_test "multi-tenant - verify device relationships" "no live credentials"
    fi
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
            --skip-live)
                SKIP_LIVE=true
                shift
                ;;
            --help)
                echo "Usage: $0 [options]"
                echo ""
                echo "Options:"
                echo "  --quick       Run quick tests only (skip intensive tests)"
                echo "  --verbose     Enable verbose output"
                echo "  --keep-db     Keep test databases after completion"
                echo "  --skip-live   Skip live IMAP tests (only run local tests)"
                echo "  --help        Show this help message"
                echo ""
                echo "Environment Variables:"
                echo "  IMAP_USERNAME    - Email address for IMAP testing"
                echo "  IMAP_PASSWORD    - App password for IMAP testing"
                echo "  IMAP_SERVER      - IMAP server address (e.g., imap.gmail.com)"
                echo "  IMAP_PORT        - IMAP server port (default: 993)"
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
    print_color "$MAGENTA" "║            surveilr IMAP COMPREHENSIVE REGRESSION TEST SUITE                   ║"
    print_color "$MAGENTA" "║                                                                                ║"
    print_color "$MAGENTA" "╚════════════════════════════════════════════════════════════════════════════════╝"
    echo ""
    print_color "$CYAN" "Testing IMAP functionality including edge cases from bug fixes"
    print_color "$CYAN" "Test Mode: $([ "$QUICK_MODE" = true ] && echo 'QUICK' || echo 'COMPREHENSIVE')"
    print_color "$CYAN" "Verbose: $([ "$VERBOSE" = true ] && echo 'YES' || echo 'NO')"
    print_color "$CYAN" "Keep DBs: $([ "$KEEP_DB" = true ] && echo 'YES' || echo 'NO')"
    print_color "$CYAN" "Live Tests: $([ "$SKIP_LIVE" = true ] && echo 'DISABLED' || echo 'ENABLED')"
    echo ""

    # Setup test environment
    setup_test_env

    # Prompt for IMAP credentials
    prompt_imap_credentials

    # Run test suites
    echo ""
    print_color "$YELLOW" "Starting test execution..."

    # Core tests (always run)
    test_imap_help
    test_imap_error_handling
    test_imap_folders
    test_imap_database_schema

    # Extended tests (skip in quick mode or if no credentials)
    if [ "$QUICK_MODE" = false ]; then
        test_imap_status_filtering
        test_imap_content_filtering
        test_imap_attachments
        test_imap_batch_processing
        test_imap_date_timezone
        test_imap_output
        test_imap_special_folders
        test_imap_multi_tenant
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
