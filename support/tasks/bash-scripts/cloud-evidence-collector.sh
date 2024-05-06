#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

# Set environment variable
export SURVEILR_STATEDB_FS_PATH="/tmp/resource-surveillance-cloud.sqlite.db"
export RSSD_DEST_PATH="/home/resource-surveillance/RSSD"
export GITHUB_TOKEN_FILE="$HOME/.engrsb/secrets.d/surveilr.env"

# Load GitHub token from file
source "$GITHUB_TOKEN_FILE"

# Set the directory for cnquery-packs
CNQUERY_PACKS_DIR="$HOME/cnquery-packs"

# Check if cnquery-packs directory already exists
if [ ! -d "$CNQUERY_PACKS_DIR" ]; then
  # Clone Cnquery-packs to the user home folder
  cd "$HOME"
  git clone https://github.com/mondoohq/cnquery-packs
else
  echo "cnquery-packs repository already exists. Skipping cloning."
fi

# Remove the current file if it exists
if [ -e "$SURVEILR_STATEDB_FS_PATH" ]; then
  rm "$SURVEILR_STATEDB_FS_PATH" || true  # Ignore errors during removal
fi

# Function to install eget if not found
install_eget() {
    curl -sSL https://zyedidia.github.io/eget.sh | bash
}

# Check if surveilr is installed and upgrade it if it is
if command -v surveilr &>/dev/null; then
    echo "surveilr is installed. Upgrading..."
   ./surveilr upgrade
else
    # If surveilr is not installed, check if eget is installed, if not, install it
    if ! command -v eget &>/dev/null; then
        echo "eget not found. Installing..."
        install_eget
    fi

    # Use eget to fetch the latest surveilr binary
    eget opsfolio/releases.opsfolio.com --asset tar.gz
fi

# Define the GitHub repository and directory URL
GITHUB_API_URL="https://api.github.com/repos/opsfolio/resource-surveillance/contents/support/tasks/typical"


# Fetch JSONL file URLs using GitHub API and filter to include only 'device' and exclude 'cloud'
CLOUD_JSONL=$(curl -s -H "Authorization: token $GITHUB_TOKEN" "$GITHUB_API_URL" | jq -r '.[] | select(.name | test("cloud") and endswith(".jsonl")) | .download_url')

# Loop through the filtered URLs and execute surveilr ingest tasks
for url in $CLOUD_JSONL; do
    filename=$(basename "$url")
    echo "Processing file: $filename"
    curl -sL "$url" | ./surveilr ingest tasks
done

# Copy the created file to AWS using rclone
rclone -vv copy "${SURVEILR_STATEDB_FS_PATH}" sftp:${RSSD_DEST_PATH}
