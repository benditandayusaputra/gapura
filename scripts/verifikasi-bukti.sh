#!/bin/sh
# Verifikasi manifest bukti: hash SHA-256 setiap berkas + tanda tangan ML-DSA-65 (CLI gapura-ledger),
# lalu verifikasi independen tanda tangan yang sama dengan OpenSSL 3.5.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
W="$(pwd -W 2>/dev/null || pwd)"
docker run --rm -u root -v "$W/bukti":/bukti:ro gapura/rust:dev sh -c '
  echo "$ gapura-ledger verify-manifest kunci/ledger_mldsa65.pub MANIFEST.sha256 MANIFEST.sig"
  cd /bukti && gapura-ledger verify-manifest kunci/ledger_mldsa65.pub MANIFEST.sha256 MANIFEST.sig . ; r1=$?
  echo
  echo "$ openssl version"; openssl version
  echo "$ openssl pkeyutl -verify -pubin -inkey kunci/ledger_mldsa65.pub -rawin -in MANIFEST.sha256 -sigfile MANIFEST.sig.bin"
  base64 -d MANIFEST.sig > /tmp/sig.bin
  openssl pkey -pubin -in kunci/ledger_mldsa65.pub -noout -text 2>/dev/null | head -1
  openssl pkeyutl -verify -pubin -inkey kunci/ledger_mldsa65.pub -rawin -in MANIFEST.sha256 -sigfile /tmp/sig.bin; r2=$?
  [ $r1 = 0 ] && [ $r2 = 0 ] && echo "HASIL: manifest dan tanda tangan ML-DSA-65 VALID (dua implementasi independen)" || { echo "HASIL: GAGAL"; exit 1; }'
