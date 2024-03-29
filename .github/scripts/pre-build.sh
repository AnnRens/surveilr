#!/bin/sh
apk --no-cache add gcc
apk --no-cache add g++
apk --no-cache add cmake
apk --no-cache add clang-dev 
apk --no-cache add llvm-dev
apk --no-cache add libc6-compat
apk --no-cache add musl-dev

RUN LIBCLANG_PATH=$(find /usr -type f -name "libclang.so" | head -n 1) && \
    echo "Found libclang at: $LIBCLANG_PATH" && \
    if [ ! -z "$LIBCLANG_PATH" ]; then echo "LIBCLANG_PATH=$LIBCLANG_PATH" >> /etc/environment; fi