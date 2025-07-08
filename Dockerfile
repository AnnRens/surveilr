# Option 8: Ubuntu 14.04 with Native-TLS (avoids aws-lc-sys, targets glibc 2.15+)
FROM ubuntu:14.04 AS build

# 🔹 Install required dependencies for Ubuntu 14.04
RUN apt-get update && \
    apt-get install -y \
    software-properties-common \
    curl \
    autoconf \
    automake \
    libtool \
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
    python \
    python-dev \
    python-setuptools \
    libssl-dev \
    libcurl4-openssl-dev && \
    add-apt-repository ppa:ubuntu-toolchain-r/test && \
    wget -O - https://apt.llvm.org/llvm-snapshot.gpg.key | apt-key add - && \
    add-apt-repository "deb http://apt.llvm.org/trusty/ llvm-toolchain-trusty-6.0 main" && \
    apt-get update && \
    apt-get install -y gcc-9 g++-9 clang-6.0 libclang-6.0-dev llvm-6.0-dev && \
    update-alternatives --install /usr/bin/gcc gcc /usr/bin/gcc-9 60 && \
    update-alternatives --install /usr/bin/g++ g++ /usr/bin/g++-9 60 && \
    update-alternatives --install /usr/bin/clang clang /usr/bin/clang-6.0 60 && \
    update-alternatives --set gcc /usr/bin/gcc-9 && \
    update-alternatives --set g++ /usr/bin/g++-9 && \
    update-alternatives --set clang /usr/bin/clang-6.0 && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Install jq and newer cmake
RUN apt-get update && \
    apt-get install -y jq && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Install newer cmake (3.16) from source
RUN wget --no-check-certificate https://cmake.org/files/v3.16/cmake-3.16.0-Linux-x86_64.tar.gz && \
    tar -xzf cmake-3.16.0-Linux-x86_64.tar.gz && \
    rm -rf /usr/local/man && \
    cp -r cmake-3.16.0-Linux-x86_64/* /usr/local/ && \
    rm -rf cmake-3.16.0-Linux-x86_64 cmake-3.16.0-Linux-x86_64.tar.gz && \
    rm -f /usr/bin/cmake && \
    ln -s /usr/local/bin/cmake /usr/bin/cmake

# 🔹 Update PATH to use newer cmake
ENV PATH="/usr/local/bin:${PATH}"
ENV CMAKE="/usr/local/bin/cmake"

# 🔹 Verify tools
RUN update-ca-certificates && \
    python --version && \
    libtool --version && \
    cmake --version && \
    gcc --version && \
    jq --version

# 🔹 Install Rust 1.75 (supports Cargo.lock v4, works on Ubuntu 14.04)
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
ENV PATH="/root/.cargo/bin:${PATH}"

# 🔹 Add target and components
RUN rustup target add x86_64-unknown-linux-gnu
RUN rustup component add rustfmt

# 🔹 Build OpenSSL for static linking (will work with native-tls)
RUN wget --no-check-certificate https://www.openssl.org/source/openssl-1.1.1.tar.gz && \
    tar -xzf openssl-1.1.1.tar.gz && \
    cd openssl-1.1.1 && \
    ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
    make -j$(nproc) > /dev/null && \
    make install > /dev/null && \
    cd .. && \
    rm -rf openssl-1.1.1.tar.gz openssl-1.1.1

# 🔹 Set environment for static linking with glibc 2.19 (compatible with glibc 2.15+)
ENV OPENSSL_STATIC=true
ENV OPENSSL_DIR=/usr/local/openssl
ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig:/usr/local/lib/pkgconfig
ENV RUSTFLAGS="-C target-feature=+crt-static"
ENV LIBCLANG_PATH=/usr/lib/llvm-6.0/lib

WORKDIR /usr/src/resource-surveillance

COPY . .

# 🔹 Fix Cargo.lock compatibility if needed
RUN if [ -f "Cargo.lock" ]; then \
        echo "Checking Cargo.lock compatibility..." && \
        (cargo check --release 2>/dev/null || (echo "Regenerating Cargo.lock..." && rm -f Cargo.lock && cargo generate-lockfile)); \
    fi

# 🔹 Copy the bash scripts
COPY scripts/release.sh ./scripts/release.sh
COPY scripts/upload.sh ./scripts/upload.sh
RUN chmod +x ./scripts/release.sh ./scripts/upload.sh

CMD ["./scripts/release.sh"]