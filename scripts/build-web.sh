#!/bin/sh
# Build web (SvelteKit static) di container node:22 Debian trixie. Hasil: web/build (disajikan console-api).
set -e
cd "$(dirname "$0")/.."
W="$(pwd -W 2>/dev/null || pwd)"
MSYS_NO_PATHCONV=1 docker run --rm -v "$W":/repo -v gapura-web-node-modules:/repo/web/node_modules -w /repo/web \
  node:22-trixie-slim@sha256:f0960f8dc047f358e3fb428f36ccba21732194fa5f0cac849f401e63e62fb9e6 \
  sh -c '([ -f package-lock.json ] && npm ci --no-audit --no-fund || npm install --no-audit --no-fund) && WEB_OUT=/tmp/webout npm run build && mkdir -p build && rm -rf build/* && cp -r /tmp/webout/. build/'
