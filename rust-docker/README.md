# rust-docker

Reusable Docker base images for Rust projects, optimized for fast CI builds.

Two images are produced from a single multi-stage `Dockerfile`:

- `rust-builder` — Alpine + Rust toolchain + build deps + `cargo-chef`, `sccache`, `mold`
- `rust-runtime` — slim Alpine runtime with a non-root `app` user

## Build

```sh
make build                    # builds both images
REGISTRY=ghcr.io/you make build
```

## Push

```sh
REGISTRY=ghcr.io/you make push
```

Override versions with `RUST_VERSION` and `ALPINE_VERSION`.

## Usage in a project

See `example/` for a complete DataFusion app. The pattern:

```dockerfile
# syntax=docker/dockerfile:1
FROM ghcr.io/you/rust-builder:1.96-alpine3.21 AS chef
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src src
RUN cargo chef prepare --recipe-path recipe.json

FROM ghcr.io/you/rust-builder:1.96-alpine3.21 AS build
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

FROM ghcr.io/you/rust-runtime:alpine3.21
COPY --from=build /build/target/release/your-app /usr/local/bin/your-app
ENTRYPOINT ["your-app"]
```

## Why builds are fast

- `cargo chef prepare` snapshots only your dependency manifest; `cargo chef cook` compiles every dependency once into a Docker layer that is reused across builds. Only your own crate recompiles on source changes.
- BuildKit cache mounts persist the cargo registry and `target/` across builds, even when a new dependency invalidates the layer.
- `mold` is the default linker via `RUSTFLAGS` (override with `ENV RUSTFLAGS=`).
- `sccache` is installed but not enabled by default. To use it, set `ENV RUSTC_WRAPPER=sccache` and mount a cache at `/cache/sccache`:

```dockerfile
RUN --mount=type=cache,target=/cache/sccache \
    cargo build --release
```
