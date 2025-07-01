FROM ubuntu:14.04 AS build

# 🔹 Install required dependencies for Ubuntu 14.04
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
    libcurl4-openssl-dev \
    musl-tools \
    musl-dev \
    linux-libc-dev && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Install cmake and jq (Ubuntu 14.04 has these)
RUN apt-get update && \
    apt-get install -y cmake jq && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# 🔹 Verify essential tools
RUN update-ca-certificates && \
    python --version && \
    libtool --version && \
    autoreconf --version && \
    pkg-config --version && \
    cmake --version && \
    gcc --version && \
    jq --version

# 🔹 Install Rust with musl support
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# 🔹 Add musl target for static linking (this is the key!)
RUN rustup target add x86_64-unknown-linux-musl
RUN rustup component add rustfmt

# 🔹 Verify Rust installation
RUN rustc --version && cargo --version
RUN rustup target list --installed | grep musl

# 🔹 Manually compile Oniguruma for musl static linking
RUN git clone https://github.com/kkos/oniguruma.git && \
    cd oniguruma && \
    autoreconf -fi && \
    CC=musl-gcc ./configure --enable-static --disable-shared --prefix=/usr/local/musl && \
    make -j$(nproc) && \
    make install && \
    cd .. && rm -rf oniguruma

# 🔹 Build jq for musl static linking
RUN git clone --recurse-submodules https://github.com/stedolan/jq.git && \
    cd jq && \
    autoreconf -fi && \
    CC=musl-gcc ./configure --disable-maintainer-mode --enable-static --disable-shared --prefix=/usr/local/musl && \
    make -j$(nproc) && \
    make install && \
    cd .. && \
    rm -rf jq

# 🔹 Set pkg-config for musl libraries
RUN mkdir -p /usr/local/musl/lib/pkgconfig
RUN echo "prefix=/usr/local/musl" > /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "exec_prefix=\${prefix}" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "libdir=\${exec_prefix}/lib" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "includedir=\${prefix}/include" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "Name: jq" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "Description: Lightweight and flexible JSON processor" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "Version: 1.7" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "Libs: -L\${libdir} -ljq -lonig" >> /usr/local/musl/lib/pkgconfig/jq.pc && \
    echo "Cflags: -I\${includedir}" >> /usr/local/musl/lib/pkgconfig/jq.pc

# 🔹 Use system OpenSSL and create musl-compatible setup
RUN mkdir -p /usr/local/musl-openssl/lib /usr/local/musl-openssl/include && \
    cp -r /usr/include/openssl /usr/local/musl-openssl/include/ && \
    cp /usr/lib/x86_64-linux-gnu/libssl.a /usr/local/musl-openssl/lib/ 2>/dev/null || echo "Using system SSL" && \
    cp /usr/lib/x86_64-linux-gnu/libcrypto.a /usr/local/musl-openssl/lib/ 2>/dev/null || echo "Using system crypto"

# 🔹 Set environment variables for musl static linking (simplified)
ENV CC_x86_64_unknown_linux_musl=musl-gcc
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=musl-gcc
ENV PKG_CONFIG_PATH=/usr/local/musl/lib/pkgconfig
ENV RUSTFLAGS="-L /usr/local/musl/lib"

# 🔹 Set target-specific environment variables for musl (simplified)
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-L /usr/local/musl/lib"

WORKDIR /usr/src/resource-surveillance

COPY . .

# 🔹 Copy the bash scripts (updated for musl)
COPY scripts/release.sh ./scripts/release.sh
COPY scripts/upload.sh ./scripts/upload.sh
RUN chmod +x ./scripts/release.sh ./scripts/upload.sh

# 🔹 Optional: Verify musl libraries are available (simplified)
RUN ls -l /usr/local/musl/lib/libonig.a && \
    ls -l /usr/local/musl/lib/libjq.a

# 🔹 Use bash script for musl builds
CMD ["./scripts/release.sh"]