#!/usr/bin/env bash
#
# tap-jira.surveilr[singer].sh  
# Singer Jira Tap Capturable Executable for surveilr
#

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG_FILE="${TAP_JIRA_CONFIG:-${SCRIPT_DIR}/tap-jira-config.json}"
STATE_FILE="${TAP_JIRA_STATE:-${SCRIPT_DIR}/tap-jira-state.json}"
PROPERTIES_FILE="${TAP_JIRA_PROPERTIES:-${SCRIPT_DIR}/jira-properties.json}"

log() {
    echo "[tap-jira] $*" >&2
}

# Detect tap-jira binary
TAP_JIRA_BIN="${TAP_JIRA_BIN:-}"
if [ -z "$TAP_JIRA_BIN" ]; then
    if [ -n "${VIRTUAL_ENV:-}" ] && [ -f "${VIRTUAL_ENV}/bin/tap-jira" ]; then
        TAP_JIRA_BIN="${VIRTUAL_ENV}/bin/tap-jira"
    elif [ -f "$HOME/.singer-taps-env/bin/tap-jira" ]; then
        TAP_JIRA_BIN="$HOME/.singer-taps-env/bin/tap-jira"
    elif command -v tap-jira &> /dev/null; then
        TAP_JIRA_BIN="tap-jira"
    else
        log "ERROR: tap-jira not found"
        exit 1
    fi
fi

# Check config
if [ ! -f "$CONFIG_FILE" ]; then
    log "ERROR: Config file not found: $CONFIG_FILE"
    exit 1
fi

# Initialize state file
if [ ! -f "$STATE_FILE" ]; then
    echo '{}' > "$STATE_FILE"
fi

log "Config: $CONFIG_FILE"
log "Properties: $PROPERTIES_FILE"

# Generate and select streams in properties file
if [ ! -f "$PROPERTIES_FILE" ]; then
    log "Generating properties file..."
    "$TAP_JIRA_BIN" --config "$CONFIG_FILE" --discover 2>/dev/null > "$PROPERTIES_FILE"
    
    log "Selecting streams..."
    if command -v jq &> /dev/null; then
        jq '.streams |= map(.schema.selected = (
            .tap_stream_id == "issues" or 
            .tap_stream_id == "projects" or 
            .tap_stream_id == "users" or 
            .tap_stream_id == "worklogs" or 
            .tap_stream_id == "issue_comments" or
            .tap_stream_id == "sprints" or
            .tap_stream_id == "boards"
        ))' "$PROPERTIES_FILE" > "${PROPERTIES_FILE}.tmp" && mv "${PROPERTIES_FILE}.tmp" "$PROPERTIES_FILE"
    fi
fi

# Run tap-jira
"$TAP_JIRA_BIN" \
    --config "$CONFIG_FILE" \
    --properties "$PROPERTIES_FILE" \
    --state "$STATE_FILE" \
    2> >(while read -r line; do log "$line"; done) | tee >(
        if command -v jq &> /dev/null; then
            jq -c 'select(.type == "STATE") | .value' 2>/dev/null | tail -1 > "${STATE_FILE}.new" || true
        fi
    )

# Update state
if [ -f "${STATE_FILE}.new" ] && [ -s "${STATE_FILE}.new" ]; then
    mv "${STATE_FILE}.new" "$STATE_FILE"
    log "State updated"
else
    rm -f "${STATE_FILE}.new"
fi

log "Ingestion complete"