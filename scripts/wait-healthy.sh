#!/bin/sh
# Tunggu container yang punya healthcheck sehat (gateway, keycloak, postgres), maksimal 5 menit.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
for i in $(seq 1 100); do
  bad=$(docker compose ps --format '{{.Name}} {{.Status}}' | grep -E "starting|unhealthy|Restarting|Exited" || true)
  [ -z "$bad" ] && { echo "semua container berjalan: $(docker compose ps -q | wc -l | tr -d ' ')"; exit 0; }
  sleep 3
done
echo "belum sehat:"; echo "$bad"; exit 1
