#!/bin/sh
# Build all Rust binaries in the trixie builder, copy them to dist/, build the runtime image.
set -e
cd "$(dirname "$0")/.."
./scripts/cargo.sh build --release
mkdir -p dist/bin dist/policies dist/threatintel
rm -f dist/bin/*
MSYS_NO_PATHCONV=1 docker run --rm -v gapura-cargo-target:/target -v "$(pwd -W 2>/dev/null || pwd)/dist":/dist debian:trixie-slim \
  sh -c 'for b in gateway svc-order svc-customer svc-hr soar ledger gapura-ledger console-api pki-tool bench-client tls-relay; do [ -f /target/release/$b ] && cp /target/release/$b /dist/bin/; done; ls /dist/bin'
cp policies/* dist/policies/
cp deploy/threatintel/* dist/threatintel/
docker build -q -t gapura/rust:dev -f deploy/rust/runtime.Dockerfile dist
