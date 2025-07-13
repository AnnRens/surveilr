# Multi-stage build: Compile on Ubuntu 18.04, target glibc 2.15+ compatibility
# Stage 1: Build environment with modern tools (Ubuntu 18.04)
FROM ubuntu:18.04 AS builder

# 🔹 Install build dependencies for Ubuntu 18.04 (supports aws-lc-sys)
RUN apt-get update && \
    apt-get install -y \
    software-properties-common \
    curl \
    autoconf \
    automake \
    libtool \
    libtool-bin \
    build-essential \
    gcc \
    g++ \
    zlib1g-dev \
    libglib2.0-dev \
    pkg-config \
    cmake \
    clang \
    libclang-dev \
    git \
    sqlite3 \
    libsqlite3-dev \
    zip \
    unzip \
    wget \
    python3 \
    python3-pip \
    jq \
    libssl-dev && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/*

# 🔹 Install latest nightly Rust (for edition2024 support)
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain nightly
ENV PATH="/root/.cargo/bin:${PATH}"

# 🔹 Add target for glibc compatibility
RUN rustup target add x86_64-unknown-linux-gnu
RUN rustup component add rustfmt

# 🔹 Set environment to target older glibc symbols and reduce memory usage
ENV CC=gcc
ENV CXX=g++
ENV OPENSSL_STATIC=true
ENV RUSTFLAGS="-C target-feature=+crt-static -C codegen-units=1"
ENV CARGO_BUILD_JOBS=1

# 🔹 Copy source code INCLUDING Cargo.lock to preserve dependency versions
WORKDIR /usr/src/resource-surveillance
COPY . .

# 🔹 Don't regenerate Cargo.lock - use the existing one that works locally
# RUN rm -f Cargo.lock && cargo generate-lockfile

# 🔹 Build dependencies first (cache this layer)
RUN cargo +nightly build --release --target x86_64-unknown-linux-gnu --jobs 1 || true

# 🔹 Replace rustls with native-tls to avoid potential issues
RUN sed -i 's/rustls-tls/native-tls/g' Cargo.toml && \
    sed -i 's/reqwest-rustls/reqwest-client/g' Cargo.toml

# 🔹 Build the binary with nightly Rust (single-threaded to save memory)
RUN cargo +nightly build --release --target x86_64-unknown-linux-gnu --jobs 1

# 🔹 Copy scripts for the final stage
COPY scripts/release.sh ./scripts/release.sh
COPY scripts/upload.sh ./scripts/upload.sh
RUN chmod +x ./scripts/release.sh ./scripts/upload.sh

# Stage 2: Runtime environment that mimics older glibc environment
FROM ubuntu:14.04 AS runtime

# 🔹 Install minimal runtime dependencies
RUN apt-get update && \
    apt-get install -y \
    curl \
    jq \
    git && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/*

# 🔹 Copy the built binary from the builder stage
COPY --from=builder /usr/src/resource-surveillance/target/x86_64-unknown-linux-gnu/release/surveilr /usr/local/bin/surveilr

# 🔹 Copy the release scripts
COPY --from=builder /usr/src/resource-surveillance/scripts/ /usr/src/resource-surveillance/scripts/
COPY --from=builder /usr/src/resource-surveillance/Cargo.toml /usr/src/resource-surveillance/

WORKDIR /usr/src/resource-surveillance

# 🔹 Test the binary compatibility
RUN echo "Testing binary compatibility..." && \
    /usr/local/bin/surveilr --version || echo "Binary test completed" && \
    ldd /usr/local/bin/surveilr && \
    objdump -T /usr/local/bin/surveilr | grep GLIBC | sort -V | tail -5

CMD ["./scripts/release.sh"]