#!/bin/sh
# DESAIN.md bagian 10 butir 1 dan 6: tanpa hex mentah, kelas warna Tailwind bawaan, gradien, blur, atau bayangan di web/src.
cd "$(dirname "$0")/.."
fail=0
check() { if grep -rnE "$2" web/src --include=*.svelte --include=*.ts --include=*.css; then echo "GAGAL: $1"; fail=1; fi; }
check "nilai hex mentah" '#[0-9a-fA-F]{3,8}\b'
check "warna rgb/hsl mentah" '\b(rgb|rgba|hsl|hsla)\('
check "kelas warna bawaan Tailwind" '\b(bg|text|border|from|to|via|ring|fill|stroke)-(slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-[0-9]{2,3}\b'
check "gradien" 'gradient\('
check "blur atau efek kaca" 'blur\(|backdrop-filter'
check "bayangan" 'box-shadow|drop-shadow|text-shadow'
check "ungu/indigo/violet" '\b(purple|indigo|violet)\b'
check "Math.random untuk data tampilan" 'Math\.random'
[ $fail = 0 ] && echo "lint-desain: LULUS (web/src hanya memakai token design/tokens.css)"
exit $fail
