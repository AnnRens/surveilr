FROM --platform=linux/amd64 ubuntu:18.04 AS build

# 🔹 Install required dependencies (based on working setup)
RUN apt-get update && \
    apt-get install -y \
    software-properties-common \
    curl \
    autoconf \
    automake \
    libtool \
    libtool-bin \
    autoconf-archive \
    build-essential \
    gcc \
    g++ \
    zlib1g-dev \
    libglib2.0-dev \
    pkg-config \
    cmake \
    clang \
    git \
    sqlite3 \
    libsqlite3-dev \
    zip \
    unzip \
    wget \
    python3 \
    python3-pip \
    python3-venv \
    jq \
    libjq-dev \
    libonig-dev && \
    add-apt-repository ppa:ubuntu-toolchain-r/test && \
    apt-get update && \
    apt-get install -y gcc-9 g++-9 && \
    update-alternatives --install /usr/bin/gcc gcc /usr/bin/gcc-9 60 && \
    update-alternatives --install /usr/bin/g++ g++ /usr/bin/g++-9 60 && \
    update-alternatives --set gcc /usr/bin/gcc-9 && \
    update-alternatives --set g++ /usr/bin/g++-9 && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Verify essential tools
RUN update-ca-certificates && \
    ln -sf /usr/bin/python3 /usr/bin/python && \
    ln -sf /usr/bin/pip3 /usr/bin/pip && \
    python --version && pip --version && \
    libtool --version && autoreconf --version && pkg-config --version

# 🔹 Install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# 🔹 Ensure we're building for the native target (not cross-compiling)
RUN rustup show

# 🔹 Add x86_64 target explicitly (since script expects it)
RUN rustup target add x86_64-unknown-linux-gnu

# 🔹 Build OpenSSL for Rust static linking
RUN wget https://www.openssl.org/source/openssl-1.1.1.tar.gz && \
    tar -xvzf openssl-1.1.1.tar.gz && \
    cd openssl-1.1.1 && \
    ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf openssl-1.1.1.tar.gz openssl-1.1.1

# 🔹 Set environment for glibc 2.15 compatibility
ENV OPENSSL_STATIC=true
ENV OPENSSL_DIR=/usr/local/openssl
ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig
ENV PKG_CONFIG_PATH="${PKG_CONFIG_PATH}:/usr/local/lib/pkgconfig"
ENV RUSTFLAGS="-C target-feature=+crt-static -C link-arg=-static-libgcc -C link-arg=-Wl,--wrap=memcpy -L /usr/local/lib"

WORKDIR /usr/src/resource-surveillance

COPY . .

# 🔹 Replace rustls with native-tls to avoid ring compilation issues
RUN sed -i 's/rustls-tls/native-tls/g' Cargo.toml && \
    sed -i 's/reqwest-rustls/reqwest-client/g' Cargo.toml

# 🔹 Build the surveilr binary with glibc 2.15 compatibility (native build)
RUN cargo build --release --target x86_64-unknown-linux-gnu

# 🔹 Test binary and check glibc compatibility
RUN ./target/x86_64-unknown-linux-gnu/release/surveilr --version && \
    echo "Checking glibc symbols..." && \
    objdump -T ./target/x86_64-unknown-linux-gnu/release/surveilr | grep GLIBC | sort -V | tail -10

# Command to run the bash release script
CMD ["bash", "./scripts/release.sh"]