set dotenv-load
set positional-arguments

# List available recipes and their arguments
default: list

# List available recipes and their arguments
list:
    @just --list

# Install cargo watch if it's not already available
ensure-cargo-nextest:
    @cargo install -q cargo-nextest

# Install cargo watch if it's not already available
ensure-cargo-sbom:
    @cargo install -q cargo-watch

# Install cargo SBOM if it's not already available
ensure-cargo-watch:
    @cargo install -q cargo-sbom

# Install tarpaulin for code coverage
ensure-cargo-tarpaulin:
    @cargo install -q cargo-tarpaulin

# Generate surveilr binary SBOM in SPDX format
sbom: ensure-cargo-sbom
    @cargo-sbom > support/quality-system/surveilr-sbom.spdx.json

# Use SQLa to generate bootstrap and code notebook SQL
sqla-sync:
    @./support/sql-aide/sqlactl.ts

# Prepare all `surveilr` SQLite extensions for bundling into the binary
extensions:
    deno run -A ./scripts/extensions/mod.ts
    ./scripts/extensions/compile-extensions.sh sqlean {{shell(pwd)}}
    ./scripts/extensions/compile-extensions.sh jsonschema {{shell(pwd)}}

# Use lifecycle to generate bootstrap and code notebook SQL
models:
    deno clean && deno run -A https://raw.githubusercontent.com/surveilr/www.surveilr.com/refs/heads/main/lib/std/lifecycle.sql.ts > ./src/resource_serde/src/bootstrap.sql

# Hot reload (with `cargo watch`) on all the source files in this project
dev: ensure-cargo-watch    
    @cargo watch -q -c -w src/ -x 'run -q'

# Run unit tests using cargo-nextest
test: 
    @cargo test --lib --bins -- --test-threads=1

# Lint all the code
lint:
    @cargo clippy -- -D warnings

# Format the code:
fmt:
    @cargo fmt

# Build the release docker image
build-release:
    docker build -t surveilr .

# Create the release, accepting GH_TOKEN as an argument
release GH_TOKEN="":
    just build-release
    docker run -it --rm -e GH_TOKEN="${GH_TOKEN}" -e GH_TAG="${GH_TAG}" -v $HOME/resource-surveillance/releases:/usr/src/resource-surveillance/releases surveilr

# Generate CLI markdown help and save in CLI-help.md
help-markdown:
    @cargo run -- admin cli-help-md > support/docs/CLI-help.md

# Generates local code coverage data
code-coverage: ensure-cargo-tarpaulin
    @cargo +nightly tarpaulin --verbose --all-features --workspace --timeout 120 --out xml -- --test-threads=1

# Generate `tbls` database schema documents
tbls: sqla-sync
    @just run admin init -d tbls-temp.sqlite.db
    @tbls -c ./support/docs/surveilr-code-notebooks.tbls.auto.yml doc sqlite://./tbls-temp.sqlite.db ./support/docs/surveilr-code-notebooks-schema --rm-dist
    @tbls -c ./support/docs/surveilr-state.tbls.auto.yml doc sqlite://./tbls-temp.sqlite.db ./support/docs/surveilr-state-schema --rm-dist
    @rm -f ./tbls-temp.sqlite.db

# Pass all arguments to `cargo run --` to execute the CLI
run *args='--help':
    @cargo run -- $@

# Perform all the functions to prepare for a release
prepare-release: lint help-markdown tbls

# Start Openobserve
openobserve:
    docker run -v $PWD/data:/data -e ZO_DATA_DIR="/data" -p 5080:5080 -p 5081:5081 \
    -e ZO_ROOT_USER_EMAIL="root@example.com" -e ZO_ROOT_USER_PASSWORD="Complexpass#123" \
    public.ecr.aws/zinclabs/openobserve:latest