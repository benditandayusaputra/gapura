#!/bin/sh
# just bukti: pengambilan bukti otomatis lengkap (LAPORAN.md bagian 1, 4, 6, 7).
#   1. lingkungan (perangkat, Docker, container, digest, port, jaringan internal, commit)
#   2. reset bersih, rekaman sesi, semua skenario lewat tombol Mode Juri + screenshot (Chrome asli)
#   3. tiga putaran tes dari reset (JUnit), pcap S1, render terminal
#   4. log event, manifest SHA-256, tanda tangan ML-DSA-65, verifikasi
# Benchmark tidak diulang di sini (jalankan just bench); hasilnya ikut masuk manifest.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
W="$(pwd -W 2>/dev/null || pwd)"
PY=evidence/.venv/Scripts/python.exe
L=bukti/lingkungan; mkdir -p $L bukti/log bukti/ss bukti/tes bukti/pcap bukti/kunci
STAMP=$(date +%Y%m%d_%H%M%S)
log() { echo "== $* ($(date '+%H:%M:%S') WIB)"; }

log "1. lingkungan"
# Status dicatat sebelum menulis apa pun; folder bukti/ sendiri adalah keluaran, jadi dikecualikan.
GS=$(git status --porcelain -- . ':!bukti')
git rev-parse HEAD > $L/git_commit.txt
{ echo "commit: $(git rev-parse HEAD)"; echo "status working tree (di luar bukti/) saat just bukti dimulai:"; echo "$GS"; echo "(kosong = bersih)"; } > $L/git_status.txt
# Semua container Rust dibuat ulang dari image hasil commit ini.
GIT_COMMIT=$(git rev-parse --short HEAD) docker compose up -d --force-recreate gateway svc-order svc-customer svc-hr soar ledger console-api pki vector-relay >/dev/null 2>&1
./scripts/wait-healthy.sh
powershell -NoProfile -Command "Get-ComputerInfo -Property CsName,CsProcessors,CsNumberOfLogicalProcessors,CsTotalPhysicalMemory,OsName,OsVersion,OsBuildNumber,WindowsVersion | Format-List" > $L/perangkat.txt 2>&1
wsl --version 2>/dev/null | tr -d '\000' > $L/wsl.txt
docker version > $L/docker_version.txt 2>&1
docker compose version >> $L/docker_version.txt 2>&1
docker compose ps --format 'table {{.Name}}\t{{.Image}}\t{{.Status}}\t{{.Ports}}' > $L/compose_ps.txt
docker compose images --format json > $L/compose_images.json 2>/dev/null || true
docker image ls --digests --format '{{.Repository}}:{{.Tag}}\t{{.Digest}}\t{{.ID}}' | grep -E 'gapura|keycloak|wazuh|vector|k6|postgres|python|node|debian|rust' > $L/image_digests.txt
for n in z1-internet z2-ingress z3-app z4-data z5-sec; do
  docker network inspect gapura_$n --format "$n internal={{.Internal}} subnet={{range .IPAM.Config}}{{.Subnet}}{{end}}"
done > $L/jaringan.txt
powershell -NoProfile -Command "Get-NetTCPConnection -State Listen | Where-Object { \$_.OwningProcess -in (Get-Process -Name 'com.docker.backend','wslrelay','vpnkit' -ErrorAction SilentlyContinue).Id } | Select-Object LocalAddress,LocalPort | Sort-Object LocalPort | Format-Table -AutoSize" > $L/port_host.txt 2>&1
docker compose ps --format '{{.Name}} {{.Publishers}}' | grep -v '\[\]' > $L/port_publish.txt
sed -n '/^networks:/,/^volumes:/p' compose.yaml > $L/compose_networks.yaml

log "2. commit di bilah status, reset bersih, rekaman"
GIT_COMMIT=$(git rev-parse --short HEAD) docker compose up -d console-api >/dev/null 2>&1
sleep 5
./scripts/reset.sh
./scripts/konsol.sh POST /api/recordings "{\"action\":\"start\",\"label\":\"bukti\"}" >/dev/null
sleep 3

