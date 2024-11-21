#!/bin/bash

# Exit immediately on any error
set -e

# Function to handle errors and log them
error_handler() {
    echo "❌ Error occurred at line $1 while executing: $BASH_COMMAND"
    exit 1
}

# Trap errors and call the error handler
trap 'error_handler $LINENO' ERR

# Validate input arguments
if [ "$#" -ne 2 ]; then
    echo "Usage: $0 <extension_type> <base_directory>"
    echo "extension_type: 'sqlean' or 'jsonschema'"
    echo "base_directory: Path to the resource-surveillance directory"
    exit 1
fi

EXTENSION_TYPE="$1"
BASE_DIR="$2"

# Define variables for Sqlean
if [ "$EXTENSION_TYPE" == "sqlean" ]; then
    REPO_URL="https://github.com/nalgeon/sqlean.git"
    CLONE_DIR="/tmp/surveilr-extension/sqlean"
    DEST_DIR="${BASE_DIR}/src/resource_serde/src/functions/extensions/sqlean/linux"
    BUILD_CMD="make compile-linux-x86"
    BUILD_DIR="dist/x86"

# Define variables for Jsonschema
elif [ "$EXTENSION_TYPE" == "jsonschema" ]; then
    REPO_URL="https://github.com/asg017/sqlite-jsonschema.git"
    CLONE_DIR="/tmp/surveilr-extension/jsonschema"
    DEST_DIR="${BASE_DIR}/src/resource_serde/src/functions/extensions/sqlite-jsonschema/linux"
    BUILD_CMD="make loadable-release"
    BUILD_DIR="dist/release"

else
    echo "Invalid extension type: $EXTENSION_TYPE"
    echo "Supported types: 'sqlean' or 'jsonschema'"
    exit 1
fi

# Ensure the destination directory exists
if [ -d "$DEST_DIR" ]; then
    echo "🗑️ Cleaning up existing contents in $DEST_DIR..."
    rm -rf "${DEST_DIR:?}"/*
else
    mkdir -p "$DEST_DIR"
fi

# Step 1: Clone the repository
if [ -d "$CLONE_DIR" ]; then
    echo "🗑️ Cleaning up existing clone directory..."
    rm -rf "$CLONE_DIR"
fi
echo "📥 Cloning $EXTENSION_TYPE repository..."
git clone "$REPO_URL" "$CLONE_DIR"

# Step 2: Change into the repository directory
cd "$CLONE_DIR"

# Step 3: Prepare for building
if [ "$EXTENSION_TYPE" == "sqlean" ]; then
    echo "🔄 Downloading dependencies for Sqlean..."
    make prepare-dist download-sqlite download-external
fi

# Step 4: Build the extensions
echo "⚙️ Building $EXTENSION_TYPE extensions..."
eval "$BUILD_CMD"

# Step 5: Copy the built extensions to the destination
echo "📤 Copying built extensions to $DEST_DIR..."
if [ "$EXTENSION_TYPE" == "sqlean" ]; then
    cp "$BUILD_DIR"/*.so "$DEST_DIR"
else
    cp "$BUILD_DIR"/jsonschema0.so "$DEST_DIR"
fi

# Step 6: Clean up
echo "🗑️ Cleaning up temporary files..."
rm -rf "$CLONE_DIR"

# Step 7: Verify the extensions
echo "✅ Verifying the built extensions in $DEST_DIR..."
ls -l "$DEST_DIR"

echo "🎉 All done!"
