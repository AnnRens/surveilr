FROM ubuntu:18.04 AS build

# 🔹 Install required dependencies for Ubuntu 18.04 (matching working version)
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
    libclang-dev \
    llvm-dev \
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
    libonig-dev \
    musl-tools \
    musl-dev && \
    add-apt-repository ppa:ubuntu-toolchain-r/test && \
    apt-get update && \
    apt-get install -y gcc-9 g++-9 && \
    update-alternatives --install /usr/bin/gcc gcc /usr/bin/gcc-9 60 && \
    update-alternatives --install /usr/bin/g++ g++ /usr/bin/g++-9 60 && \
    update-alternatives --set gcc /usr/bin/gcc-9 && \
    update-alternatives --set g++ /usr/bin/g++-9 && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Create musl-g++ symlink (Ubuntu doesn't provide this by default)
RUN ln -s /usr/bin/musl-gcc /usr/bin/musl-g++

# 🔹 Verify essential tools (like the working version)
RUN update-ca-certificates && \
    ln -sf /usr/bin/python3 /usr/bin/python && \
    ln -sf /usr/bin/pip3 /usr/bin/pip && \
    python --version && pip --version && \
    libtool --version && autoreconf --version && pkg-config --version && \
    clang --version

# 🔹 Install Rust with minimal components
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
ENV PATH="/root/.cargo/bin:${PATH}"

# 🔹 Add musl target for static linking
RUN rustup target add x86_64-unknown-linux-musl
RUN rustup component add rustfmt

# 🔹 Use system packages for jq and oniguruma (like working version)
ENV RUSTFLAGS="-L /usr/local/lib"

# 🔹 Build OpenSSL for Rust static linking (like working version)
RUN wget --no-check-certificate https://www.openssl.org/source/openssl-1.1.1.tar.gz && \
    tar -xvzf openssl-1.1.1.tar.gz && \
    cd openssl-1.1.1 && \
    ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf openssl-1.1.1.tar.gz openssl-1.1.1

# 🔹 Set environment variables (like working version + musl support)
ENV OPENSSL_STATIC=true
ENV OPENSSL_DIR=/usr/local/openssl
ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig
ENV PKG_CONFIG_PATH="${PKG_CONFIG_PATH}:/usr/local/lib/pkgconfig"

# 🔹 Add musl-specific environment variables
ENV CC_x86_64_unknown_linux_musl=musl-gcc
ENV CXX_x86_64_unknown_linux_musl=musl-g++
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=musl-gcc
ENV PKG_CONFIG_ALLOW_CROSS=1
ENV LIBCLANG_PATH=/usr/lib/x86_64-linux-gnu
ENV BINDGEN_EXTRA_CLANG_ARGS="-I/usr/include"

# 🔹 Set target-specific environment variables for musl
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-L /usr/local/lib -L /usr/local/openssl/lib -C target-feature=+crt-static"

# 🔹 Configure aws-lc-sys for musl cross-compilation
ENV CMAKE_C_COMPILER=musl-gcc
ENV CMAKE_CXX_COMPILER=musl-g++
ENV CC=musl-gcc
ENV CXX=musl-g++

WORKDIR /usr/src/resource-surveillance

COPY . .

# 🔹 Copy the bash scripts (replaces Deno)
COPY scripts/release.sh ./scripts/release.sh
COPY scripts/upload.sh ./scripts/upload.sh
RUN chmod +x ./scripts/release.sh ./scripts/upload.sh

# 🔹 Use bash script instead of Deno
CMD ["./scripts/release.sh"]