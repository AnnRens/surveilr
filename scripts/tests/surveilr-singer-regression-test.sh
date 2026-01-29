#!/bin/bash

################################################################################
# surveilr Singer Integration Comprehensive Regression Test Suite
#
# This script performs extensive regression testing of Singer integration
# features including attachment extraction, URL deduplication, GitHub PR
# filtering, JSON attachment arrays, and all edge cases.
#
# Usage: ./surveilr-singer-regression-test.sh [options]
#   Options:
#     --quick       Run quick tests only (skip intensive tests)
#     --verbose     Enable verbose output
#     --keep-db     Keep test databases after completion
#
# Requirements:
#   - surveilr binary (built or in PATH)
#   - sqlite3 command-line tool
#   - Python 3 for creating test Singer taps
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
TEST_DIR="${PROJECT_ROOT}/singer-regression-test-workspace"
TEST_DB="${TEST_DIR}/test-singer.sqlite.db"
LOG_FILE="${TEST_DIR}/singer-regression-test.log"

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

    # Run the test
    if [ "$VERBOSE" = true ]; then
        eval "$test_command" 2>&1 | tee -a "$LOG_FILE"
        local exit_code=${PIPESTATUS[0]}
    else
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
    echo "surveilr Singer Integration Regression Test Suite - $(date)" > "$LOG_FILE"
    echo "========================================" >> "$LOG_FILE"
    echo "" >> "$LOG_FILE"

    # Check for surveilr binary
    SURVEILR_CMD="${PROJECT_ROOT}/target/release/surveilr"
    if [ ! -f "$SURVEILR_CMD" ]; then
        print_color "$RED" "ERROR: surveilr not found at $SURVEILR_CMD"
        print_color "$YELLOW" "Please build surveilr first: cargo build --release"
        exit 1
    fi

    # Check for sqlite3
    if ! command -v sqlite3 &> /dev/null; then
        print_color "$RED" "ERROR: sqlite3 not found in PATH"
        print_color "$YELLOW" "Please install sqlite3"
        exit 1
    fi

    # Check for Python 3
    if ! command -v python3 &> /dev/null; then
        print_color "$RED" "ERROR: python3 not found in PATH"
        print_color "$YELLOW" "Please install Python 3"
        exit 1
    fi

    print_color "$GREEN" "Test environment ready"
    print_color "$CYAN" "  Test directory: $TEST_DIR"
    print_color "$CYAN" "  surveilr command: $SURVEILR_CMD"
    print_color "$CYAN" "  Log file: $LOG_FILE"
}

################################################################################
# SINGER TEST DATA GENERATORS
################################################################################

# Create test Singer tap for markdown image extraction
create_markdown_images_tap() {
    cat > "$TEST_DIR/test-markdown-images.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "test_markdown_images",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "title": {"type": "string"},
            "body": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORDS with markdown images
records = [
    {
        "type": "RECORD",
        "stream": "test_markdown_images",
        "record": {
            "id": 1,
            "title": "Issue with single image",
            "body": "Screenshot: ![screenshot](https://github.com/user-attachments/assets/abc123.png)"
        }
    },
    {
        "type": "RECORD",
        "stream": "test_markdown_images",
        "record": {
            "id": 2,
            "title": "Issue with multiple images",
            "body": "First: ![img1](https://user-images.githubusercontent.com/123/img1.png) Second: ![img2](https://user-images.githubusercontent.com/123/img2.jpg)"
        }
    },
    {
        "type": "RECORD",
        "stream": "test_markdown_images",
        "record": {
            "id": 3,
            "title": "Issue without images",
            "body": "This is just text without any images."
        }
    }
]

for record in records:
    print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-markdown-images.surveilr[singer].py"
}

# Create test Singer tap for markdown links (files)
create_markdown_links_tap() {
    cat > "$TEST_DIR/test-markdown-links.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "test_markdown_links",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "title": {"type": "string"},
            "description": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORDS with markdown links to files
records = [
    {
        "type": "RECORD",
        "stream": "test_markdown_links",
        "record": {
            "id": 1,
            "title": "Issue with ZIP attachment",
            "description": "[sample-1.zip](https://github.com/user-attachments/files/24756426/sample-1.zip)"
        }
    },
    {
        "type": "RECORD",
        "stream": "test_markdown_links",
        "record": {
            "id": 2,
            "title": "Issue with multiple file types",
            "description": "[Screenshot.zip](https://github.com/user-attachments/files/24781800/Screenshot.zip) and [document.docx](https://github.com/user-attachments/files/24781804/sample_document.docx) and [data.txt](https://github.com/user-attachments/files/24781802/md-transformed-json.txt)"
        }
    }
]

for record in records:
    print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-markdown-links.surveilr[singer].py"
}

