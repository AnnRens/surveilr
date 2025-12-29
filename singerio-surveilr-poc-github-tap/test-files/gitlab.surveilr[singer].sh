#!/usr/bin/env bash
#
# tap-gitlab.surveilr[singer].sh  
# Singer GitLab Tap Capturable Executable for surveilr
#

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG_FILE="${TAP_GITLAB_CONFIG:-${SCRIPT_DIR}/tap-gitlab-config.json}"
STATE_FILE="${TAP_GITLAB_STATE:-${SCRIPT_DIR}/tap-gitlab-state.json}"
PROPERTIES_FILE="${TAP_GITLAB_PROPERTIES:-${SCRIPT_DIR}/gitlab-properties.json}"

log() {
    echo "[tap-gitlab] $*" >&2
}

# Detect tap-gitlab binary
TAP_GITLAB_BIN="${TAP_GITLAB_BIN:-}"
if [ -z "$TAP_GITLAB_BIN" ]; then
    if [ -n "${VIRTUAL_ENV:-}" ] && [ -f "${VIRTUAL_ENV}/bin/tap-gitlab" ]; then
        TAP_GITLAB_BIN="${VIRTUAL_ENV}/bin/tap-gitlab"
    elif [ -f "$HOME/.singer-taps-env/bin/tap-gitlab" ]; then
        TAP_GITLAB_BIN="$HOME/.singer-taps-env/bin/tap-gitlab"
    elif command -v tap-gitlab &> /dev/null; then
        TAP_GITLAB_BIN="tap-gitlab"
    else
        log "ERROR: tap-gitlab not found"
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
    # Convert multiple JSON lines to single catalog object
    "$TAP_GITLAB_BIN" --config "$CONFIG_FILE" --discover 2>/dev/null | \
        jq -s '{"streams": map(select(.type == "SCHEMA") | {
            "tap_stream_id": .stream,
            "schema": .schema,
            "metadata": []
        })}' > "$PROPERTIES_FILE"
    
    log "Selecting streams..."
    if command -v jq &> /dev/null; then
        jq '.streams |= map(.schema.selected = (
            .tap_stream_id == "projects" or 
            .tap_stream_id == "issues" or 
            .tap_stream_id == "merge_requests" or 
            .tap_stream_id == "commits" or 
            .tap_stream_id == "users" or
            .tap_stream_id == "branches" or
            .tap_stream_id == "tags" or
            .tap_stream_id == "pipelines" or
            .tap_stream_id == "releases"
        ))' "$PROPERTIES_FILE" > "${PROPERTIES_FILE}.tmp" && mv "${PROPERTIES_FILE}.tmp" "$PROPERTIES_FILE"
    fi
fi

# Run tap-gitlab
"$TAP_GITLAB_BIN" \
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