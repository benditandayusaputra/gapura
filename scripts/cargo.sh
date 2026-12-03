#!/bin/sh
# Run cargo inside the pinned Debian trixie builder. Target dir and registry live in Docker volumes.
set -e
cd "$(dirname "$0")/.."
docker image inspect gapura/rust-builder:1.100.1 >/dev/null 2>&1 || docker build -q -t gapura/rust-builder:1.100.1 -f deploy/rust/builder.Dockerfile deploy/rust >/dev/null
MSYS_NO_PATHCONV=1 docker run --rm -v "$(pwd -W 2>/dev/null || pwd)":/src -v gapura-cargo-registry:/usr/local/cargo/registry \
  -v gapura-cargo-target:/target -e CARGO_TARGET_DIR=/target -e CARGO_TERM_COLOR=never -w /src gapura/rust-builder:1.100.1 cargo "$@"
