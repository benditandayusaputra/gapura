# BAB 2 Lingkungan Uji

## 2.1 Perangkat

| Butir | Nilai |
| --- | --- |
| Perangkat | laptop BENDTUFF |
| CPU | Intel Core i7-11800H @ 2,30 GHz, 16 thread logis |
| RAM | 23,7 GB (25.478.975.488 byte) |
| Sistem operasi | Windows 11 Home Single Language, versi 10.0.26300 (build 26300) |
| WSL | 2.6.3.0, kernel 6.6.87.2-1; RAM WSL 12,4 GB, 16 CPU (bawaan, tanpa `.wslconfig`) |
| Docker | Docker Desktop 4.98.0, Engine 29.9.2, Compose v2 |
| Browser bukti | Google Chrome 158.0.8127.37 di Windows, dikendalikan Playwright 1.65.3 |

Table: Tabel 2.1 Perangkat uji (`bukti/lingkungan/perangkat.txt`, `docker_version.txt`, `wsl.txt`)

## 2.2 Perangkat lunak

| Komponen | Versi | Keterangan |
| --- | --- | --- |
| GAPURA Gateway, layanan, SOAR, ledger, console-api, pki-tool, tls-relay | Rust 1.100.1, rustls 0.23 dengan aws-lc-rs 1.19.0, axum 0.8.9, cedar-policy 4, jsonwebtoken 10 | dibangun di container `rust:1.100.1-slim-trixie`, dijalankan di `debian:trixie-slim` (OpenSSL 3.5.9) |
| IdP | Keycloak 26.8.2 | fitur `dpop`, `passkeys` |
| Basis data | PostgreSQL 18.7 dengan pgAudit | Debian trixie |
| Telemetri | Vector 0.63.0 | |
| SIEM | Wazuh 4.14.11 (manager, indexer, dashboard) | *single-node*, heap indexer 1 GB |
| Ruang Kendali dan Nusa Niaga | SvelteKit 2.70.4, Svelte 5.60.0, d3-scale 4, d3-shape 3 | dibangun di `node:22-trixie-slim` |
| Penyerang dan tes | Python 3.13.18, pytest 9.2.0, Playwright 1.65.3 (Chromium), httpx 0.29.0 | |
| Benchmark | k6 1.8.3 | |
| Rantai pasok | cosign 3.1.6, registry 3.1.2 | |
| Bukti | tshark 4.4.19, OpenSSL 3.5.9, axe-core 4.14.1 | |

Table: Tabel 2.2 Versi komponen (rincian di `STATUS.md` dan `bukti/lingkungan/image_digests.txt`)

## 2.3 Container

| Container | Image | Jaringan | Port host |
| --- | --- | --- | --- |
| gateway | gapura/rust:dev | z1, z2, z3, z5 | 127.0.0.1:443 |
| svc-order, svc-customer, svc-hr | gapura/rust:dev | z3, z4 | tidak ada |
| postgres | gapura/postgres:18.7 | z4 | tidak ada |
| keycloak | gapura/keycloak:26.8.2 | z5 | tidak ada |
| vector, vector-relay | timberio/vector:0.63.0-debian, gapura/rust:dev | z3, z5 | tidak ada |
| soar | gapura/rust:dev | z2, z5 | tidak ada |
| ledger | gapura/rust:dev | z5 | tidak ada |
| console-api | gapura/rust:dev | z1, z3, z5 | tidak ada |
| wazuh-manager, wazuh-indexer, wazuh-dashboard | Wazuh 4.14.11 | z5 | tidak ada |
| pki | gapura/rust:dev | tanpa jaringan | tidak ada |
| redteam, trafficgen | gapura/redteam:dev | z1 | tidak ada |
| registry (profil alat, S11) | registry:3.1.2 | supply | 127.0.0.1:5000 |

Table: Tabel 2.3 Container yang berjalan saat bukti diambil (18 container, `bukti/lingkungan/compose_ps.txt`)

Digest setiap image ada di `bukti/lingkungan/image_digests.txt`. Semua container Rust dibuat ulang dari image hasil commit yang diuji sebelum bukti diambil.

![Gambar 2.1 Keluaran docker compose ps dan definisi jaringan: semua container berjalan, satu-satunya port prototipe adalah 127.0.0.1:443, jaringan Z2 sampai Z5 internal](bukti/ss/SS-02_compose_ps.png){width=15.5cm}

Gambar 2.1 dirender dari keluaran asli `docker compose ps` dan `docker network inspect`. Kolom port hanya berisi `127.0.0.1:443->443/tcp` milik gateway (dan registry `127.0.0.1:5000` untuk S11). Baris jaringan menunjukkan `internal=true` untuk z2-ingress, z3-app, z4-data, dan z5-sec.

## 2.4 Bukti bahwa sistem berjalan lokal

1. **Port.** Port yang dipublikasikan proyek hanya `127.0.0.1:443` (gateway) dan `127.0.0.1:5000` (registry, profil alat). Daftar soket Windows di `bukti/lingkungan/port_host.txt` juga memuat port container di luar proyek GAPURA yang kebetulan berjalan di laptop yang sama; daftar khusus proyek ada di `port_publish.txt`.
2. **Jaringan internal.** Definisi di `compose.yaml` (salinan di `bukti/lingkungan/compose_networks.yaml`) menandai `z2-ingress`, `z3-app`, `z4-data`, `z5-sec` dengan `internal: true`; hasil `docker network inspect` di `jaringan.txt` mengonfirmasinya. Hanya `z1-internet` yang punya rute ke host.
3. **Commit dan working tree.** Bukti diambil dari commit `bccc356` dengan *working tree* bersih di luar folder `bukti/` (`git_status.txt`). Satu perbaikan *harness* tes S3 (commit `98e8865`, BAB 5.3) dibuat setelahnya, lalu tiga putaran tes diulang.
4. **Waktu.** Semua event, log, dan screenshot memakai WIB. Bilah status Ruang Kendali di setiap screenshot menampilkan LOKAL, jumlah container sehat hasil probe, commit, mode LANGSUNG, dan jam WIB.

![Gambar 2.2 Topologi prototipe: Peta Arsitektur Hidup saat trafik persona berjalan, mengikuti urutan zona Gambar 3.2 proposal](bukti/ss/SS-01_peta_trafik.png){width=15.5cm}

Gambar 2.2 adalah layar Peta di Ruang Kendali, digambar dari topologi `compose.yaml`. Z1 sampai Z4 adalah jalur permintaan, Z5 zona keamanan, dan Z6 sampai Z8 digambar putus-putus sebagai di luar cakupan prototipe. Titik pada jalur adalah permintaan nyata dari generator trafik persona; status setiap node (grup TLS, laju per menit, aturan Wazuh terakhir, blok ledger) dihitung dari event.
