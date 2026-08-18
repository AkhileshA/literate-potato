# syntax=docker/dockerfile:1

ARG BUILDER_IMAGE=ghcr.io/myorg/rust-builder:1.96-alpine3.21
ARG RUNTIME_IMAGE=ghcr.io/myorg/rust-runtime:alpine3.21

FROM ${BUILDER_IMAGE} AS chef
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src src
RUN cargo chef prepare --recipe-path recipe.json

FROM ${BUILDER_IMAGE} AS build
COPY --from=chef /build/recipe.json recipe.json
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/build/target \
    cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/build/target \
    cargo build --release

FROM ${RUNTIME_IMAGE}
COPY --from=build /build/target/release/datafusion-app /usr/local/bin/datafusion-app
ENTRYPOINT ["datafusion-app"]
