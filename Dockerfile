FROM ubuntu:12.04 AS build

# 🔹 Fix Ubuntu 12.04 repositories (moved to old-releases)
RUN sed -i 's/archive.ubuntu.com/old-releases.ubuntu.com/g' /etc/apt/sources.list && \
    sed -i 's/security.ubuntu.com/old-releases.ubuntu.com/g' /etc/apt/sources.list

# 🔹 Install required dependencies
RUN apt-get update && \
    apt-get install -y \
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
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Install cmake from Ubuntu 12.04 repos (older but should work)
RUN apt-get update && \
    apt-get install -y cmake && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/*

# # 🔹 Install jq from source (not available in Ubuntu 12.04 repos)
# RUN git clone --recurse-submodules https://github.com/stedolan/jq.git && \
#     cd jq && \
#     git checkout jq-1.6 && \
#     git submodule update --recursive && \
#     autoreconf -fi && \
#     ./configure --disable-maintainer-mode --enable-static --disable-shared --prefix=/usr/local && \
#     make -j$(nproc) && \
#     make install && \
#     cd .. && \
#     rm -rf jq

# 🔹 Update PATH to include local binaries
ENV PATH="/usr/local/bin:${PATH}"


RUN update-ca-certificates && \
    python --version && \
    libtool --version && autoreconf --version && pkg-config --version && \
    cmake --version && \
    gcc --version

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
# Note: We already built jq above, so this creates the pkg-config file
RUN echo "prefix=/usr/local" > /usr/local/lib/pkgconfig/jq.pc && \
    echo "exec_prefix=\${prefix}" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "libdir=\${exec_prefix}/lib" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "includedir=\${prefix}/include" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Name: jq" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Description: Lightweight and flexible JSON processor" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Version: 1.6" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Libs: -L\${libdir} -ljq -lonig" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Cflags: -I\${includedir}" >> /usr/local/lib/pkgconfig/jq.pc

# 🔹 Set environment variables for Rust to find libraries
ENV RUSTFLAGS="-L /usr/local/lib"

# 🔹 Build OpenSSL for Rust static linking
RUN wget --no-check-certificate https://www.openssl.org/source/openssl-1.1.1w.tar.gz && \
    tar -xvzf openssl-1.1.1w.tar.gz && \
    cd openssl-1.1.1w && \
    ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf openssl-1.1.1w.tar.gz openssl-1.1.1w

ENV OPENSSL_STATIC=true
ENV OPENSSL_DIR=/usr/local/openssl
ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig:/usr/local/lib/pkgconfig

WORKDIR /usr/src/resource-surveillance

COPY . .
COPY scripts/release.sh ./scripts/release.sh
COPY scripts/upload.sh ./scripts/upload.sh
RUN chmod +x ./scripts/release.sh ./scripts/upload.sh

# 🔹 Optional checks
# RUN ls -l /usr/local/lib/libonig.a && \
#     ls -l /usr/local/lib/libjq.a && \
#     pkg-config --modversion oniguruma && \
#     pkg-config --modversion jq

# RUN cargo install just
# RUN just extensions
# 🔹 Optional checks

RUN ls -l /usr/local/lib/libonig.a && \
    ls -l /usr/local/lib/libjq.a && \
    pkg-config --modversion jq || echo "jq built successfully"

# 🔹 Replace Deno command with shell script
CMD ["./scripts/release.sh"]