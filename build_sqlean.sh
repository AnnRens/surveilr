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

# Check if the base directory is passed as an argument
if [ "$#" -ne 1 ]; then
    echo "Usage: $0 <base_directory>"
    echo "Example: $0 /path/to/resource-surveillance"
    exit 1
fi

# Get the base directory from the first argument
BASE_DIR="$1"

# Define the destination directory
DEST_DIR="${BASE_DIR}/src/resource_serde/src/functions/extensions/sqlean/linux"

# Ensure the destination directory exists
if [ -d "$DEST_DIR" ]; then
    echo "🗑️ Cleaning up existing contents in $DEST_DIR..."
    rm -rf "${DEST_DIR:?}"/*
else
    mkdir -p "$DEST_DIR"
fi

# Define variables
REPO_URL="https://github.com/nalgeon/sqlean.git"
CLONE_DIR="/tmp/surveilr-extensions/sqlean"

# Step 1: Clone the repository
if [ -d "$CLONE_DIR" ]; then
    echo "🗑️ Cleaning up existing clone directory..."
    rm -rf "$CLONE_DIR"
fi
echo "📥 Cloning Sqlean repository..."
git clone "$REPO_URL" "$CLONE_DIR"

# Step 2: Change into the repository directory
cd "$CLONE_DIR"

# Step 3: Prepare the source
echo "🔄 Downloading SQLite amalgamation..."
make prepare-dist download-sqlite download-external

# Step 4: Compile the extensions
echo "⚙️ Compiling Sqlean extensions for Linux..."
make compile-linux-x86

# Step 5: Copy compiled extensions to the destination
echo "📤 Copying compiled extensions to $DEST_DIR..."
cp dist/x86/*.so "$DEST_DIR"

# Step 6: Clean up
echo "🗑️ Cleaning up temporary files..."
rm -rf "$CLONE_DIR"

# Step 7: Verify the extensions
echo "✅ Verifying the compiled extensions in $DEST_DIR..."
ls -l "$DEST_DIR"

echo "🎉 All done!"
