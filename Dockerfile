# FROM clux/muslrust:stable
# COPY --from=denoland/deno:bin-1.46.3 /deno /usr/local/bin/deno

# RUN apt-get update && \
#     apt-get install -y curl build-essential gcc-multilib g++-multilib libssl-dev libglib2.0-dev pkg-config jq musl-dev \
#     cmake libclang-dev llvm-dev clang git wget mingw-w64 musl-tools \
#     libxml2-dev libbsd-dev python3 python3-pip python3-venv && \
#     apt-get clean && \
#     rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# RUN ln -s /usr/bin/musl-gcc /usr/bin/musl-g++

# RUN ln -sf /usr/bin/python3 /usr/bin/python && \
#     ln -sf /usr/bin/pip3 /usr/bin/pip && \
#     python --version && pip --version

# WORKDIR /usr/src/resource-surveillance
# COPY . .

# CMD ["deno", "run", "-A", "./scripts/release.ts"]

FROM ubuntu:latest

COPY --from=denoland/deno:bin-1.46.3 /deno /usr/local/bin/deno

RUN apt-get update && \
    apt-get install -y curl build-essential gcc g++ libssl-dev libglib2.0-dev pkg-config jq zlib1g-dev checkinstall \
    cmake libclang-dev llvm-dev clang git wget mingw-w64 \
    libxml2-dev libbsd-dev python3 python3-pip python3-venv && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

RUN update-ca-certificates

RUN ln -sf /usr/bin/python3 /usr/bin/python && \
    ln -sf /usr/bin/pip3 /usr/bin/pip && \
    python --version && pip --version

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# RUN mkdir /openssl-static && \
#     wget https://github.com/openssl/openssl/releases/download/openssl-3.3.1/openssl-3.3.1.tar.gz && \
#     tar xfvz openssl-3.3.1.tar.gz && \
#     cd openssl-3.3.1 && \
#     ./config --prefix=/openssl-static --openssldir=/openssl-static/ssl && \
#     make test && \
#     make && \
#     make install && \
#     cd .. && \
#     rm -rf openssl-3.3.1*

ENV PKG_CONFIG_ALLOW_CROSS=1
ENV OPENSSL_STATIC=true
# ENV OPENSSL_DIR=/openssl-static

WORKDIR /usr/src/resource-surveillance

COPY . .

CMD ["deno", "run", "-A", "./scripts/release.ts"]