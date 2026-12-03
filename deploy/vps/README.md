# Deploy GAPURA di VPS

Stack yang sama dengan demo lokal, dijalankan di satu VPS Debian dengan domain publik.
Perbedaan dengan lokal hanya tiga hal:

1. `GAPURA_DOMAIN` berisi domain publik (lokal: `gapura.localhost`). Gateway, SOAR, Keycloak, sertifikat gateway, harness tes, dan aplikasi web membaca domain dari variabel ini (aplikasi web menurunkannya dari nama host browser).
2. `compose.vps.yaml` memasukkan gateway ke network `web` milik reverse proxy server (alias `gapura-gateway`) dan menghapus port host `127.0.0.1:443`.
3. TLS publik diterminasi Caddy (`gapura.caddy`) dengan sertifikat Let's Encrypt. Kebijakan grup di tepi sama dengan gateway lokal: `api` hanya menerima X25519MLKEM768 (`curves x25519mlkem768`), host browser menawarkan X25519MLKEM768 dengan cadangan klasik. Caddy lalu membuka hop TLS kedua ke gateway dengan SNI yang sama dan CA demo sebagai trust anchor, dan gateway menegakkan kebijakan grup yang sama pada hop itu.

Yang sengaja tidak dibuka ke publik: konsol admin Keycloak dan realm `master` (403 di Caddy), dashboard Wazuh, dan halaman phishing S3 (`phish.localhost`, hanya bisa dijangkau container penyerang di dalam stack).

## Langkah

DNS: `*.gapura.<domain>` A dan AAAA ke alamat VPS.

```
git clone git@github.com:benditandayusaputra/gapura.git /srv/apps/gapura/repo
cd /srv/apps/gapura/repo
export GAPURA_DOMAIN=gapura.benditandayusaputra.io
./scripts/bootstrap.sh                  # image Rust, CA, SVID, kunci, .env berisi rahasia acak
printf 'GAPURA_DOMAIN=%s\nCOMPOSE_FILE=compose.yaml:compose.vps.yaml\n' "$GAPURA_DOMAIN" >> .env
./scripts/build-web.sh
GIT_COMMIT=$(git rev-parse --short HEAD) docker compose up -d --build
./scripts/wait-healthy.sh && ./scripts/reset.sh
cp .secrets/pki/browser-ca.crt /srv/proxy/sites/gapura-browser-ca.pem
cp deploy/vps/gapura.caddy /srv/proxy/sites/gapura.caddy
docker exec caddy caddy reload --config /etc/caddy/Caddyfile
. ./.env && docker run --rm --network gapura_z5-sec -v "$PWD/deploy/keycloak":/kc python:3.13.18-slim-trixie \
  python /kc/akun_juri.py http://keycloak:8080 "$KC_ADMIN_PASSWORD" 3
```

`COMPOSE_FILE` di `.env` membuat semua skrip (`reset.sh`, `uji-semua.sh`, `wait-healthy.sh`) otomatis memakai override VPS.

Uji di server tanpa menimpa bukti lokal: `UJI_OUT=bukti/tmp/vps ./scripts/uji-semua.sh`.

## Akun demo publik

`akun_juri.py` membuat `juri1` sampai `juri3` (peran soc-analyst, untuk Ruang Kendali) dan `tamu1` sampai `tamu3` (peran customer, untuk Nusa Niaga). Akun tidak punya kredensial: orang pertama yang masuk mendaftarkan *passkey* di perangkatnya sendiri, dan sejak itu akun hanya bisa dibuka dengan *passkey* tersebut.
