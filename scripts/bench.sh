#!/bin/sh
# Benchmark B1 (SPEC_TEKNIS bagian 14): baseline vs GAPURA penuh, koneksi dipakai ulang vs baru,
# 3 kali per kombinasi, 500 rps, pemanasan 30 s, durasi 120 s. Hasil mentah: bukti/bench/raw/.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
RATE=${RATE:-500}; WARMUP=${WARMUP:-30s}; DURATION=${DURATION:-120s}; REPEATS=${REPEATS:-3}
OUT=bukti/bench; mkdir -p $OUT/raw; rm -f $OUT/raw/*
gw() { docker compose exec -T gateway curl -fsS -X POST -H content-type:application/json -d "$1" http://172.30.5.10:8081/internal/profile >/dev/null; }
docker compose exec -T trafficgen curl -s -X POST -d '{"paused":true}' localhost:8098/control >/dev/null
./scripts/reset.sh | tail -1
cat > $OUT/raw/config.json <<EOT
{"rate": $RATE, "warmup": "$WARMUP", "duration": "$DURATION", "repeats": $REPEATS, "target": "GET https://api.gapura.localhost/orders/ORD-2026-00106"}
EOT
# Ukuran handshake: baseline (X25519) dan GAPURA (X25519MLKEM768)
gw '{"profile":"baseline"}'; ./scripts/handshake.sh hs_baseline X25519 > $OUT/raw/handshake_baseline.csv
gw '{"profile":"gapura"}';   ./scripts/handshake.sh hs_gapura X25519MLKEM768 > $OUT/raw/handshake_gapura.csv
for rep in $(seq 1 $REPEATS); do
  for profile in baseline gapura; do
    for conn in reuse new; do
      tag="${profile}_${conn}_${rep}"
      echo "== $tag ($(date '+%H:%M:%S') WIB)"
      gw "{\"profile\":\"$profile\"}"
      ./scripts/reset.sh >/dev/null 2>&1; gw "{\"profile\":\"$profile\"}"
      eval "$(docker compose exec -T redteam python -c "
import gapura, json, shlex
s = gapura.login('sari')
print('TOKEN=' + shlex.quote(s.token)); print('DPOP_JWK=' + shlex.quote(json.dumps(s.key.private_jwk, separators=(',',':'))))
")"
      export TOKEN DPOP_JWK
      NEW=0; [ $conn = new ] && NEW=1
      ( while :; do docker stats --no-stream --format '{{.CPUPerc}} {{.MemUsage}}' gapura-gateway-1; sleep 1; done ) > $OUT/raw/${tag}_stats.txt 2>/dev/null &
      SP=$!
      docker compose --profile tools run --rm -e TOKEN -e DPOP_JWK -e PROFILE=$profile -e NEW_CONN=$NEW -e RATE=$RATE \
        -e WARMUP=$WARMUP -e DURATION=$DURATION bench run --quiet --summary-export /out/raw/${tag}_summary.json \
        --out json=/out/raw/${tag}_points.json.gz /bench/k6-gapura.js > $OUT/raw/${tag}_k6.txt 2>&1
      kill $SP 2>/dev/null; wait $SP 2>/dev/null
      tail -3 $OUT/raw/${tag}_k6.txt
    done
  done
done
gw '{"profile":"gapura"}'
docker compose exec -T gateway curl -s http://172.30.5.10:8081/internal/metrics > $OUT/gateway_metrics.txt
python scripts/bench_summary.py $OUT
