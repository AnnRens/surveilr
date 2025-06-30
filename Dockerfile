FROM ubuntu:14.04 AS build

# Copy Deno binary
COPY --from=denoland/deno:bin-2.0.4 /deno /usr/local/bin/deno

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

# 🔹 Install cmake and jq (Ubuntu 14.04 should have both available)
RUN apt-get update && \
    apt-get install -y cmake jq && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Skip newer GCC for now - use system GCC 4.4 and see if Rust can work with it

# 🔹 Skip newer Clang for now - try with system tools first

# 🔹 Verify essential tools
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
RUN git clone --recurse-submodules https://github.com/stedolan/jq.git && \
    cd jq && \
    autoreconf -fi && \
    ./configure --disable-maintainer-mode --enable-static --disable-shared && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf jq

# 🔹 Set pkg-config file manually for jq
RUN echo "prefix=/usr/local" > /usr/local/lib/pkgconfig/jq.pc && \
    echo "exec_prefix=\${prefix}" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "libdir=\${exec_prefix}/lib" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "includedir=\${prefix}/include" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Name: jq" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Description: Lightweight and flexible JSON processor" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Version: 1.7" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Libs: -L\${libdir} -ljq -lonig" >> /usr/local/lib/pkgconfig/jq.pc && \
    echo "Cflags: -I\${includedir}" >> /usr/local/lib/pkgconfig/jq.pc

# 🔹 Set environment variables for Rust to find libraries
ENV RUSTFLAGS="-L /usr/local/lib"

# 🔹 Build OpenSSL for Rust static linking
RUN wget --no-check-certificate https://www.openssl.org/source/openssl-1.1.1.tar.gz && \
    tar -xvzf openssl-1.1.1.tar.gz && \
    cd openssl-1.1.1 && \
    ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf openssl-1.1.1.tar.gz openssl-1.1.1

ENV OPENSSL_STATIC=true
ENV OPENSSL_DIR=/usr/local/openssl
ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig:/usr/local/lib/pkgconfig

WORKDIR /usr/src/resource-surveillance

COPY . .

# 🔹 Optional checks
# RUN ls -l /usr/local/lib/libonig.a && \
#     ls -l /usr/local/lib/libjq.a && \
#     pkg-config --modversion oniguruma && \
#     pkg-config --modversion jq

# RUN cargo install just
# RUN just extensions

CMD ["deno", "run", "-A", "./scripts/release.ts"]
