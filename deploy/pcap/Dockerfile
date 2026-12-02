# tshark untuk bukti handshake (dijalankan di namespace jaringan gateway: network_mode service:gateway).
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends tshark iproute2 \
    && rm -rf /var/lib/apt/lists/*
