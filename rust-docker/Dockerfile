# syntax=docker/dockerfile:1

ARG RUST_VERSION=1.96
ARG ALPINE_VERSION=3.21

FROM rust:${RUST_VERSION}-alpine${ALPINE_VERSION} AS builder

ARG CARGO_CHEF_VERSION=0.1.78
ARG SCCACHE_VERSION=0.17.0

RUN apk add --no-cache \
    build-base \
    musl-dev \
    pkgconf \
    openssl-dev \
    openssl-libs-static \
    zlib-dev \
    zlib-static \
    ca-certificates \
    perl \
    make \
    cmake \
    git \
    mold

RUN cargo install cargo-chef --locked --version ${CARGO_CHEF_VERSION} \
    && cargo install sccache --locked --version ${SCCACHE_VERSION}

ENV RUSTFLAGS="-C link-arg=-fuse-ld=mold" \
    SCCACHE_DIR=/cache/sccache \
    CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse

WORKDIR /build

FROM alpine:${ALPINE_VERSION} AS runtime

RUN apk add --no-cache \
    ca-certificates \
    libgcc \
    libstdc++ \
    libssl3 \
    tzdata

RUN addgroup -S app && adduser -S app -G app

USER app
WORKDIR /app
