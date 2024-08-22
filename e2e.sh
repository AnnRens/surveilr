
# TODO: automatically upgrade surveilr
# TODO add tap tests from just file
# TODO: commands
# 1. add notebook orchestration
# 2. IMAP
# 3. use the piping method to execute orchestration
# 4. add multitenancy tests

#!/bin/bash

# Exit immediately if a command exits with a non-zero status
set -e

E2E_TEST_DIR="surveilr_e2e_test"
REPO_URL="https://github.com/opsfolio/resource-surveillance-commons.git"
REPO_DIR="resource-surveillance-commons"
ZIP_URL="https://synthetichealth.github.io/synthea-sample-data/downloads/10k_synthea_covid19_csv.zip"
ZIP_FILE="10k_synthea_covid19_csv.zip"
INGEST_DIR="ingest"

# Step 1: Check if surveilr is installed, if not, install it
if ! surveilr --version > /dev/null 2>&1; then
    echo "==> surveilr not found or not executable, installing surveilr..."
    curl -sL https://raw.githubusercontent.com/opsfolio/releases.opsfolio.com/main/surveilr/install.sh | sh
    echo "==> surveilr installed successfully."
    echo $(surveilr --version)
else
    echo "==> surveilr is already installed."
    echo $(surveilr --version)
fi


# Step 3: Clone the RSC repository, pull latest changes if it exists
if [ -d "$REPO_DIR" ]; then
    echo "==> Repository directory already exists, pulling latest changes..."
    cd "$REPO_DIR"
    git pull
    cd ..
else
    echo "==> Cloning the repository from $REPO_URL..."
    git clone "$REPO_URL"
    echo "==> Repository cloned successfully."
fi

# Step 2: Set up the E2E test directory
if [ -d "$E2E_TEST_DIR" ]; then
    rm -rf "$E2E_TEST_DIR"
fi
mkdir "$E2E_TEST_DIR" && cd "$E2E_TEST_DIR"

# Step 4: Download the necessary data file
if [ -f "$ZIP_FILE" ]; then
    echo "==> Data file already exists, skipping download."
else
    echo "==> Downloading the data file from $ZIP_URL..."
    wget "$ZIP_URL"
    echo "==> Data file downloaded successfully."
fi

# Step 5: Prepare the ingest directory and unzip the data file
echo "==> Preparing the ingest directory and unzipping data..."
mkdir -p "$INGEST_DIR"
cd "$INGEST_DIR"
unzip "../$ZIP_FILE"
cd ..
echo "==> Data unzipped successfully."

# Step 6: Run the ingest command with surveilr
echo "==> Running the ingest command with surveilr..."
surveilr ingest files -r ./$INGEST_DIR
echo "==> Ingest command executed successfully."

# Step 7: Run the transform-csv command with surveilr
echo "==> Running the transform-csv command with surveilr..."
surveilr orchestrate transform-csv
echo "==> Transform-csv command executed successfully."

# Step 8: Run the de-identification orchestration command with surveilr
echo "==> Running the de-identification orchestration command with surveilr..."
surveilr orchestrate -n "dd" -s https://raw.githubusercontent.com/opsfolio/resource-surveillance-commons/main/pattern/privacy/anonymize-sample/de-identification/deidentification.sql -s "$REPO_DIR/pattern/privacy/anonymize-sample/de-identification/"
echo "==> De-identification orchestration command executed successfully."

echo "==> E2E testing completed successfully."

# Cleanup
cd .. && rm -rf "$E2E_TEST_DIR"
