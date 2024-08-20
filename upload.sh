#!/bin/bash
# This script uploads releases to GitHub
set -euo pipefail

# Variables
OWNER="opsfolio"
REPO="releases.opsfolio.com"
RELEASE_TITLE="surveilr $GH_TAG"
RELEASE_NOTES="Release notes for Resource Surveillance (\`surveilr\`) $GH_TAG"
BASE_DIR=$(pwd)
RELEASES_DIR="$BASE_DIR/releases"


# Ensure GH_TOKEN is available
if [ -z "${GH_TOKEN:-}" ]; then
    echo "Error: GH_TOKEN is not set."
    exit 1
fi

# Ensure GH_TAG is available
if [ -z "${GH_TAG:-}" ]; then
    echo "Error: GH_TAG is not set."
    exit 1
fi


create_release_response=$(curl -s -X POST -H "Authorization: token $GH_TOKEN" -H "Accept: application/vnd.github.v3+json" \
https://api.github.com/repos/$OWNER/$REPO/releases \
-d @- << EOF
{
  "tag_name": "$GH_TAG",
  "name": "$RELEASE_TITLE",
  "body": "$RELEASE_NOTES",
  "draft": false,
  "prerelease": false
}
EOF
)
# TODO: check if tag has been created, if yes, upload files, if not create tag

# Extract the upload URL for assets from the response
upload_url=$(echo "$create_release_response" | jq -r .upload_url | sed -e "s/{?name,label}//")


# Uncomment this line if running locally
# cd "$RELEASES_DIR"

for binary_file in resource-surveillance*"$GH_TAG"*; do
    echo "Uploading $binary_file..."
    curl -s -X POST -H "Authorization: token $GH_TOKEN" -H "Content-Type: application/octet-stream" \
    --data-binary @"$binary_file" \
    "$upload_url?name=$(basename "$binary_file")"
done
