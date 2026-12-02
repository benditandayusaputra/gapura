# Runtime image for all GAPURA Rust binaries (built in gapura/rust-builder, Debian trixie).
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl openssl \
    && rm -rf /var/lib/apt/lists/* && useradd -u 10001 -r -s /usr/sbin/nologin gapura
COPY bin/ /usr/local/bin/
COPY policies/ /etc/gapura/policies/
COPY threatintel/ /etc/gapura/threatintel/
USER gapura
