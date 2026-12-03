#!/bin/sh
# Demo S11: buat image tiruan svc-order:disusupi (tidak ditandatangani), lalu just pasang menolaknya.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
printf 'FROM gapura/rust:dev\nRUN echo "pintu belakang" > /tmp/backdoor\n' | docker build -q -t localhost:5000/gapura/svc-order:disusupi - >/dev/null
docker push -q localhost:5000/gapura/svc-order:disusupi >/dev/null
{ echo "## image bertanda tangan pipeline"; ./scripts/pasang.sh svc-order:1.0 2>&1 | grep -vE "Container|Running|Started|Waiting|Healthy"
  echo; echo "## image tiruan (tanpa tanda tangan)"; ./scripts/pasang.sh svc-order:disusupi 2>&1; } | tee "${S11_LOG:-bukti/log}/S11_cosign.txt"
