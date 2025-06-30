#!/bin/bash

# releasectl.sh - surveilr release controller

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
NC='\033[0m'

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

# Show usage
show_usage() {
    echo "Usage: $0 <tag>"
    echo "Example: $0 v1.2.3"
}

main() {
    local gh_tag="${1:-}"
    
    if [ -z "$gh_tag" ]; then
        log_error "GH_TAG argument is required."
        show_usage
        exit 1
    fi
    
    if [ -z "${GH_TOKEN:-}" ]; then
        log_error "GH_TOKEN env is not set."
        exit 1
    fi
    
    # Core release process
    log_info "Starting release for tag: $gh_tag"
    
    git pull
    sudo rm -rf releases/*
    
    export GH_TAG="$gh_tag"
    sudo --preserve-env=GH_TOKEN,GH_TAG just release
    
    log_info "Release completed!"
}

main "$@"