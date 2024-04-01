#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

# Set environment variable
export SURVEILR_STATEDB_FS_PATH="/tmp/resource-surveillance-$(hostname).sqlite.db"
export RSSD_DEST_PATH="/home/resource-surveillance/RSSD"

# Remove the current file if it exists
if [ -e "$SURVEILR_STATEDB_FS_PATH" ]; then
  rm "$SURVEILR_STATEDB_FS_PATH" || true  # Ignore errors during removal
fi

# Function to install eget if not found
install_eget() {
  curl https://zyedidia.github.io/eget.sh | bash
}

# Check if eget is installed, if not, install it
if ! command -v eget &>/dev/null; then
  echo "eget not found. Installing..."
  install_eget
fi

# Use eget to fetch the latest surveilr binary
eget opsfolio/resource-surveillance --asset tar.gz

# Move surveilr binary to /usr/local/bin (you may need sudo privileges)
sudo mv surveilr /usr/local/bin/


# Define the GitHub repository and directory URL
GITHUB_REPO_URL="https://api.github.com/repos/opsfolio/resource-surveillance/contents/support/tasks/typical"

# Fetch all file URLs using GitHub API and filter based on criteria
DEVICE_JSONL=$(curl -s "$GITHUB_REPO_URL" | grep -o 'https://raw.githubusercontent.com[^"]*' | grep 'device-.*\.jsonl$')

# Loop through the filtered URLs and execute surveilr ingest tasks
for url in $DEVICE_JSONL; do
    filename=$(basename "$url")
    echo "Processing file: $filename"
    curl -sL "$url" | surveilr ingest tasks
done

# Copy the created file to AWS using rclone
rclone -vv copy "${SURVEILR_STATEDB_FS_PATH}" sftp:${RSSD_DEST_PATH}
