#!/bin/sh
# just reset: kembali ke kondisi awal demo tanpa membangun ulang apa pun (target < 2 menit).
set -e
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
T0=$(date +%s)
. ./.env
C="--cacert /run/svid/ca.crt --cert /run/svid/console-api.crt --key /run/svid/console-api.key"
docker compose exec -T gateway curl -fsS -X POST http://172.30.5.10:8081/internal/reset >/dev/null && echo "gateway: status risiko, sesi tercabut, karantina, cache jti dikosongkan"
docker compose exec -T gateway curl -fsS -X POST http://soar:8080/reset >/dev/null && echo "soar: dedupe dan watchdog dikosongkan"
docker compose exec -T console-api curl -fsS $C -X POST https://ledger:8443/reset >/dev/null && echo "ledger: rantai dimulai dari genesis (kunci ML-DSA-65 tetap)"
for s in svc-order svc-customer svc-hr; do
  docker compose exec -T console-api curl -fsS $C -X POST https://$s:9444/sim/heartbeat/resume >/dev/null
done && echo "layanan: heartbeat telemetri aktif"
docker compose exec -T -u postgres postgres psql -q -d nusaniaga -f - < deploy/postgres/reset.sql >/dev/null && echo "postgres: pesanan dan persetujuan demo dihapus"
docker run --rm --network gapura_z5-sec -v "$(pwd -W 2>/dev/null || pwd)/deploy/keycloak":/kc python:3.13.18-slim-trixie python /kc/reset.py http://keycloak:8080 "$KC_ADMIN_PASSWORD"
docker compose restart console-api >/dev/null 2>&1 && echo "console-api: event dan status skenario dikosongkan"
echo "reset selesai dalam $(( $(date +%s) - T0 )) detik"
