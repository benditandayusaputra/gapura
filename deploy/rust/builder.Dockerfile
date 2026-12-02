# Rust toolchain for GAPURA (all Rust code is built and tested here, never on Windows).
FROM rust:1.100.1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578
RUN apt-get update && apt-get install -y --no-install-recommends cmake clang pkg-config make perl git \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