# Create test Singer tap for HTML content
create_html_content_tap() {
    cat > "$TEST_DIR/test-html-content.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "test_html_content",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "title": {"type": "string"},
            "content": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORDS with HTML images and links
records = [
    {
        "type": "RECORD",
        "stream": "test_html_content",
        "record": {
            "id": 1,
            "title": "HTML with image tag",
            "content": '<img src="https://example.com/image.png" alt="Test">'
        }
    },
    {
        "type": "RECORD",
        "stream": "test_html_content",
        "record": {
            "id": 2,
            "title": "HTML with anchor tag",
            "content": '<a href="https://github.com/user-attachments/files/12345/file.pdf">Download PDF</a>'
        }
    },
    {
        "type": "RECORD",
        "stream": "test_html_content",
        "record": {
            "id": 3,
            "title": "Mixed HTML and markdown",
            "content": '<img src="https://example.com/img1.jpg"> and ![markdown](https://example.com/img2.png)'
        }
    }
]

for record in records:
    print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-html-content.surveilr[singer].py"
}

# Create test Singer tap for plain URLs
create_plain_urls_tap() {
    cat > "$TEST_DIR/test-plain-urls.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "test_plain_urls",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "title": {"type": "string"},
            "notes": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORDS with plain URLs
records = [
    {
        "type": "RECORD",
        "stream": "test_plain_urls",
        "record": {
            "id": 1,
            "title": "Plain URL without markdown",
            "notes": "Video: https://github.com/user-attachments/assets/8b77640b-b8fc-49f7-b3f3-ba9647ef1065"
        }
    },
    {
        "type": "RECORD",
        "stream": "test_plain_urls",
        "record": {
            "id": 2,
            "title": "Multiple plain URLs",
            "notes": "See https://example.com/file1.mp4 and https://example.com/file2.webm for videos"
        }
    },
    {
        "type": "RECORD",
        "stream": "test_plain_urls",
        "record": {
            "id": 3,
            "title": "URL with trailing parenthesis",
            "notes": "Check this file (https://github.com/files/test.zip) for details"
        }
    }
]

for record in records:
    print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-plain-urls.surveilr[singer].py"
}

