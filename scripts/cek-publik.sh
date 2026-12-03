#!/bin/sh
# Verifikasi tepi publik deploy daring dari luar server: grup TLS per host, sertifikat publik, jalur yang ditutup.
# usage: cek-publik.sh [domain]   (default gapura.benditandayusaputra.io). Keluaran ke stdout.
D=${1:-gapura.benditandayusaputra.io}
export MSYS_NO_PATHCONV=1
docker run --rm gapura/rust:dev sh -c "
echo \"# \$(date -u -d @\$((\$(date +%s) + 25200)) '+%Y-%m-%d %H:%M:%S') WIB, \$(openssl version)\"
s() { echo; echo \"\\$ openssl s_client -connect \$1:443 -servername \$1 -groups \$2 -brief\"; echo Q | openssl s_client -connect \$1:443 -servername \$1 -groups \$2 -brief 2>&1 | grep -E 'Protocol|group|Verification|Peer cert|alert|error' ; }
s api.$D X25519MLKEM768
s api.$D X25519
s konsol.$D X25519MLKEM768
s konsol.$D X25519
c() { echo; echo \"\\$ curl \$*\"; curl -s -o /dev/null -w 'HTTP %{http_code}\n' \"\$@\"; }
c https://konsol.$D/
c https://niaga.$D/
c https://api.$D/orders
c https://auth.$D/admin/
c https://auth.$D/realms/master/protocol/openid-connect/token
echo; echo \"\\$ curl -s https://auth.$D/realms/nusaniaga/.well-known/openid-configuration (issuer)\"
curl -s https://auth.$D/realms/nusaniaga/.well-known/openid-configuration | sed 's/,/\n/g' | grep '\"issuer\"'
echo; echo \"\\$ curl -sI https://api.$D/orders (header gateway)\"
curl -sI https://api.$D/orders | grep -iE '^(HTTP|www-authenticate|x-gapura)'
"
