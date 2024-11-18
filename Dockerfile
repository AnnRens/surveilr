# FROM ubuntu:latest

# COPY --from=denoland/deno:bin-2.0.4 /deno /usr/local/bin/deno

# RUN apt-get update && \
#     apt-get install -y curl build-essential gcc g++ libssl-dev libglib2.0-dev pkg-config jq zlib1g-dev checkinstall \
#     cmake libclang-dev llvm-dev clang git wget mingw-w64 \
#     libxml2-dev libbsd-dev python3 python3-pip python3-venv && \
#     apt-get clean && \
#     rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# RUN update-ca-certificates && \
#     ln -sf /usr/bin/python3 /usr/bin/python && \
#     ln -sf /usr/bin/pip3 /usr/bin/pip && \
#     python --version && pip --version

# RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
# ENV PATH="/root/.cargo/bin:${PATH}"

# RUN wget https://www.openssl.org/source/openssl-3.1.3.tar.gz && \
#     tar -xvzf openssl-3.1.3.tar.gz && \
#     cd openssl-3.1.3 && \
#     ./config no-shared --prefix=/usr/local/openssl --openssldir=/usr/local/openssl && \
#     make -j$(nproc) && \
#     make install && \
#     cd .. && \
#     rm -rf openssl-3.1.3.tar.gz openssl-3.1.3

# ENV PKG_CONFIG_ALLOW_CROSS=1
# ENV OPENSSL_STATIC=true
# ENV OPENSSL_DIR=/usr/local/openssl
# ENV PKG_CONFIG_PATH=/usr/local/openssl/lib/pkgconfig

# WORKDIR /usr/src/resource-surveillance

# COPY . .

# CMD ["deno", "run", "-A", "./scripts/release.ts"]

FROM ubuntu:18.04 AS build

COPY --from=denoland/deno:bin-2.0.4 /deno /usr/local/bin/deno

RUN apt-get update && \
    apt-get install -y \
    curl \
    build-essential \
    gcc \
    g++ \
    zlib1g-dev \
    libglib2.0-dev \
    pkg-config \
    jq \
    cmake \
    clang \
    git \
    wget \
    python3 \
    python3-pip \
    python3-venv && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

RUN update-ca-certificates && \
    ln -sf /usr/bin/python3 /usr/bin/python && \
    ln -sf /usr/bin/pip3 /usr/bin/pip && \
    python --version && pip --version

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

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
ENV RUSTFLAGS="-L /usr/local/openssl/lib"

WORKDIR /usr/src/resource-surveillance

COPY . .

CMD ["deno", "run", "-A", "./scripts/release.ts"]