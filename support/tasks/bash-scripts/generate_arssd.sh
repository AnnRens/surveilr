#!/usr/bin/env bash
set -o errexit -o nounset -o pipefail

# Set environment variable
export RSSD_DEST_PATH="/home/resource-surveillance/RSSD"
export NMAP_DEST_PATH="/home/resource-surveillance/nmap"
export ARSSD_PATH="/opt/suite-opsfolio-com/infra-evidence"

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

# Check if surveilr is installed and upgrade it if it is
if command -v surveilr &>/dev/null; then
    echo "surveilr is installed. Upgrading..."
    surveilr upgrade
else
    # If surveilr is not installed, check if eget is installed, if not, install it
    if ! command -v eget &>/dev/null; then
        echo "eget not found. Installing..."
        install_eget
    fi

    # Use eget to fetch the latest surveilr binary
    eget opsfolio/resource-surveillance --asset tar.gz

    # Move surveilr binary to /usr/local/bin (you may need sudo privileges)
    sudo mv surveilr /usr/local/bin/
fi

# Execute surveilr admin merge
surveilr admin merge

# Check if the destination file already exists
if [ -f "${NMAP_DEST_PATH}/nmap.zip" ]; then
    echo "File 'nmap.zip' already exists at '${NMAP_DEST_PATH}'. Backing up the existing file..."
    mv "${NMAP_DEST_PATH}/nmap.zip" "${NMAP_DEST_PATH}/nmap.zip.bak"
fi

# Copy nmap db file from S3 bucket to the specified location
s3cmd get s3://opsfolio-nmap/nmap.zip "${NMAP_DEST_PATH}"

# Unzip the nmap.zip file to the specified location without prompting
unzip -o "${NMAP_DEST_PATH}/nmap.zip" -d "${NMAP_DEST_PATH}"

# Dump the contents of the nmap.db SQLite database into the ARSSD database
sqlite3 "${NMAP_DEST_PATH}/nmap.db" '.dump' | sqlite3 "${RSSD_DEST_PATH}/resource-surveillance-aggregated.sqlite.db"

# Copy the ARSSD file to the docker 'suite-opsfolio' infra-evidence volume path
cp ${RSSD_DEST_PATH}/resource-surveillance-aggregated.sqlite.db ${ARSSD_PATH}

# Check if aggregated-rssd.db exists
if [ -f "${ARSSD_PATH}/aggregated-rssd.db" ]; then
    # Generate a timestamp for the backup file name
    timestamp=$(date +"%Y%m%d_%H%M%S")
    backup_file="${ARSSD_PATH}/aggregated-rssd_${timestamp}.db"
    
    echo "File 'aggregated-rssd.db' already exists at '${ARSSD_PATH}'. Backing up the existing file to '${backup_file}'..."
    mv "${ARSSD_PATH}/aggregated-rssd.db" "${backup_file}"
fi

# Rename resource-surveillance-aggregated.sqlite.db to aggregated-rssd.db
mv "${ARSSD_PATH}/resource-surveillance-aggregated.sqlite.db" "${ARSSD_PATH}/aggregated-rssd.db"


# Remove all resource-surveillance files except resource-surveillance-aggregated.sqlite.db
for file in ${RSSD_DEST_PATH}/resource-surveillance-*.sqlite.db; do
    if [ "$file" != "${RSSD_DEST_PATH}/resource-surveillance-aggregated.sqlite.db" ]; then
        rm -f "$file"
        echo "Removed $file"
    fi
done
