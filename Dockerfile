# FROM ubuntu:18.04 AS build

# COPY --from=denoland/deno:bin-2.0.4 /deno /usr/local/bin/deno

# RUN apt-get update && \
#     apt-get install -y \
#     software-properties-common \
#     curl \
#     autoconf \
#     automake \
#     libtool \
#     autoconf-archive \
#     build-essential \
#     gcc \
#     g++ \
#     zlib1g-dev \
#     libglib2.0-dev \
#     pkg-config \
#     cmake \
#     clang \
#     git \
#     sqlite3 \
#     libsqlite3-dev \
#     zip \
#     unzip \
#     wget \
#     python3 \
#     python3-pip \
#     python3-venv \
#     libonig-dev \
#     jq \
#     libjq-dev && \
#     add-apt-repository ppa:ubuntu-toolchain-r/test && \
#     apt-get update && \
#     apt-get install -y gcc-9 g++-9 && \
#     update-alternatives --install /usr/bin/gcc gcc /usr/bin/gcc-9 60 && \
#     update-alternatives --install /usr/bin/g++ g++ /usr/bin/g++-9 60 && \
#     update-alternatives --set gcc /usr/bin/gcc-9 && \
#     update-alternatives --set g++ /usr/bin/g++-9 && \
#     apt-get clean && \
#     rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# RUN update-ca-certificates && \
#     ln -sf /usr/bin/python3 /usr/bin/python && \
#     ln -sf /usr/bin/pip3 /usr/bin/pip && \
#     python --version && pip --version

# RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
# ENV PATH="/root/.cargo/bin:${PATH}"

# # 🔹 Manually build jq with static linking
# RUN git clone --recurse-submodules https://github.com/stedolan/jq.git && \
#     cd jq && \
#     autoreconf -fi && \
#     ./configure --disable-maintainer-mode --enable-static --disable-shared && \
#     make -j$(nproc) && \
#     make install && \
#     cd .. && \
#     rm -rf jq

# # 🔹 Set environment variables for Rust to use static libjq
# ENV JQ_LIB_DIR=/usr/local/lib
# ENV JQ_LIB_STATIC=1
# ENV ONIG_LIB_DIR=/usr/local/lib
# ENV ONIG_LIB_STATIC=1

# # 🔹 Build OpenSSL for Rust static linking
# RUN wget https://www.openssl.org/source/openssl-1.1.1.tar.gz && \
#     tar -xvzf openssl-1.1.1.tar.gz && \
#     cd openssl-1.1.1 && \
#     ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
#     make -j$(nproc) && \
#     make install && \
#     cd .. && \
#     rm -rf openssl-1.1.1.tar.gz openssl-1.1.1

# ENV OPENSSL_STATIC=true
# ENV OPENSSL_DIR=/usr/local/openssl
# ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig
# ENV RUSTFLAGS="-L /usr/local/openssl/lib"

# WORKDIR /usr/src/resource-surveillance

# COPY . .

# # RUN cargo install just
# # RUN just extensions

# # Command to run the Deno application
# CMD ["deno", "run", "-A", "./scripts/release.ts"]

FROM ubuntu:18.04 AS build

# Copy Deno binary
COPY --from=denoland/deno:bin-2.0.4 /deno /usr/local/bin/deno

# 🔹 Install required dependencies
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

# 🔹 Manually compile Oniguruma (libonig) from source for static linking
RUN git clone https://github.com/kkos/oniguruma.git && \
    cd oniguruma && \
    autoreconf -fi && \
    ./configure --enable-static --disable-shared --prefix=/usr/local && \
    make -j$(nproc) && \
    make install && \
    cd .. && rm -rf oniguruma

# 🔹 Manually build jq with proper autotools setup (no bundled feature)
RUN git clone --recurse-submodules https://github.com/stedolan/jq.git && \
    cd jq && \
    autoreconf -fi && \
    ./configure --disable-maintainer-mode --enable-static --disable-shared --prefix=/usr/local --with-pkg-config && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf jq

# 🔹 Set environment variables for Rust to find Oniguruma and jq
ENV JQ_LIB_DIR=/usr/local/lib
ENV JQ_LIB_STATIC=1
ENV ONIG_LIB_DIR=/usr/local/lib
ENV ONIG_LIB_STATIC=1
ENV RUSTFLAGS="-L /usr/local/lib"

# 🔹 Build OpenSSL for Rust static linking
RUN wget https://www.openssl.org/source/openssl-1.1.1.tar.gz && \
    tar -xvzf openssl-1.1.1.tar.gz && \
    cd openssl-1.1.1 && \
    ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf openssl-1.1.1.tar.gz openssl-1.1.1

ENV OPENSSL_STATIC=true
ENV OPENSSL_DIR=/usr/local/openssl
ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig
ENV PKG_CONFIG_PATH="/usr/local/lib/pkgconfig:${PKG_CONFIG_PATH}"

WORKDIR /usr/src/resource-surveillance

COPY . .

# 🔹 Verify Oniguruma and jq installation
RUN ls -l /usr/local/lib/libonig.a && \
    ls -l /usr/local/lib/libjq.a && \
    pkg-config --modversion oniguruma && \
    pkg-config --modversion jq

# RUN cargo install just
# RUN just extensions

# Command to run the Deno application
CMD ["deno", "run", "-A", "./scripts/release.ts"]
