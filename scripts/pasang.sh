#!/bin/sh
# just pasang <image>: verifikasi cosign dulu; hanya image bertanda tangan pipeline yang boleh menggantikan svc-order.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
W="$(pwd -W 2>/dev/null || pwd)"
IMG=${1:?pemakaian: just pasang svc-order:<tag>}
REF=localhost:5000/gapura/$IMG
docker pull -q $REF >/dev/null 2>&1 || true
DIGEST=$(docker inspect --format '{{index .RepoDigests 0}}' $REF 2>/dev/null | sed 's/.*@//')
[ -n "$DIGEST" ] || { echo "image $REF tidak ditemukan di registry lokal"; exit 2; }
VREF=localhost:5000/gapura/${IMG%%:*}@$DIGEST
echo "$ cosign verify --key cosign.pub --insecure-ignore-tlog=true $VREF"
if docker run --rm --network container:gapura-registry-1 -v "$W/bukti/kunci":/k:ro gcr.io/projectsigstore/cosign:v3.1.6 \
     verify --key /k/cosign.pub --insecure-ignore-tlog=true "$VREF" > /tmp/cosign.$$ 2>&1; then
  cat /tmp/cosign.$$ | head -5
  if [ "${PASANG_DRY:-0}" = 1 ]; then
    echo "VERIFIKASI BERHASIL: $REF boleh dipasang (mode uji: container tidak diganti)"; ACT="boleh dipasang (mode uji)"
  else
    echo "VERIFIKASI BERHASIL: svc-order diganti dengan $REF"
    SVC_ORDER_IMAGE=$REF docker compose up -d svc-order; ACT="container svc-order diganti"
  fi
  ./scripts/konsol.sh POST /api/observe "{\"class\":\"system\",\"activity\":\"image_accepted\",\"scenario\":\"S11\",\"decision\":\"allow\",\"detail\":\"cosign verify berhasil untuk $VREF, $ACT\"}" >/dev/null
else
  cat /tmp/cosign.$$ | tail -4
  echo "PEMASANGAN DITOLAK: $REF tidak bertanda tangan pipeline GAPURA. Container svc-order tidak diubah."
  ./scripts/konsol.sh POST /api/observe "{\"class\":\"system\",\"activity\":\"image_rejected\",\"scenario\":\"S11\",\"decision\":\"deny\",\"severity\":\"high\",\"detail\":\"cosign verify gagal untuk $VREF: pemasangan ditolak\",\"attack\":{\"mitre\":\"T1195.002\",\"mitre_name\":\"Compromise Software Supply Chain\"}}" >/dev/null
  rm -f /tmp/cosign.$$; exit 1
fi
rm -f /tmp/cosign.$$
