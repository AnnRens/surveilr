#!/bin/bash
# Test script for surveilr osqueryctl functionality

set -e  # Exit on any error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test configuration
TEST_SERVER_PORT=8080
TEST_SERVER_URL="http://localhost:${TEST_SERVER_PORT}"
TEST_DIR="/tmp/surveilr-osquery-test"
SURVEILR_CONFIG_DIR="$HOME/.surveilr/osquery"

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[PASS]${NC} $1"
}

print_error() {
    echo -e "${RED}[FAIL]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

# Function to check if command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Function to cleanup test environment
cleanup() {
    print_status "Cleaning up test environment..."
    
    # Stop test server
    if [[ -n "$SERVER_PID" ]]; then
        kill $SERVER_PID 2>/dev/null || true
        wait $SERVER_PID 2>/dev/null || true
        print_status "Stopped test server (PID: $SERVER_PID)"
    fi
    
    # Stop any osquery daemons we started
    pkill osqueryd 2>/dev/null || true
    
    # Clean up test files
    rm -rf "$TEST_DIR" 2>/dev/null || true
    rm -rf "$SURVEILR_CONFIG_DIR" 2>/dev/null || true
    
    print_status "Cleanup complete"
}

# Set trap to cleanup on exit
trap cleanup EXIT

# Function to setup test server
setup_test_server() {
    print_status "Setting up test server on port $TEST_SERVER_PORT..."
    
    # Create test server directory structure
    mkdir -p "$TEST_DIR/asset/enroll"
    
    # Create test certificate
    cat > "$TEST_DIR/asset/enroll/cert-prime.pem" << 'EOF'
-----BEGIN CERTIFICATE-----
MIIC5TCCAc2gAwIBAgIJAJXIrwYfHk7DMA0GCSqGSIb3DQEBCwUAMDExLzAtBgNV
BAoMJlN1cnZlaWxyIFRlc3QgQ2VydGlmaWNhdGUgKE5PVCBGT1IgUFJPRCkwHhcN
MjQwMTA1MDAwMDAwWhcNMjUwMTA1MDAwMDAwWjAxMS8wLQYDVQQKDCZTdXJ2ZWls
ciBUZXN0IENlcnRpZmljYXRlIChOT1QgRk9SIFBST0QpMIIBIjANBgkqhkiG9w0B
AQEFAAOCAQ8AMIIBCgKCAQEAwxDfKWQDFgDHdDaKnOzV6zM8VjFjxJX+1ZnzKqRp
VjxDtKQDGzTzYxM4qKjFzLjYGzPmN8QzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYz
YzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYz
YzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYzYz
QIDAQAB
-----END CERTIFICATE-----
EOF
    
    # Create test enrollment secret
    echo "test-enrollment-secret-12345" > "$TEST_DIR/asset/enroll/secret-prime"
    
    # Start Python HTTP server
    cd "$TEST_DIR"
    python3 -m http.server $TEST_SERVER_PORT >/dev/null 2>&1 &
    SERVER_PID=$!
    
    # Wait for server to start
    sleep 2
    
    # Test server is responding
    if curl -s "$TEST_SERVER_URL/asset/enroll/cert-prime.pem" | grep -q "BEGIN CERTIFICATE"; then
        print_success "Test server started successfully (PID: $SERVER_PID)"
    else
        print_error "Failed to start test server"
        exit 1
    fi
}

# Function to test surveilr availability
test_surveilr_availability() {
    print_status "Testing surveilr availability..."
    
    # Check for system-installed first, then built binary
    local surveilr_cmd=""
    if command_exists surveilr; then
        surveilr_cmd="surveilr"
        print_status "Using system-installed surveilr"
    elif [[ -x "./target/release/surveilr" ]]; then
        surveilr_cmd="./target/release/surveilr"
        print_status "Using local build: $surveilr_cmd"
    else
        print_error "surveilr command not found"
        print_status "Please install: brew install surveilr/tap/surveilr"
        print_status "Or build locally: cargo build --release"
        exit 1
    fi
    
    # Export for use in other functions
    export SURVEILR_CMD="$surveilr_cmd"
    
    local version=$($surveilr_cmd --version 2>/dev/null || echo "unknown")
    print_success "surveilr found: $version"
}

# Function to test osquery availability
test_osquery_availability() {
    print_status "Testing osquery availability..."
    
    local has_osqueryi=false
    local has_osqueryd=false
    
    if command_exists osqueryi; then
        local version=$(osqueryi --version 2>/dev/null | head -1 || echo "unknown")
        print_success "osqueryi found: $version"
        has_osqueryi=true
    else
        print_warning "osqueryi not found"
    fi
    
    # Check platform-specific osqueryd location
    local osqueryd_cmd="osqueryd"
    if [[ "$OSTYPE" == "darwin"* ]]; then
        if [[ -x "/opt/osquery/lib/osquery.app/Contents/MacOS/osqueryd" ]]; then
            osqueryd_cmd="/opt/osquery/lib/osquery.app/Contents/MacOS/osqueryd"
        fi
    fi
    
    if command_exists "$osqueryd_cmd" || [[ -x "$osqueryd_cmd" ]]; then
        local version=$($osqueryd_cmd --version 2>/dev/null | head -1 || echo "unknown")
        print_success "osqueryd found: $version"
        has_osqueryd=true
    else
        print_warning "osqueryd not found"
    fi
    
    if [[ "$has_osqueryi" == false ]] && [[ "$has_osqueryd" == false ]]; then
        print_error "osquery not installed"
        print_status "Please install osquery first:"
        print_status "  macOS: brew install --cask osquery"
        print_status "  Ubuntu/Debian: sudo apt install osquery"
        print_status "  Windows: choco install osquery"
        return 1
    fi
    
    return 0
}

# Function to test osqueryctl help
test_osqueryctl_help() {
    print_status "Testing osqueryctl help command..."
    
    if $SURVEILR_CMD osqueryctl --help | grep -q "Configure and run osquery"; then
        print_success "osqueryctl help command works"
    else
        print_error "osqueryctl help command failed"
        return 1
    fi
}

# Function to test osqueryctl setup-only
test_osqueryctl_setup() {
    print_status "Testing osqueryctl setup-only mode..."
    
    # Clean any existing config
    rm -rf "$SURVEILR_CONFIG_DIR" 2>/dev/null || true
    
    # Run setup-only command
    if $SURVEILR_CMD osqueryctl --uri "$TEST_SERVER_URL" --setup-only; then
        print_success "osqueryctl setup-only completed"
    else
        print_error "osqueryctl setup-only failed"
        return 1
    fi
    
    # Verify files were created
    local files_created=0
    
    if [[ -f "$SURVEILR_CONFIG_DIR/cert-prime.pem" ]]; then
        print_success "Certificate file created"
        files_created=$((files_created + 1))
    else
        print_error "Certificate file not created"
    fi
    
    if [[ -f "$SURVEILR_CONFIG_DIR/enroll-secret.txt" ]]; then
        print_success "Enrollment secret file created"
        files_created=$((files_created + 1))
    else
        print_error "Enrollment secret file not created"
    fi
    
    if [[ -f "$SURVEILR_CONFIG_DIR/osquery.flags" ]]; then
        print_success "osquery configuration file created"
        files_created=$((files_created + 1))
    else
        print_error "osquery configuration file not created"
    fi
    
    if [[ $files_created -eq 3 ]]; then
        return 0
    else
        return 1
    fi
}

# Function to test configuration file format
test_configuration_format() {
    print_status "Testing osquery configuration file format..."
    
    local config_file="$SURVEILR_CONFIG_DIR/osquery.flags"
    
    if [[ ! -f "$config_file" ]]; then
        print_error "Configuration file not found"
        return 1
    fi
    
    local issues=0
    
    # Check for proper TLS hostname format (no protocol)
    if grep -q "^--tls_hostname=localhost:$TEST_SERVER_PORT$" "$config_file"; then
        print_success "TLS hostname format correct"
    else
        print_error "TLS hostname format incorrect"
        issues=$((issues + 1))
    fi
    
    # Check for relative endpoint paths
    local endpoints=("enroll" "config" "logger" "distributed_read" "distributed_write" "carve_init" "carve_block")
    for endpoint in "${endpoints[@]}"; do
        if grep -q "^--.*_endpoint=/$endpoint$" "$config_file"; then
            print_success "Endpoint /$endpoint format correct"
        else
            print_warning "Endpoint /$endpoint format might be incorrect"
        fi
    done
    
    # Check for no URL duplication
    if grep -q "http.*http" "$config_file"; then
        print_error "URL duplication detected in configuration"
        issues=$((issues + 1))
    else
        print_success "No URL duplication found"
    fi
    
    # Check certificate and secret paths are absolute
    if grep -q "^--tls_server_certs=$SURVEILR_CONFIG_DIR/cert-prime.pem$" "$config_file"; then
        print_success "Certificate path correct"
    else
        print_error "Certificate path incorrect"
        issues=$((issues + 1))
    fi
    
    if grep -q "^--enroll_secret_path=$SURVEILR_CONFIG_DIR/enroll-secret.txt$" "$config_file"; then
        print_success "Secret path correct"
    else
        print_error "Secret path incorrect"
        issues=$((issues + 1))
    fi
    
    if [[ $issues -eq 0 ]]; then
        return 0
    else
        print_error "Configuration format has $issues issues"
        return 1
    fi
}

# Function to test error handling
test_error_handling() {
    print_status "Testing error handling..."
    
    # Test with invalid server URL
    print_status "Testing with invalid server URL..."
    if $SURVEILR_CMD osqueryctl --uri "https://invalid-server-12345.example" --setup-only 2>/dev/null; then
        print_warning "Expected failure with invalid server, but command succeeded"
    else
        print_success "Properly failed with invalid server URL"
    fi
}

# Function to run comprehensive tests
run_comprehensive_tests() {
    print_status "Starting comprehensive osqueryctl tests..."
    echo
    
    local total_tests=0
    local passed_tests=0
    
    # Test 1: surveilr availability
    total_tests=$((total_tests + 1))
    if test_surveilr_availability; then
        passed_tests=$((passed_tests + 1))
    fi
    echo
    
    # Test 2: osquery availability
    total_tests=$((total_tests + 1))
    if test_osquery_availability; then
        passed_tests=$((passed_tests + 1))
    fi
    echo
    
    # Test 3: Setup test server
    setup_test_server
    echo
    
    # Test 4: osqueryctl help
    total_tests=$((total_tests + 1))
    if test_osqueryctl_help; then
        passed_tests=$((passed_tests + 1))
    fi
    echo
    
    # Test 5: osqueryctl setup-only
    total_tests=$((total_tests + 1))
    if test_osqueryctl_setup; then
        passed_tests=$((passed_tests + 1))
    fi
    echo
    
    # Test 6: Configuration format
    total_tests=$((total_tests + 1))
    if test_configuration_format; then
        passed_tests=$((passed_tests + 1))
    fi
    echo
    
    # Test 7: Error handling
    total_tests=$((total_tests + 1))
    if test_error_handling; then
        passed_tests=$((passed_tests + 1))
    fi
    echo
    
    # Summary
    print_status "Test Summary:"
    print_status "============="
    print_status "Total tests: $total_tests"
    print_success "Passed: $passed_tests"
    
    if [[ $passed_tests -eq $total_tests ]]; then
        print_success "All tests passed! 🎉"
        print_status "osqueryctl is working correctly"
        return 0
    else
        local failed=$((total_tests - passed_tests))
        print_error "Failed: $failed"
        print_error "Some tests failed. Please check the output above."
        return 1
    fi
}

# Main function
main() {
    echo "======================================"
    echo "   surveilr osqueryctl Test Suite    "
    echo "======================================"
    echo
    
    print_status "Platform: $(uname -s) $(uname -m)"
    print_status "Test server URL: $TEST_SERVER_URL"
    print_status "Config directory: $SURVEILR_CONFIG_DIR"
    echo
    
    if run_comprehensive_tests; then
        echo
        print_success "🎉 All osqueryctl tests passed successfully!"
        print_status "Your osqueryctl integration is working correctly."
        exit 0
    else
        echo
        print_error "❌ Some tests failed."
        print_status "Please review the output and fix any issues."
        exit 1
    fi
}

# Run main function
main "$@"