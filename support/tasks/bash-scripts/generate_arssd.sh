#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

# Set environment variable
export RSSD_DEST_PATH="/home/resource-surveillance/RSSD"
export ARSSD_PATH="/opt/suite-opsfolio-com/infra-evidence"

# Create the RSSD_DEST_PATH directory if it doesn't exist
mkdir -p "$RSSD_DEST_PATH"

# Navigate to the RSSD_DEST_PATH directory
cd ${RSSD_DEST_PATH}

# Check if the file exists and remove it if found
if [ -e "resource-surveillance-aggregated.sqlite.db" ]; then
    rm -f resource-surveillance-aggregated.sqlite.db
    echo "Removed existing file: resource-surveillance-aggregated.sqlite.db"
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
eget opsfolio/releases.opsfolio.com --asset tar.gz

# Move surveilr binary to /usr/local/bin (you may need sudo privileges)
sudo mv surveilr /usr/local/bin/

# Execute surveilr admin merge
surveilr admin merge

###Copy nmap db file from S3bucket
s3cmd get s3://opsfolio-nmap/nmap.zip

# Copy the ARSSD file to the docker 'suite-opsfolio' infra-evidence volume path
cp ${RSSD_DEST_PATH}/resource-surveillance-aggregated.sqlite.db ${ARSSD_PATH}

# Remove all resource-surveillance files except resource-surveillance-aggregated.sqlite.db
#for file in ${RSSD_DEST_PATH}/resource-surveillance-*.sqlite.db; do
    if [ "$file" != "${RSSD_DEST_PATH}/resource-surveillance-aggregated.sqlite.db" ]; then
        rm -f "$file"
        echo "Removed $file"
    fi
done