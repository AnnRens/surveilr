#!/bin/bash

set -eu -o pipefail

source ./common.sh

# install_dependencies() {
#     if ! dpkg -l | grep -qw mingw-w64; then
#         info "Installing mingw-w64..."
#         apt-get update && apt-get install -y mingw-w64
#     fi

#     if ! dpkg -l | grep -qw musl-tools; then
#         info "Installing musl-tools..."
#         apt-get update && apt-get install -y musl-tools
#     fi
# }

crash() {
    error "Command exited with non-zero exit code"
    exit 1
}

trap 'crash' ERR
SRC_DIR="src/surveilr_ux_cli"
MINIFY="true"
BASE_DIR=$(pwd)
# echo "=========$BASE_DIR"

OUTPUT_DIR="$BASE_DIR/releases/"
rm -rf "$OUTPUT_DIR*"

if [ -z "${SRC_DIR+0}" ]; then
  if [ -z "${INPUT_SRC_DIR+0}" ]; then
    info "No SRC_DIR is set, using repo base dir"
  else
    info "Switching to src dir \"$INPUT_SRC_DIR\""
    cd "$INPUT_SRC_DIR"
  fi
else
  info "Switching to src dir \"$SRC_DIR\""
  cd "$SRC_DIR"
fi


# TARGETS=("x86_64-pc-windows-gnu" "x86_64-unknown-linux-musl")
TARGETS=("x86_64-unknown-linux-musl")

for RUSTTARGET in "${TARGETS[@]}"; do
    info "Processing target: $RUSTTARGET"
    case ${RUSTTARGET} in
        "x86_64-pc-windows-gnu")
            # suppress nasm warnings
            export CFLAGS="-Wno-maybe-uninitialized"
            export CXXFLAGS="-Wno-maybe-uninitialized"
            ;;
        "x86_64-unknown-linux-musl")
            # Specific setup for x86_64-unknown-linux-musl can go here
            ;;
        "x86_64-apple-darwin")

        ;;
        *)
            error "${RUSTTARGET} is not supported by this script"
            exit 1
            ;;
    esac

    # install_dependencies

    info "Setting up toolchain for ${RUSTTARGET}"
    TOOLCHAIN_VERSION="${TOOLCHAIN_VERSION:-""}"
    if [ -n "$TOOLCHAIN_VERSION" ]; then
        rustup default "$TOOLCHAIN_VERSION" >&2
    fi
    rustup target add "$RUSTTARGET" >&2
    rustup component add rustfmt

    info "Building for target: $RUSTTARGET"

    BINARIES="$(cargo read-manifest | jq -r ".targets[] | select(.kind[] | contains(\"bin\")) | .name")"
    echo "Found binaries: $BINARIES" 

    OUTPUT_LIST=""
    for BINARY in $BINARIES; do
    info "Building $BINARY..."

    if [ -x "./build.sh" ]; then
        OUTPUT=$(./build.sh "${CMD_PATH}" "${OUTPUT_DIR}")
    else
        # shellcheck disable=SC2086
        RUST_BACKTRACE=1 OPENSSL_LIB_DIR=/usr/lib OPENSSL_INCLUDE_DIR=/usr/include/openssl PKG_CONFIG_PATH=/usr/lib/pkgconfig CARGO_TARGET_DIR="./target" cargo build --release --target "$RUSTTARGET" --bin "$BINARY" >&2
        OUTPUT=$(find "target/${RUSTTARGET}/release/" -maxdepth 1 -type f -executable \( -name "${BINARY}" -o -name "${BINARY}.*" \) -print0 | xargs -0)
    fi

    info "$OUTPUT"

    if [ "$OUTPUT" = "" ]; then
        error "Unable to find output"
        exit 1
    fi
    
    if is_true "$MINIFY"; then
        info "Minifying ${OUTPUT}..."
        
        info "Stripping..."
        strip "${OUTPUT}" >&2 || info "Strip failed."
        info "File stripped successfully."

        info "Compressing using UPX..."
        upx "${OUTPUT}" >&2 || info "Compression failed."
        info "File compressed successfully."
    fi

    info "Saving $OUTPUT..."

     # Packaging
    if [[ "$RUSTTARGET" == "x86_64-unknown-linux-musl" ]]; then
        info "Packaging $BINARY for Linux..."
        TAR_NAME="resource-surveillance_${GH_TAG}_${RUSTTARGET}.tar.gz"
        tar -czvf "$OUTPUT_DIR/$TAR_NAME" -C "$(dirname "$OUTPUT")" "$(basename "$OUTPUT")"
        info "Packaged $BINARY as $TAR_NAME"
    elif [[ "$RUSTTARGET" == "x86_64-pc-windows-gnu" ]]; then
        info "Packaging $BINARY for Windows..."
        ZIP_NAME="resource-surveillance_${GH_TAG}_${RUSTTARGET}.zip"
        (cd "$(dirname "$OUTPUT")" && zip "$OUTPUT_DIR/$ZIP_NAME" "$(basename "$OUTPUT")")
        info "Packaged $BINARY as $ZIP_NAME"
    else
        error "Unsupported target for packaging: $RUSTTARGET"
        exit 1
    fi

    # We need globbing here to move all files
    # shellcheck disable=SC2086
    if [ ! -d "$OUTPUT_DIR" ]; then
        mkdir "$OUTPUT_DIR"
    else
        echo "Directory already exists."
    fi  
    mv $OUTPUT "$OUTPUT_DIR" || error "Unable to copy binary"

        for f in $OUTPUT; do
            OUTPUT_LIST="$OUTPUT_LIST $(basename "$f")"
        done
    done
    echo "$OUTPUT_LIST"

done

# Check if GH_TOKEN is set
if [ -z "${GH_TOKEN}" ]; then
    echo "Error: GH_TOKEN is not set. Skipping upload."
    exit 1
fi

echo "$BASE_DIR"
cd "$BASE_DIR"
ls -la ./releases
cd ./releases
"$BASE_DIR/upload.sh"