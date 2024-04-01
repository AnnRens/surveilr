#!/bin/bash
# This script uploads releases to github
set -euo pipefail

# Variables
OWNER="opsfolio"
REPO="resource-surveillance"
RELEASE_TITLE="Release Title $TAG"
RELEASE_NOTES="Release notes for $TAG"

echo "$GH_TOKEN" | gh auth login --with-token

# Create a new GitHub release
gh release create "$TAG" ./releases/* \
    --repo "$OWNER/$REPO" \
    --title "$RELEASE_TITLE" \
    --notes "$RELEASE_NOTES"
