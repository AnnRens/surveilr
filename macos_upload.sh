#!/bin/bash

# Exit script if any command fails
set -e

# Extract the tag name from the current repository's ref
TAG_NAME=${GITHUB_REF#refs/tags/}
# TAG_NAME="0.7.3"

# Define the target file to upload
FILE_TO_UPLOAD="resource-surveillance_${GITHUB_REF_NAME}_${MATRIX_TRIPLE_TARGET}.zip"

# Define your target repository
TARGET_REPO="opsfolio/releases.opsfolio.com"

# Personal Access Token for GitHub API
PERSONAL_ACCESS_TOKEN=$1


# Check if the release already exists
RELEASE_ID=$(curl -s -H "Authorization: token $PERSONAL_ACCESS_TOKEN" \
                 -H "Accept: application/vnd.github.v3+json" \
                 https://api.github.com/repos/$TARGET_REPO/releases/tags/$TAG_NAME \
                 | jq -r .id)

echo "$RELEASE_ID"

# If the release does not exist, create it
if [ "$RELEASE_ID" = "null" ]; then
  RELEASE_DATA=$(curl -s -X POST -H "Authorization: token $PERSONAL_ACCESS_TOKEN" \
                      -H "Content-Type: application/json" \
                      -H "Accept: application/vnd.github.v3+json" \
                      -d "{\"tag_name\": \"$TAG_NAME\", \"name\": \"$TAG_NAME\", \"body\": \"Release $TAG_NAME\", \"draft\": false, \"prerelease\": false}" \
                      https://api.github.com/repos/$TARGET_REPO/releases)
  RELEASE_ID=$(echo $RELEASE_DATA | jq -r .id)
fi

# Upload the artifact to the release
UPLOAD_URL="https://uploads.github.com/repos/$TARGET_REPO/releases/$RELEASE_ID/assets?name=$(basename $FILE_TO_UPLOAD)"
curl -s -X POST -H "Authorization: token $PERSONAL_ACCESS_TOKEN" \
     -H "Content-Type: application/zip" \
     --data-binary @$FILE_TO_UPLOAD \
     $UPLOAD_URL
echo "Uploaded $FILE_TO_UPLOAD to release $TAG_NAME in repository $TARGET_REPO"
