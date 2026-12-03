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

Dokumentasi resmi komponen utama: rustls dan aws-lc-rs [25], Keycloak [22], PostgreSQL [21], Wazuh [23], k6 [24], dan cosign [20].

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

## 2.5 Deploy daring (VPS)

Setelah bukti lokal diambil, kode yang sama dipasang di satu VPS dan diuji ulang dengan tes yang sama. Tujuannya dua: juri dapat mencoba prototipe tanpa memasang apa pun, dan hasil uji terbukti tidak bergantung pada laptop pengembang.

| Butir | Nilai |
| --- | --- |
| Server | VPS Debian 13 (trixie), kernel 6.12, 4 vCPU, 15 GB RAM, dipakai bersama aplikasi lain milik tim |
| Docker | Engine 29.10.0, Compose v5.8.0 |
| Tepi TLS | Caddy 2.11.9 dengan sertifikat Let's Encrypt |
| Commit | `6ce5c78`; biner Rust dan aplikasi web dibangun di server dari `dccdad4`, commit sesudahnya hanya mengubah skrip dan *harness* tes |
| Container | 17 container yang sama dengan lokal (ditambah registry untuk S11), memori terpakai sekitar 3,3 GB |
| Domain | `*.gapura.benditandayusaputra.io` (`api`, `auth`, `konsol`, `niaga`) |

Table: Tabel 2.4 Lingkungan deploy daring (`bukti/vps/lingkungan/`)

| Aspek | Lokal | VPS |
| --- | --- | --- |
| Domain | `gapura.localhost` | `gapura.benditandayusaputra.io` lewat variabel `GAPURA_DOMAIN` |
| TLS dari browser | langsung ke gateway, CA demo | ke Caddy dengan sertifikat publik; `api` hanya X25519MLKEM768, host browser hibrida dengan cadangan klasik |
| Hop ke gateway | tidak ada | Caddy ke gateway dengan TLS, SNI sama, CA demo sebagai trust anchor; gateway menegakkan kebijakan grup yang sama |
| Port host | `127.0.0.1:443` | tidak ada; gateway hanya di jaringan Docker milik Caddy |
| Tidak dibuka ke publik | tidak relevan | konsol admin Keycloak dan realm `master` (403), dashboard Wazuh, halaman phishing S3 |
| Akun | pengguna demo | ditambah `juri1` sampai `juri3` (soc-analyst) dan `tamu1` sampai `tamu3` (customer) |

Table: Tabel 2.5 Perbedaan lingkungan lokal dan VPS (`compose.vps.yaml`, `deploy/vps/`)

Semua tes skenario dijalankan di server dengan `just uji-ulang 3` yang sama, dari container penyerang di dalam stack VPS. Seluruh putaran disimpan di `bukti/vps/tes/`, termasuk yang gagal:

| Putaran (WIB) | Hasil | Keterangan |
| --- | --- | --- |
| 17.48 | 14 dari 15 | S8 gagal karena *race* di *harness*: tes mencari event penolakan sebelum event itu tiba lewat pipeline telemetri. Tes diberi penantian event (maksimal 20 detik); kondisi yang diuji tidak diubah |
| 17.51 sampai 18.01 (6 putaran) | 14 dari 15 | S11 gagal: `pasang.sh` memverifikasi tanda tangan server dengan kunci publik cosign laptop yang tersalin di `bukti/kunci/`. cosign benar menolak tanda tangan dari kunci lain, tetapi konfigurasinya salah. Skrip diubah agar memakai kunci publik lingkungannya sendiri |
| 18.03, 18.05, 18.07 | 15 dari 15, tiga kali | `bukti/vps/tes/ulang_20261203_180334.txt`, 45 dari 45 |

Table: Tabel 2.6 Putaran tes di VPS

Angka utama di VPS konsisten dengan lokal:

- **S8:** pada sembilan putaran, penolakan pertama penyerang terjadi 1,00 sampai 2,01 detik setelah akses *honeytoken* (tes memeriksa sekali per detik, sehingga resolusinya 1 detik), dan Wazuh menyala 0,045 sampai 0,053 detik setelah akses. Sumber: `bukti/vps/log/S8_timeline_runs.json`.
- **S9:** svc-hr dikarantina 1,46 detik setelah heartbeat dinyatakan hilang. Sumber: `bukti/vps/log/S9_quarantine.txt`.
- **S1:** `api` di dalam stack VPS menegosiasikan X25519MLKEM768 dan menolak klien X25519 dengan *alert* 40. Sumber: `bukti/vps/log/S1_openssl.txt`.

Tepi publik diperiksa dari luar server (laptop, lewat internet) dengan `scripts/cek-publik.sh` pada 3 Desember 2026 pukul 20.45 WIB, setelah DNS aktif dan Caddy memperoleh sertifikat Let's Encrypt untuk keempat host:

| Pemeriksaan | Hasil |
| --- | --- |
| `api`, klien X25519MLKEM768 | TLS 1.3, grup X25519MLKEM768, sertifikat publik terverifikasi |
| `api`, klien X25519 saja | ditolak dengan *alert* 40 (*handshake failure*) |
| `konsol`, klien X25519MLKEM768 / X25519 | keduanya diterima (hibrida dengan cadangan klasik) |
| `konsol`, `niaga` | HTTP 200 |
| `api/orders` tanpa token | HTTP 401 `WWW-Authenticate: DPoP`, header gateway `x-gapura-tls-group: X25519MLKEM768` |
| `auth/admin/`, token realm `master` | HTTP 403 |
| *issuer* realm `nusaniaga` | `https://auth.gapura.benditandayusaputra.io/realms/nusaniaga` |

Table: Tabel 2.7 Pemeriksaan tepi publik (`bukti/vps/log/tepi_publik.txt`)

Pemeriksaan pertama menemukan satu kesalahan konfigurasi: semua host yang diteruskan ke gateway menjawab HTTP 421. Untuk upstream HTTPS, Caddy tidak meneruskan header `Host` asli, padahal gateway memilih layanan dari `Host`. Konfigurasi Caddy ditambah `header_up Host {http.request.host}` (`deploy/vps/gapura.caddy`), lalu pemeriksaan diulang dengan hasil Tabel 2.7. Tombol masuk di kedua aplikasi membuka halaman login Keycloak publik; login penuh tidak dicoba agar akun juri tetap belum terdaftar.

![Gambar 2.3 Ruang Kendali daring di https://konsol.gapura.benditandayusaputra.io dengan sertifikat publik Let's Encrypt](bukti/vps/ss/SS-32_konsol_daring.png){width=15.5cm}

![Gambar 2.4 Nusa Niaga daring di https://niaga.gapura.benditandayusaputra.io](bukti/vps/ss/SS-33_niaga_daring.png){width=15.5cm}