# Create test Singer tap for Jira-style JSON attachments
create_jira_attachments_tap() {
    cat > "$TEST_DIR/test-jira-attachments.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "test_jira_attachments",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "key": {"type": "string"},
            "summary": {"type": "string"},
            "attachment": {"type": "array"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORDS with JSON attachment arrays
records = [
    {
        "type": "RECORD",
        "stream": "test_jira_attachments",
        "record": {
            "id": 1,
            "key": "JIRA-123",
            "summary": "Issue with attachments",
            "attachment": [
                {
                    "id": "10001",
                    "filename": "screenshot.png",
                    "content": "https://company.atlassian.net/secure/attachment/10001/screenshot.png",
                    "thumbnail": "https://company.atlassian.net/secure/thumbnail/10001/screenshot.png",
                    "mimeType": "image/png",
                    "size": 125432
                },
                {
                    "id": "10002",
                    "filename": "document.pdf",
                    "content": "https://company.atlassian.net/secure/attachment/10002/document.pdf",
                    "mimeType": "application/pdf",
                    "size": 524288
                }
            ]
        }
    },
    {
        "type": "RECORD",
        "stream": "test_jira_attachments",
        "record": {
            "id": 2,
            "key": "JIRA-456",
            "summary": "Issue without attachments",
            "attachment": []
        }
    }
]

for record in records:
    print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-jira-attachments.surveilr[singer].py"
}

# Create test Singer tap for GitHub PRs (should be filtered from issues)
create_github_pr_filter_tap() {
    cat > "$TEST_DIR/test-github-pr-filter.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "github_issues",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "number": {"type": "integer"},
            "title": {"type": "string"},
            "body": {"type": "string"},
            "pull_request": {"type": "object"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORDS - mix of issues and PRs
records = [
    {
        "type": "RECORD",
        "stream": "github_issues",
        "record": {
            "id": 1,
            "number": 100,
            "title": "Real issue",
            "body": "This is a real issue, not a PR"
        }
    },
    {
        "type": "RECORD",
        "stream": "github_issues",
        "record": {
            "id": 2,
            "number": 101,
            "title": "Pull request disguised as issue",
            "body": "This has PR data",
            "pull_request": {
                "url": "https://api.github.com/repos/test/repo/pulls/101",
                "html_url": "https://github.com/test/repo/pull/101"
            }
        }
    },
    {
        "type": "RECORD",
        "stream": "github_issues",
        "record": {
            "id": 3,
            "number": 102,
            "title": "Another real issue",
            "body": "No PR field here"
        }
    }
]

for record in records:
    print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-github-pr-filter.surveilr[singer].py"
}

# Create test Singer tap for URL deduplication
create_url_deduplication_tap() {
    cat > "$TEST_DIR/test-url-deduplication.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "test_url_deduplication",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "title": {"type": "string"},
            "text": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORD with same URL in multiple formats
record = {
    "type": "RECORD",
    "stream": "test_url_deduplication",
    "record": {
        "id": 1,
        "title": "URL appears in multiple formats",
        "text": "Here is a [link](https://github.com/files/test.zip) and plain https://github.com/files/test.zip URL"
    }
}
print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-url-deduplication.surveilr[singer].py"
}

# Create test Singer tap for mixed attachment types
create_mixed_attachments_tap() {
    cat > "$TEST_DIR/test-mixed-attachments.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

# SCHEMA
schema = {
    "type": "SCHEMA",
    "stream": "test_mixed_attachments",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "title": {"type": "string"},
            "comment": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# RECORD with all attachment types mixed
record = {
    "type": "RECORD",
    "stream": "test_mixed_attachments",
    "record": {
        "id": 1,
        "title": "All attachment types",
        "comment": """
        Markdown image: ![img](https://user-images.githubusercontent.com/123/test.png)
        Markdown link: [file.zip](https://github.com/user-attachments/files/12345/file.zip)
        HTML image: <img src="https://secure.gravatar.com/avatar/abc123">
        HTML link: <a href="https://gitlab.com/project/repo/uploads/xyz/doc.pdf">PDF</a>
        Plain URL: https://company.atlassian.net/secure/attachment/999/screenshot.jpg
        """
    }
}
print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-mixed-attachments.surveilr[singer].py"
}

################################################################################
# TEST SUITES
################################################################################

# Test: Basic Singer Ingestion
test_singer_basic() {
    print_section "SINGER BASIC INGESTION TESTS"

    # Initialize database
    run_test "singer - initialize database" \
        "$SURVEILR_CMD admin init -d '$TEST_DB' --remove-existing-first --with-device"

    # Create and ingest markdown images tap
    create_markdown_images_tap
    run_test "singer - ingest markdown images tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-markdown-images.surveilr[singer].py'"

    # Verify stream view was created
    run_test "singer - verify stream view created" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_markdown_images' | grep -q '[0-9]'"

    # Verify records were ingested
    run_test "singer - verify records ingested" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_markdown_images') -eq 3 ]"
}

# Test: Markdown Image Extraction
test_markdown_images() {
    print_section "MARKDOWN IMAGE EXTRACTION TESTS"

    # Verify attachment view was created
    run_test "markdown images - verify attachments view created" \
        "sqlite3 '$TEST_DB' 'SELECT name FROM sqlite_master WHERE type=\"view\" AND name=\"test_markdown_images_attachments\"' | grep -q 'test_markdown_images_attachments'"

    # Verify correct number of records with attachments
    run_test "markdown images - verify attachment count" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_markdown_images_attachments') -eq 2 ]"

    # Verify multiple images extracted from single record
    run_test "markdown images - verify multiple images per record" \
        "sqlite3 '$TEST_DB' 'SELECT attachment_count FROM test_markdown_images_attachments WHERE record_id = 2' | grep -q '2'"

    # Verify column names (not *_image_*)
    run_test "markdown images - verify first_attachment_url column" \
        "sqlite3 '$TEST_DB' 'SELECT first_attachment_url FROM test_markdown_images_attachments LIMIT 1' | grep -q 'https://'"

    run_test "markdown images - verify all_attachment_urls column" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_markdown_images_attachments LIMIT 1' | grep -q 'https://'"

    run_test "markdown images - verify attachment_count column" \
        "sqlite3 '$TEST_DB' 'SELECT attachment_count FROM test_markdown_images_attachments LIMIT 1' | grep -q '[0-9]'"
}

# Test: Markdown Links (Files) Extraction
test_markdown_links() {
    print_section "MARKDOWN LINKS EXTRACTION TESTS"

    # Ingest markdown links tap
    create_markdown_links_tap
    run_test "markdown links - ingest tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-markdown-links.surveilr[singer].py'"

    # Verify attachment view created
    run_test "markdown links - verify attachments view" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_markdown_links_attachments' | grep -q '[0-9]'"

    # Verify ZIP file extracted
    run_test "markdown links - verify ZIP extraction" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_markdown_links_attachments WHERE record_id = 1' | grep -q 'sample-1.zip'"

    # Verify multiple file types extracted
    run_test "markdown links - verify multiple file types" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT attachment_count FROM test_markdown_links_attachments WHERE record_id = 2') -eq 3 ]"

    # Verify github-file attachment type
    run_test "markdown links - verify github-file type" \
        "sqlite3 '$TEST_DB' 'SELECT attachment_type FROM test_markdown_links_attachments' | grep -q 'github-file'"
}

# Test: HTML Content Extraction
test_html_content() {
    print_section "HTML CONTENT EXTRACTION TESTS"

    # Ingest HTML content tap
    create_html_content_tap
    run_test "html content - ingest tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-html-content.surveilr[singer].py'"

    # Verify HTML image extraction
    run_test "html content - verify img tag extraction" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_html_content_attachments WHERE content LIKE \"%<img%\"' | grep -q '[1-9]'"

    # Verify HTML anchor extraction
    run_test "html content - verify anchor tag extraction" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_html_content_attachments' | grep -q 'file.pdf'"

    # Verify mixed HTML and markdown extraction
    run_test "html content - verify mixed content extraction" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT attachment_count FROM test_html_content_attachments WHERE record_id = 3') -eq 2 ]"
}

# Test: Plain URLs Extraction
test_plain_urls() {
    print_section "PLAIN URLs EXTRACTION TESTS"

    # Ingest plain URLs tap
    create_plain_urls_tap
    run_test "plain urls - ingest tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-plain-urls.surveilr[singer].py'"

    # Verify plain URL extraction
    run_test "plain urls - verify extraction" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_plain_urls_attachments' | grep -q '[0-9]'"

    # Verify video URL extraction
    run_test "plain urls - verify video URL" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_plain_urls_attachments WHERE record_id = 1' | grep -q 'ba9647ef1065'"

    # Verify multiple plain URLs
    run_test "plain urls - verify multiple URLs" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT attachment_count FROM test_plain_urls_attachments WHERE record_id = 2') -eq 2 ]"

    # Verify trailing parenthesis handled correctly
    run_test "plain urls - verify no trailing parenthesis" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_plain_urls_attachments WHERE record_id = 3' | grep -v 'test.zip)' | grep -q 'test.zip'"
}

# Test: Jira JSON Attachments
test_jira_attachments() {
    print_section "JIRA JSON ATTACHMENTS TESTS"

    # Ingest Jira attachments tap
    create_jira_attachments_tap
    run_test "jira attachments - ingest tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-jira-attachments.surveilr[singer].py'"

    # Verify attachment view created
    run_test "jira attachments - verify view created" \
        "sqlite3 '$TEST_DB' 'SELECT name FROM sqlite_master WHERE type=\"view\" AND name=\"test_jira_attachments_attachments\"' | grep -q 'attachments'"

    # Verify JSON attachments extracted
    run_test "jira attachments - verify extraction from JSON array" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_jira_attachments_attachments' | grep -q '[1-9]'"

    # Verify filename extraction
    run_test "jira attachments - verify filename field" \
        "sqlite3 '$TEST_DB' 'SELECT filename FROM test_jira_attachments_attachments' | grep -q 'screenshot.png'"

    # Verify mime type extraction
    run_test "jira attachments - verify mime type field" \
        "sqlite3 '$TEST_DB' 'SELECT mime_type FROM test_jira_attachments_attachments' | grep -q 'image/png'"

    # Verify jira-attachment type detection
    run_test "jira attachments - verify attachment type" \
        "sqlite3 '$TEST_DB' 'SELECT attachment_type FROM test_jira_attachments_attachments' | grep -q 'jira-attachment'"
}

# Test: GitHub PR Filtering
test_github_pr_filter() {
    print_section "GITHUB PR FILTERING TESTS"

    # Ingest GitHub issues with PRs
    create_github_pr_filter_tap
    run_test "github pr filter - ingest tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-github-pr-filter.surveilr[singer].py'"

    # Verify total records in uniform_resource
    run_test "github pr filter - verify total records" \
        "[ \$(sqlite3 '$TEST_DB' \"SELECT COUNT(*) FROM uniform_resource WHERE JSON_EXTRACT(content, '\$.stream') = 'github_issues'\") -eq 3 ]"

    # Verify github_issues view excludes PRs
    run_test "github pr filter - verify PRs excluded from issues view" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM github_issues') -eq 2 ]"

    # Verify only real issues in view
    run_test "github pr filter - verify only real issues" \
        "sqlite3 '$TEST_DB' 'SELECT title FROM github_issues' | grep -v 'Pull request'"
}

# Test: URL Deduplication
test_url_deduplication() {
    print_section "URL DEDUPLICATION TESTS"

    # Ingest URL deduplication tap
    create_url_deduplication_tap
    run_test "url deduplication - ingest tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-url-deduplication.surveilr[singer].py'"

    # Verify attachment view created
    run_test "url deduplication - verify view created" \
        "sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_url_deduplication_attachments' | grep -q '1'"

    # Verify URL only appears once despite multiple formats
    run_test "url deduplication - verify no duplicates" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT attachment_count FROM test_url_deduplication_attachments WHERE record_id = 1') -eq 1 ]"

    # Verify the URL is present
    run_test "url deduplication - verify URL extracted" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_url_deduplication_attachments' | grep -q 'test.zip'"
}

# Test: Attachment Type Detection
test_attachment_types() {
    print_section "ATTACHMENT TYPE DETECTION TESTS"

    # Ingest mixed attachments tap
    create_mixed_attachments_tap
    run_test "attachment types - ingest tap" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-mixed-attachments.surveilr[singer].py'"

    # Verify all attachments extracted
    run_test "attachment types - verify all types extracted" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT attachment_count FROM test_mixed_attachments_attachments WHERE record_id = 1') -eq 5 ]"

    # Verify attachment type detection
    run_test "attachment types - verify type detection exists" \
        "sqlite3 '$TEST_DB' 'SELECT attachment_type FROM test_mixed_attachments_attachments' | grep -q '[a-z]'"

    # Check for specific attachment types in database
    run_test "attachment types - verify github types" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_mixed_attachments_attachments' | grep -q 'user-images.githubusercontent.com'"

    run_test "attachment types - verify gitlab pattern" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_mixed_attachments_attachments' | grep -q 'gitlab.com.*uploads'"

    run_test "attachment types - verify jira pattern" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_mixed_attachments_attachments' | grep -q 'atlassian.net'"
}

# Test: View Schema Verification
test_view_schema() {
    print_section "VIEW SCHEMA VERIFICATION TESTS"

    # Verify attachment views have correct columns
    run_test "view schema - verify record_id column" \
        "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_markdown_images_attachments)' | grep -q 'record_id'"

    run_test "view schema - verify content column" \
        "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_markdown_images_attachments)' | grep -q 'content'"

    run_test "view schema - verify first_attachment_url column" \
        "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_markdown_images_attachments)' | grep -q 'first_attachment_url'"

    run_test "view schema - verify all_attachment_urls column" \
        "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_markdown_images_attachments)' | grep -q 'all_attachment_urls'"

    run_test "view schema - verify attachment_count column" \
        "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_markdown_images_attachments)' | grep -q 'attachment_count'"

    run_test "view schema - verify has_attachments column" \
        "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_markdown_images_attachments)' | grep -q 'has_attachments'"

    run_test "view schema - verify attachment_type column" \
        "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_markdown_images_attachments)' | grep -q 'attachment_type'"

    # Verify JSON attachment views have correct columns
    if sqlite3 "$TEST_DB" "SELECT name FROM sqlite_master WHERE type='view' AND name='test_jira_attachments_attachments'" | grep -q 'attachments'; then
        run_test "view schema - verify Jira view has content_url column" \
            "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_jira_attachments_attachments)' | grep -q 'content_url'"

        run_test "view schema - verify Jira view has filename column" \
            "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_jira_attachments_attachments)' | grep -q 'filename'"

        run_test "view schema - verify Jira view has mime_type column" \
            "sqlite3 '$TEST_DB' 'PRAGMA table_info(test_jira_attachments_attachments)' | grep -q 'mime_type'"
    fi
}

# Test: Edge Cases
test_edge_cases() {
    print_section "EDGE CASES AND ERROR HANDLING TESTS"

    # Test: Empty attachment array (Jira)
    run_test "edge case - verify empty attachment array handled" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_jira_attachments WHERE id = 2') -eq 1 ]"

    # Test: Record without any attachments doesn't appear in attachment view
    run_test "edge case - verify records without attachments excluded" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_markdown_images_attachments WHERE record_id = 3') -eq 0 ]"

    # Test: Attachment views not created for streams without attachments
    run_test "edge case - verify no unnecessary views created" \
        "! sqlite3 '$TEST_DB' 'SELECT name FROM sqlite_master WHERE type=\"view\" AND name LIKE \"%device_attachments%\"' | grep -q 'device'"

    # Test: URLs with special characters
    cat > "$TEST_DIR/test-special-chars.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

schema = {
    "type": "SCHEMA",
    "stream": "test_special_chars",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "text": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

record = {
    "type": "RECORD",
    "stream": "test_special_chars",
    "record": {
        "id": 1,
        "text": "URL with params: https://example.com/file?token=abc123&type=zip"
    }
}
print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-special-chars.surveilr[singer].py"

    run_test "edge case - ingest URLs with special characters" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-special-chars.surveilr[singer].py'"

    run_test "edge case - verify special characters preserved" \
        "sqlite3 '$TEST_DB' 'SELECT all_attachment_urls FROM test_special_chars_attachments' | grep -q 'token=abc123'"
}

# Test: Large Data Volume (no limits)
test_large_volume() {
    print_section "LARGE DATA VOLUME TESTS"

    # Create tap with many records
    cat > "$TEST_DIR/test-large-volume.surveilr[singer].py" <<'EOF'
#!/usr/bin/env python3
import sys
import json

schema = {
    "type": "SCHEMA",
    "stream": "test_large_volume",
    "schema": {
        "properties": {
            "id": {"type": "integer"},
            "body": {"type": "string"}
        }
    },
    "key_properties": ["id"]
}
print(json.dumps(schema), flush=True)

# Generate 1000 records
for i in range(1000):
    record = {
        "type": "RECORD",
        "stream": "test_large_volume",
        "record": {
            "id": i,
            "body": f"Record {i} with image ![img{i}](https://example.com/img{i}.png)"
        }
    }
    print(json.dumps(record), flush=True)
EOF
    chmod +x "$TEST_DIR/test-large-volume.surveilr[singer].py"

    run_test "large volume - ingest 1000 records" \
        "$SURVEILR_CMD ingest files -d '$TEST_DB' -r '$TEST_DIR/test-large-volume.surveilr[singer].py'"

    run_test "large volume - verify all records ingested" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_large_volume') -eq 1000 ]"

    run_test "large volume - verify all attachments extracted" \
        "[ \$(sqlite3 '$TEST_DB' 'SELECT COUNT(*) FROM test_large_volume_attachments') -eq 1000 ]"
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
    print_color "$MAGENTA" "║          surveilr SINGER INTEGRATION REGRESSION TEST SUITE                     ║"
    print_color "$MAGENTA" "║                                                                                ║"
    print_color "$MAGENTA" "╚════════════════════════════════════════════════════════════════════════════════╝"
    echo ""
    print_color "$CYAN" "Testing: Attachment Extraction, URL Deduplication, GitHub PR Filtering"
    print_color "$CYAN" "Test Mode: $([ "$QUICK_MODE" = true ] && echo 'QUICK' || echo 'COMPREHENSIVE')"
    print_color "$CYAN" "Verbose: $([ "$VERBOSE" = true ] && echo 'YES' || echo 'NO')"
    print_color "$CYAN" "Keep DBs: $([ "$KEEP_DB" = true ] && echo 'YES' || echo 'NO')"
    echo ""

    # Setup test environment
    setup_test_env

    # Run test suites
    echo ""
    print_color "$YELLOW" "Starting Singer integration tests..."

    # Core tests (always run)
    test_singer_basic
    test_markdown_images
    test_markdown_links
    test_html_content
    test_plain_urls
    test_jira_attachments
    test_github_pr_filter
    test_url_deduplication
    test_attachment_types
    test_view_schema

    # Extended tests (skip in quick mode)
    if [ "$QUICK_MODE" = false ]; then
        test_edge_cases
        test_large_volume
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
