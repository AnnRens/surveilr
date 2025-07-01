#!/bin/bash

# upload.sh - Bash conversion of upload.ts
# Handles GitHub release creation and file uploads

set -euo pipefail

# Color codes for logging
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

log_step() {
    echo -e "${BLUE}[STEP]${NC} $1"
}

log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Function: uploadFileToGithub
# Converts the uploadFileToGithub function from upload.ts
uploadFileToGithub() {
    local gh_token="$1"
    local gh_tag="$2"
    local file_path="$3"
    
    local owner="opsfolio"
    local repo="releases.opsfolio.com"
    local base_url="https://api.github.com/repos/$owner/$repo"
    local filename=$(basename "$file_path")
    
    log_step "Checking if tag $gh_tag exists..."
    
    # Check if tag exists
    local tag_check_response
    tag_check_response=$(curl -s -w "%{http_code}" -o /tmp/tag_check.json \
        -H "Authorization: token $gh_token" \
        -H "Accept: application/vnd.github.v3+json" \
        "$base_url/git/refs/tags/$gh_tag")
    
    local release_url=""
    
    if [ "$tag_check_response" = "200" ]; then
        log_step "Tag $gh_tag exists, finding the release..."
        
        # Get existing release
        local release_response
        release_response=$(curl -s -w "%{http_code}" -o /tmp/release_check.json \
            -H "Authorization: token $gh_token" \
            -H "Accept: application/vnd.github.v3+json" \
            "$base_url/releases/tags/$gh_tag")
        
        if [ "$release_response" = "200" ]; then
            release_url=$(jq -r '.upload_url' /tmp/release_check.json | sed 's/{?name,label}//')
        else
            log_error "Failed to find release for tag $gh_tag."
            return 1
        fi
    else
        log_step "Tag $gh_tag does not exist, creating release..."
        
        # Create new release
        local create_response
        create_response=$(curl -s -w "%{http_code}" -o /tmp/create_release.json \
            -X POST \
            -H "Authorization: token $gh_token" \
            -H "Accept: application/vnd.github.v3+json" \
            -H "Content-Type: application/json" \
            "$base_url/releases" \
            -d "{
                \"tag_name\": \"$gh_tag\",
                \"name\": \"Release $gh_tag\",
                \"body\": \"Release notes for Resource Surveillance $gh_tag\",
                \"draft\": false,
                \"prerelease\": false
            }")
        
        if [ "$create_response" = "201" ]; then
            release_url=$(jq -r '.upload_url' /tmp/create_release.json | sed 's/{?name,label}//')
        else
            log_error "Failed to create release for tag $gh_tag:"
            cat /tmp/create_release.json
            return 1
        fi
    fi
    
    if [ -n "$release_url" ]; then
        log_step "Uploading file $filename to release $gh_tag..."
        
        # Upload the file
        local upload_response
        upload_response=$(curl -s -w "%{http_code}" -o /tmp/upload_response.json \
            -X POST \
            -H "Authorization: token $gh_token" \
            -H "Content-Type: application/octet-stream" \
            --data-binary "@$file_path" \
            "$release_url?name=$filename")
        
        if [ "$upload_response" = "201" ]; then
            log_step "Successfully uploaded $filename to release $gh_tag"
        else
            log_error "Failed to upload file $filename:"
            cat /tmp/upload_response.json
            return 1
        fi
    else
        log_error "No release URL available"
        return 1
    fi
    
    # Cleanup temp files
    rm -f /tmp/tag_check.json /tmp/release_check.json /tmp/create_release.json /tmp/upload_response.json
}

# Function: uploadBinaries  
# Converts the uploadBinaries function from upload.ts
uploadBinaries() {
    local gh_token="$1"
    local gh_tag="$2"
    local output_dir="$3"
    
    if [ -z "$gh_token" ]; then
        log_error "GH_TOKEN is not set."
        exit 1
    fi
    
    if [ -z "$gh_tag" ]; then
        log_error "GH_TAG is not set."
        exit 1
    fi
    
    local owner="opsfolio"
    local repo="releases.opsfolio.com"
    local release_title="surveilr $gh_tag"
    local release_notes="Release notes for Resource Surveillance (\`surveilr\`) $gh_tag"
    local base_dir="$(pwd)"
    local releases_dir="${output_dir:-$base_dir/releases}"
    
    # Create release
    log_step "Creating release..."
    local create_response
    create_response=$(curl -s -w "%{http_code}" -o /tmp/create_release_batch.json \
        -X POST \
        -H "Authorization: token $gh_token" \
        -H "Accept: application/vnd.github.v3+json" \
        -H "Content-Type: application/json" \
        "https://api.github.com/repos/$owner/$repo/releases" \
        -d "{
            \"tag_name\": \"$gh_tag\",
            \"name\": \"$release_title\",
            \"body\": \"$release_notes\",
            \"draft\": false,
            \"prerelease\": false
        }")
    
    if [ "$create_response" != "201" ]; then
        log_error "Failed to create release:"
        cat /tmp/create_release_batch.json
        exit 1
    fi
    
    log_step "Created Release notes and tag"
    
    local upload_url
    upload_url=$(jq -r '.upload_url' /tmp/create_release_batch.json | sed 's/{?name,label}//')
    
    if [ -z "$upload_url" ] || [ "$upload_url" = "null" ]; then
        log_error "Upload URL is not available."
        exit 1
    fi
    
    log_step "Moving into release directory: $releases_dir"
    cd "$releases_dir"
    ls -la
    
    # Upload all matching files (updated for musl naming)
    for file in resource-surveillance*"$gh_tag"*; do
        if [ -f "$file" ]; then
            log_step "Uploading $file..."
            
            local upload_response
            upload_response=$(curl -s -w "%{http_code}" -o /tmp/upload_file.json \
                -X POST \
                -H "Authorization: token $gh_token" \
                -H "Content-Type: application/octet-stream" \
                --data-binary "@$file" \
                "$upload_url?name=$file")
            
            if [ "$upload_response" = "201" ]; then
                log_step "Successfully uploaded $file"
            else
                log_error "Failed to upload $file:"
                cat /tmp/upload_file.json
            fi
        fi
    done
    
    log_info "All files processed"
    
    # Cleanup
    rm -f /tmp/create_release_batch.json /tmp/upload_file.json
}

# Export functions for use in other scripts
# (In bash, we just make them available when sourced)

# If script is run directly, show usage
if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
    echo "Usage: source upload.sh"
    echo "Then call: uploadFileToGithub <token> <tag> <file_path>"
    echo "Or call: uploadBinaries <token> <tag> <output_dir>"
fi