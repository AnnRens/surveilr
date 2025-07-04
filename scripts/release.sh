#!/bin/bash

# release.sh - Bash conversion of release.ts
# Creates a release for the x86_64-unknown-linux-gnu target

set -euo pipefail

# Get script directory to find upload.sh
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Source the upload functions
source "$SCRIPT_DIR/upload.sh"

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

# Function to find binary in target directory
find_binary() {
    local target="$1"
    local binary_name="$2"
    local target_dir="target/$target/release"
    
    # Look for the binary using find (matching the original Deno script logic)
    find "$target_dir" -maxdepth 1 -type f -executable \( -name "$binary_name" -o -name "$binary_name.*" \) | head -1
}

# Main function
main() {
    local base_dir="$(pwd)"
    local output_dir="$base_dir/releases"
    
    # Environment variables with defaults (matching original script)
    local src_dir="${SRC_DIR:-src/surveilr_ux_cli}"
    local minify="${MINIFY:-true}"
    local toolchain_version="${TOOLCHAIN_VERSION:-}"
    
    # Get GitHub token and tag from environment or arguments
    local gh_token="${GH_TOKEN:-${1:-}}"
    local gh_tag="${GH_TAG:-${2:-}}"
    
    if [ -z "$gh_token" ]; then
        log_error "GH_TOKEN is not set or was not passed as an arg"
        exit 1
    fi
    
    if [ -z "$gh_tag" ]; then
        log_error "GH_TAG is not set or was not passed as an arg"
        exit 1
    fi
    
    log_step "Compiling surveilr v$gh_tag"
    
    # Create and clean output directory
    mkdir -p "$output_dir"
    rm -rf "${output_dir:?}"/*
    
    # Handle source directory switching (matching original logic)
    if [ -z "$src_dir" ]; then
        if [ -z "${INPUT_SRC_DIR:-}" ]; then
            log_info "No srcDir is set, using repo base dir"
        else
            log_step "Switching to src dir \"${INPUT_SRC_DIR}\""
            cd "${INPUT_SRC_DIR}"
        fi
    else
        log_step "Switching to src dir \"$src_dir\""
        cd "$src_dir"
    fi
    
    # Define targets - musl for maximum compatibility with older systems
    local targets=("x86_64-unknown-linux-musl")
    
    echo "{ \"targets\": [\"${targets[*]}\"], \"ghTag\": \"$gh_tag\", \"ghToken\": \"[REDACTED]\" }"
    
    # Process each target
    for rust_target in "${targets[@]}"; do
        log_step "Processing target: $rust_target"
        
        # Setup toolchain (components already installed in Dockerfile)
        log_step "Setting up toolchain for $rust_target"
        if [ -n "$toolchain_version" ]; then
            rustup default "$toolchain_version"
        fi
        
        # Check if target is already installed, add if not
        if ! rustup target list --installed | grep -q "$rust_target"; then
            rustup target add "$rust_target"
        fi
        
        # Check if rustfmt is already installed, add if not  
        if ! rustup component list --installed | grep -q "rustfmt"; then
            rustup component add rustfmt
        fi
        
        log_step "Building for target: $rust_target"
        
        # Get list of binaries from Cargo.toml (matching original Deno script)
        local cargo_manifest
        cargo_manifest=$(cargo read-manifest)
        
        # Extract binary names using jq (matching original TypeScript logic)
        local binaries
        binaries=$(echo "$cargo_manifest" | jq -r '.targets[] | select(.kind[] == "bin") | .name' | tr '\n' ' ')
        
        if [ -z "$binaries" ]; then
            log_error "No binaries found in Cargo.toml"
            exit 1
        fi
        
        log_step "Found binaries: $binaries"
        
        # Build each binary
        for binary in $binaries; do
            log_step "Building $binary..."
            
            # Set environment variables for musl static linking
            export RUST_BACKTRACE=1
            export PKG_CONFIG_PATH="/usr/lib/pkgconfig"
            export LIBSQLITE3_FLAGS="-DSQLITE_ENABLE_MATH_FUNCTIONS"
            export CARGO_TARGET_DIR="./target"
            export RUSTFLAGS="-C target-feature=+crt-static"
            
            # Build with features (matching original)
            local features="--features=all"
            cargo build $features --release --target "$rust_target" --bin "$binary"
            
            # Find the built binary (using same logic as Deno script)
            local output
            output=$(find_binary "$rust_target" "$binary")
            
            if [ -z "$output" ] || [ ! -f "$output" ]; then
                log_error "Error: Unable to find output"
                exit 1
            fi
            
            # Minify if requested (matching original logic)
            if [ "$minify" = "true" ]; then
                log_step "Minifying $output..."
                strip "$output"
                # Note: upx was commented out in original, so not including it
            fi
            
            log_step "Saving $output..."
            
            # Package based on target - musl always creates tar.gz
            log_step "Packaging $binary for $rust_target..."
            local package_name="resource-surveillance_${gh_tag}_${rust_target}"
            local tar_name="${package_name}.tar.gz"
            local tar_path="$output_dir/$tar_name"
            
            tar -czvf "$tar_path" -C "$(dirname "$output")" "$(basename "$output")"
            uploadFileToGithub "$gh_token" "$gh_tag" "$tar_path"
            
            # Clean up binary (matching original)
            rm "$output"
        done
    done
    
    log_step "Release process completed successfully!"
}

# Handle errors (matching original try/catch logic)
trap 'log_error "Command exited with non-zero exit code"; exit 1' ERR

# Run main function with all arguments
main "$@"