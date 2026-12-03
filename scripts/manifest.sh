#!/bin/sh
# MANIFEST.sha256 untuk seluruh bukti, ditandatangani kunci ML-DSA-65 ledger (kunci privat tetap di volume ledger).
# Dikecualikan: berkas manifest itu sendiri, hasil verifikasinya (SS-31), dan folder kerja tmp/.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
W="$(pwd -W 2>/dev/null || pwd)"
docker run --rm -u root -v "$W/bukti":/bukti -v gapura_ledger-data:/data:ro gapura/rust:dev sh -c '
  cd /bukti && find . -type f ! -path "./tmp/*" ! -name "MANIFEST.*" ! -name "SS-31_*" ! -name "SS31_*" | sed "s|^\./||" | sort \
    | while read f; do sha256sum "$f"; done > MANIFEST.sha256
  echo "manifest: $(wc -l < MANIFEST.sha256) berkas"
  gapura-ledger sign-manifest /data/ledger_mldsa65.pk8 MANIFEST.sha256 MANIFEST.sig'
