#!/bin/sh
# DESAIN.md bagian 9: kata terlarang dan karakter em dash di UI, dokumen, dan laporan.
cd "$(dirname "$0")/.."
fail=0
FILES="web/src docs laporan/sumber README.md STATUS.md"
if grep -rn "$(printf '\342\200\224')" $FILES 2>/dev/null; then echo "GAGAL: karakter em dash"; fail=1; fi
WORDS='Selamat datang kembali|canggih|revolusioner|\bmulus\b|next-gen|berbasis AI|solusi terdepan|\bOops\b|Terjadi kesalahan|Dashboard Overview'
if grep -rniE "$WORDS" web/src laporan/sumber README.md 2>/dev/null; then echo "GAGAL: kata terlarang"; fail=1; fi
# Tanda seru di teks antarmuka: cari di markup Svelte (di luar ekspresi kode) dan di laporan.
if grep -rnE '>[^<{}]*![^=<{}]*<' web/src --include=*.svelte; then echo "GAGAL: tanda seru di teks UI"; fail=1; fi
if grep -rnE '[A-Za-z]!( |$)' laporan/sumber 2>/dev/null; then echo "GAGAL: tanda seru di laporan"; fail=1; fi
# Emoji (rentang umum)
if grep -rnP '[\x{1F300}-\x{1FAFF}\x{2600}-\x{27BF}]' web/src laporan/sumber docs 2>/dev/null; then echo "GAGAL: emoji"; fail=1; fi
[ $fail = 0 ] && echo "lint-teks: LULUS (tanpa em dash, kata terlarang, tanda seru, atau emoji)"
exit $fail
