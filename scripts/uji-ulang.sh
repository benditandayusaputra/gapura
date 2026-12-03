#!/bin/sh
# Ulangi semua tes skenario N kali, masing-masing dari just reset. Ringkasan ke ${UJI_OUT:-bukti}/tes/.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
N=${1:-3}; STAMP=$(date +%Y%m%d_%H%M%S); OUT=${UJI_OUT:-bukti}/tes/ulang_$STAMP.txt
mkdir -p "$(dirname "$OUT")"; : > "$OUT"; fail=0
for i in $(seq 1 "$N"); do
  echo "== putaran $i/$N ($(date '+%Y-%m-%d %H:%M:%S') WIB)" | tee -a "$OUT"
  ./scripts/reset.sh | tail -1 | tee -a "$OUT"
  sleep 5
  if ./scripts/uji-semua.sh > /tmp/uji.$$ 2>&1; then r=LULUS; else r=GAGAL; fail=1; fi
  tail -1 /tmp/uji.$$ | tee -a "$OUT"; echo "hasil putaran $i: $r" | tee -a "$OUT"
  [ "$r" = GAGAL ] && grep -E "^FAILED|Error" /tmp/uji.$$ | head -20 | tee -a "$OUT"
done
rm -f /tmp/uji.$$
exit $fail