log "3. screenshot otomatis + semua skenario lewat Mode Juri (Chrome di Windows)"
$PY evidence/capture.py 2>&1 | tee bukti/log/capture_$STAMP.txt | grep -E "^\[|saved|Error|error"
./scripts/konsol.sh POST /api/recordings "{\"action\":\"stop\"}"

log "4. pcap S1 (publik hibrida, klasik ditolak, hop internal)"
./scripts/pcap-s1.sh

log "5. tiga putaran semua tes dari reset"
./scripts/uji-ulang.sh 3 | tee bukti/tes/uji_ulang_$STAMP.log | grep -E "putaran|passed|failed"

log "6. log event"
# Event benchmark B1 (sekitar 450 ribu per run) dan baris pgAudit (didominasi SELECT dari benchmark)
# tidak disalin; jumlah pgAudit per pengguna basis data dicatat di pgaudit_ringkasan.txt. Semua tetap di volume events.
docker run --rm -v gapura_events:/events -v "$W/bukti/log":/out debian:trixie-slim sh -c 'for f in /events/*.ndjson; do grep -v "\"scenario\":\"B1\"" "$f" | grep -v "\"ip\":\"172.30.1.30\"" | grep -v "\"activity\":\"pgaudit\"" > /out/events_$(basename $f); grep "\"activity\":\"pgaudit\"" "$f" | grep -o "\"db_user\":\"[a-z_]*\"" | sort | uniq -c > /out/pgaudit_ringkasan_$(basename $f .ndjson).txt; done; ls -la /out/events_*.ndjson /out/pgaudit_*'
cp bukti/tes/semua_*.xml bukti/tes/ 2>/dev/null || true

log "7. render terminal"
docker compose ps --format 'table {{.Name}}\t{{.Status}}\t{{.Ports}}' > bukti/log/SS02_compose_ps.txt
$PY evidence/render_terminal.py SS-02 compose_ps "docker compose ps: semua container berjalan, port host hanya 127.0.0.1" bukti/log/SS02_compose_ps.txt $L/jaringan.txt
$PY evidence/render_terminal.py SS-06 openssl_s_client "openssl s_client: X25519MLKEM768 dinegosiasikan, klien klasik ditolak di api.gapura.localhost" bukti/log/S1_openssl.txt
[ -f bukti/bench/raw/gapura_reuse_1_k6.txt ] && $PY evidence/render_terminal.py SS-30 k6_ringkasan "Ringkasan k6 (profil GAPURA dan baseline, pengulangan 1)" bukti/bench/raw/baseline_reuse_1_k6.txt bukti/bench/raw/gapura_reuse_1_k6.txt bukti/bench/raw/gapura_new_1_k6.txt
[ -f bukti/log/S11_cosign.txt ] && $PY evidence/render_terminal.py SS-28 cosign "cosign verify gagal untuk image disusupi, pemasangan ditolak" bukti/log/S11_cosign.txt
[ -f bukti/log/S1_tshark.txt ] && $PY evidence/render_terminal.py SS-07b tshark_keyshare "tshark: key_share X25519MLKEM768 (0x11EC) di ClientHello dan ServerHello" bukti/log/S1_tshark.txt

log "8. manifest dan tanda tangan ML-DSA-65"
./scripts/manifest.sh
./scripts/verifikasi-bukti.sh > bukti/log/SS31_verifikasi_bukti.txt 2>&1; cat bukti/log/SS31_verifikasi_bukti.txt | tail -6
# SS-31 dan log verifikasinya adalah hasil verifikasi manifest itu sendiri, jadi tidak ikut di dalam manifest.
$PY evidence/render_terminal.py SS-31 verifikasi_bukti "just verifikasi-bukti: manifest dan tanda tangan ML-DSA-65" bukti/log/SS31_verifikasi_bukti.txt
log "selesai"
