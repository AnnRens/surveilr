FROM clux/muslrust:stable
COPY --from=denoland/deno:bin-1.46.3 /deno /usr/local/bin/deno

RUN apt-get update && \
    apt-get install -y curl build-essential gcc-multilib g++-multilib libssl-dev libglib2.0-dev pkg-config jq \
    cmake libclang-dev llvm-dev clang git wget mingw-w64 musl-tools \
    libxml2-dev libbsd-dev && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/*

# Set Python 3 as the default Python version
RUN ln -sf /usr/bin/python3 /usr/bin/python && \
    ln -sf /usr/bin/pip3 /usr/bin/pip

# Compile NASM from source for windows-gnu
RUN wget https://www.nasm.us/pub/nasm/releasebuilds/2.16.01/nasm-2.16.01.tar.gz && \
    tar -xzf nasm-2.16.01.tar.gz && \
    cd nasm-2.16.01/ && \
    ./configure && \
    make && \
    make install && \
    cd .. && \
    rm -rf nasm-2.16.01*

WORKDIR /usr/src/resource-surveillance
COPY . .


CMD ["deno", "run", "-A", "./scripts/release.ts"]