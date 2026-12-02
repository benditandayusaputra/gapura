# STATUS Prototipe GAPURA

Catatan progres, keputusan, versi yang dipin, penyimpangan dari spesifikasi, dan hasil spike.
Zona waktu WIB. Fase berjalan: **Fase 3 akhir / Fase 4** (benchmark, bukti, laporan).
Nama tim di sampul laporan masih `[NAMA TIM]` (belum diisi pengguna).

## Ringkasan posisi

| Fase | Status | Gerbang |
| --- | --- | --- |
| 0 Fondasi dan spike | selesai: spike A sampai G punya hasil (semua lulus, tanpa cadangan) | G0 lulus |
| 1 Jalur akses | selesai: gateway, layanan, PostgreSQL, realm, harness, tes S1 S2 S4 S5 | G1: tes 3x dari reset lulus (2026-12-03 01:19 sampai 01:21); login Windows Hello asli menunggu pengguna |
| 2 Deteksi dan respons | selesai: Vector, Wazuh, SOAR, CAEP, ledger, risiko v2, tes S6 sampai S10 | G2 lulus: 13 tes 3x dari reset (01:26 sampai 01:31), S8 2,0 detik |
| 3 Ruang Kendali | 7 layar + Nusa Niaga + phishing; lint-desain dan lint-teks lulus; benchmark berjalan | D1 (persetujuan desain) menunggu pengguna |
| 4 Bukti dan laporan | skrip bukti, render terminal, manifest ML-DSA-65, pembangun laporan siap | belum |
| 5 Gladi | naskah demo dan daftar periksa ditulis (`docs/NASKAH_DEMO.md`, `docs/CEKLIS_DEMO.md`); reset 9 sampai 12 detik | belum |

## T0.1 Prasyarat (2026-12-03)

| Butir | Hasil |
| --- | --- |
| Laptop | Intel Core i7-11800H (16 thread), RAM 23,7 GB, Windows 11 Home Single Language |
| Docker | Docker Desktop, Engine 29.9.2, backend WSL2 (kernel 6.6.87.2) |
| WSL | 2.6.3.0; RAM WSL 12,4 GB (bawaan, tanpa `.wslconfig`), 16 CPU |
| `vm.max_map_count` | 262144 (sudah cukup untuk Wazuh indexer, tidak perlu mengubah WSL) |
| Port 443, 8443, 8444 | bebas |
| Node | v18.20.4 (README meminta 22; build web dilakukan di container node:22) |
| `just` | belum ada, dipasang lewat `winget install Casey.Just` (1.59.0), sesuai daftar persiapan README |
| mkcert | tidak dipasang. Diganti CA demo buatan `pki-tool` (lihat keputusan K1) |
| Chrome | 158.0.8127.37 |
| Git | 2.55.0 |

## Versi yang dipin

| Komponen | Versi / digest |
| --- | --- |
| Rust builder | rust:1.100.1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 |
| Runtime layanan Rust | debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0 (Debian 13.8, OpenSSL 3.5.9) |
| PostgreSQL | postgres:18.7-trixie@sha256:64c8b0d31e4ab6ea665e8426ea406a94bf52de3c05b3a4a8bf713704eefa9328 + postgresql-18-pgaudit |
| Keycloak | quay.io/keycloak/keycloak:26.8.2@sha256:7e66a96e4739239070aeaf72e4c5decf0f7f682cfc725b9f7ea2b336eaba38b3 (fitur dpop, passkeys) |
| Wazuh | manager/indexer/dashboard 4.14.11 (digest di compose.yaml), wazuh-certs-generator 0.0.5 |
| Vector | timberio/vector:0.63.0-debian@sha256:66a72f7c2ba5e0a8a188cf8d5ea50eb7f9802b24150190fed33e577eb60bba54 |
| k6 | grafana/k6:1.8.3@sha256:2cd9cd09e4119340a122aaf06f30cf3009c19db23b87954909fba0d3eda58e08 |
| Python (redteam) | python:3.13.18-slim-trixie@sha256:168d3a5d10f2152f8e8d77b6843ac82c22a846cfefeef7afdf9aa630404e82a7 |
| Node (build web) | node:22-trixie-slim@sha256:f0960f8dc047f358e3fb428f36ccba21732194fa5f0cac849f401e63e62fb9e6 |
| Crate utama | rustls 0.23 + aws-lc-rs 1.19.0, axum 0.8.9, cedar-policy 4, jsonwebtoken 10, rcgen 0.14, rusqlite 0.37, fips204 0.4 (tes). Versi pasti di `Cargo.lock` |

## Hasil spike

### Spike A: gateway TLS 1.3 X25519MLKEM768, kebijakan grup per SNI (LULUS, sebagian)

Klien: `openssl s_client` OpenSSL 3.5.9 (Debian trixie) dari jaringan z1.

```
$ openssl s_client -connect api.gapura.localhost:443 -groups X25519MLKEM768 -brief
Protocol version: TLSv1.3
Negotiated TLS1.3 group: X25519MLKEM768
$ openssl s_client -connect api.gapura.localhost:443 -groups X25519 -brief
error:0A000410:SSL routines:ssl3_read_bytes:ssl/tls alert handshake failure ... SSL alert number 40
$ openssl s_client -connect niaga.gapura.localhost:443 -groups X25519 -brief
Protocol version: TLSv1.3   (cadangan kompatibilitas diterima, event peringatan tercatat)
```

Event gateway: `handshake` grup X25519MLKEM768 (api), `handshake_failed` "peer is incompatible: NoKxGroupsInCommon" (klien klasik ke api), `handshake` grup X25519 severity medium "koneksi jatuh ke grup klasik" (niaga).
Bukti Chrome dan tshark diambil di Fase 4 (SS-05, SS-07, `just bukti`).

### Spike C: Cedar di dalam proses (LULUS)

cedar-policy 4, skema mode strict lulus (`policies/gapura.cedarschema`, 11 kebijakan). 13 tes unit lulus (`cargo test -p gateway`).
Mikro-benchmark 20.000 keputusan termasuk pembangunan entitas dan konteks: **p50 92,5 µs, p95 141,9 µs, p99 188,0 µs**.

### Spike D: ML-DSA-65 (LULUS)

Pustaka terpilih: **aws-lc-rs 1.19.0** (`signature::PqdsaKeyPair`, ML_DSA_65), karena sudah menjadi penyedia kripto rustls di proyek ini (satu pustaka kripto untuk TLS dan ledger).
Uji:
- 15 vektor resmi NIST ACVP sigVer ML-DSA-65 (external, pure; `crates/ledger/tests/vectors`) lulus di crate `fips204` (implementasi Rust murni independen).
- aws-lc-rs hanya membuka antarmuka konteks kosong; satu-satunya vektor ACVP dengan konteks kosong (tcId 40, harus ditolak) lulus.
- Tanda tangan aws-lc-rs diverifikasi `fips204`, dan sebaliknya; tanda tangan yang diubah 1 bit ditolak. Ukuran tanda tangan 3.309 byte, kunci publik 1.952 byte.
- Kunci publik diekspor sebagai SPKI PEM agar bisa diverifikasi ulang dengan OpenSSL 3.5 (`openssl pkeyutl`) di Fase 4.

### Spike E: Vector ke Wazuh ke SOAR (LULUS)

Event `verify_failed` dikirim lewat relay mTLS ke Vector, diteruskan TCP syslog (JSON) ke Wazuh, aturan 100150 level 15 menyala (MITRE T1070 Indicator Removal, Defense Evasion), integrasi `custom-gapura` memanggil SOAR, SOAR menjalankan playbook `ledger-tamper`. Alert Wazuh 17:55:49,904 UTC, langkah pertama SOAR 00:55:50,523 WIB (0,62 detik). `wazuh-logtest`: aturan 100100 menyala untuk event honeytoken (MITRE T1005 Collection).

### Spike G: PostgreSQL 18 `ssl_groups = 'X25519MLKEM768'` (LULUS)

```
$ openssl s_client -starttls postgres -connect postgres:5432 -groups X25519MLKEM768 -brief
Negotiated TLS1.3 group: X25519MLKEM768
$ openssl s_client -starttls postgres -connect postgres:5432 -groups X25519
... alert handshake failure (40)
```
Layanan Rust tersambung lewat tokio-postgres-rustls dengan penyedia hibrida saja (tanpa cadangan klasik), jadi koneksi yang berhasil pasti hibrida.

## Keputusan dan penyimpangan dari spesifikasi

| ID | Keputusan | Alasan |
| --- | --- | --- |
| K1 | mkcert tidak dipakai. `pki-tool` membuat "GAPURA Demo Browser CA" dan sertifikat `*.gapura.localhost`, `phish.localhost` | Menghindari perubahan trust store Windows tanpa izin. Playwright mempercayai CA lewat `--ignore-certificate-errors-spki-list`. Untuk demo manual (Windows Hello, SS-05) pengguna akan diminta izin memasang `.secrets/pki/browser-ca.crt` ke store CurrentUser, dan bisa dicabut setelah lomba |
| K2 | Satu image runtime `gapura/rust:dev` berisi semua binary Rust; tiap container menjalankan binary berbeda | Build lebih cepat dan konsisten; versi tetap dipin lewat Cargo.lock dan digest image dasar |
| K3 | Vector 0.63 sebagai server TLS hanya mendukung TLS 1.2 (tidak ada opsi versi). Ditambahkan `tls-relay` (Rust, 40 baris) di namespace jaringan Vector: menerima mTLS TLS 1.3 X25519MLKEM768 di :8687 dan meneruskan ke Vector lewat loopback 127.0.0.1:8688 | Menjaga jalur telemetri internal tetap hibrida. Sisi klien Vector (ke console-api, ledger, SOAR) terbukti hibrida karena server rustls tujuan hanya menerima X25519MLKEM768 |
| K4 | SVID Vector berlaku 24 jam, SVID lain 1 jam (rotasi tiap 20 menit oleh container `pki`) | Vector tidak bisa memuat ulang berkas TLS tanpa restart. Produksi: spiffe-helper |
| K5 | Gateway ke Keycloak memakai HTTP di dalam z5 | Keycloak 26 berjalan di JDK 21 yang belum mendukung grup hibrida ML-KEM di JSSE. Dicatat sebagai keterbatasan |
| K6 | Gateway ke Wazuh dashboard memakai TLS dengan grup hibrida lalu klasik | Dashboard berbasis Node/OpenSSL 3.0 tanpa ML-KEM. Dashboard diakses lewat gateway di `wazuh.gapura.localhost` (bukan port 8444) karena container di jaringan internal tidak bisa mem-publish port |
| K7 | Web Ruang Kendali memakai CSS biasa yang hanya merujuk `design/tokens.css`, tanpa Tailwind | Mengurangi risiko kelas warna bawaan Tailwind; `just lint-desain` tetap memeriksa hex mentah |
| K8 | Kebijakan Cedar prototipe adalah perluasan Lampiran B proposal: entitas Document dan Console, aksi document:*, console:*, order:create, customer:approve-export; `customer-own-orders` dilonggarkan (syarat R < 60 dipindah ke `read-only-band`); `analyst-export` tidak mensyaratkan perangkat terkelola karena postur perangkat masuk skor risiko | SPEC_TEKNIS.md bagian 8 |
| K9 | Pendaftaran passkey pertama: pengguna demo dibuat tanpa kredensial; login pertama (username) langsung meminta pendaftaran passkey | Penyederhanaan demo (trust on first use). Produksi memakai verifikasi identitas sebelum pendaftaran |
| K10 | Step-up (RFC 9470): gateway mencatat waktu tantangan per pengguna; `step_up_fresh` benar bila `auth_time` token lebih baru dari tantangan dan kurang dari 5 menit | Keycloak tidak menjamin nilai `acr` khusus tanpa flow LoA; `auth_time` dapat diverifikasi dari token |
| K11 | Tanda tangan sertifikat TLS masih ECDSA P-256 | Sesuai SPEC_TEKNIS.md bagian 3: PKI ganda ML-DSA-65 adalah peta jalan produksi |

## Kalibrasi skor risiko

Bobot dan aturan awal sesuai SPEC_TEKNIS.md bagian 7. Penafsiran yang dipakai:
- "Jenis sumber daya yang belum pernah diakses" = aksi Cedar per pengguna (mis. `order:read`, `customer:export`), +20, meluruh 10 poin per menit.
- "+40 bila token yang sama dicoba dengan kunci lain" dihitung per percobaan dalam 10 menit, maksimum S_identitas 100.
- Status perilaku disimpan per pengguna (bukan per sesi) agar eskalasi tetap berlanjut ketika pengguna masuk ulang dengan kunci DPoP baru.

### Spike B: Keycloak passkey dan token terikat DPoP (LULUS)

Keycloak 26.8.2 (fitur `dpop`, `passkeys`), alur masuk `gapura-passkey`: cookie ATAU (Username Form, lalu WebAuthn Passwordless bila pengguna sudah punya passkey). Pengguna tanpa passkey mendaftar di login pertama (required action `webauthn-register-passwordless`). Login lewat gateway dengan *virtual authenticator* Chromium 1,9 detik. Token akses:
```
{"iss": "https://auth.gapura.localhost/realms/nusaniaga", "aud": ["gapura-api","account"], "sid": "2Kank7as...",
 "auth_time": 1796234890, "region": "JKT", "cnf": {"jkt": "CnalflJGQ3X_...", "kc-jkt-type": "DPoP"}, "azp": "niaga-web"}
```
`cnf.jkt` sama dengan thumbprint kunci DPoP pemohon. `GET /orders` diizinkan (R = 13, kebijakan customer-own-orders, grup X25519MLKEM768), RLS mengembalikan 6 pesanan milik Sari saja. Cadangan BFF tidak diperlukan.

Temuan saat spike: (1) Keycloak 26.8 mewajibkan audiens `kc-admin-api` untuk Admin REST API, sehingga klien `soar` diberi default client scope `kc-admin-api`; (2) Python 3.13 memakai `VERIFY_X509_STRICT`, sehingga `pki-tool` menambahkan Authority Key Identifier pada sertifikat daun; (3) Keycloak mendeteksi *cloned authenticator* bila counter passkey mundur, sehingga penyimpanan kredensial *virtual authenticator* digabung dengan mengambil signCount tertinggi.

### Spike F: k6 dengan X25519MLKEM768 dan DPoP ES256 per permintaan (LULUS)

k6 1.8.3 (Go crypto/tls) menegosiasikan X25519MLKEM768 tanpa konfigurasi (300 event handshake hibrida dari IP bench 172.30.1.30). Bukti DPoP ES256 baru per permintaan dibuat lewat WebCrypto k6 (`crypto.subtle.sign`, kunci JWK privat diimpor dari harness). Uji 50 rps 5 detik: 351/351 HTTP 200, p95 3,49 ms. `bench-client` cadangan tidak diperlukan (crate tetap ada sebagai stub).

## Hasil Fase 1 dan 2

| Tes | Hasil |
| --- | --- |
| S1 kanal hibrida | `api` hanya X25519MLKEM768, klien X25519 ditolak alert 40, `niaga` cadangan klasik dengan event peringatan, hop internal svc-order X25519MLKEM768 |
| S2 passkey dan akses sah | allow oleh customer-own-orders, R < 40, rincian latensi per tahap tercatat |
| S3 phishing AiTM | Chrome menolak dengan SecurityError (RP ID bukan sufiks domain `phish.localhost`); signCount passkey tidak berubah |
| S4 BOLA | 4 permintaan 403 "customer-own-orders (tidak cocok)", RLS 0 baris, Wazuh 100120 menyala |
| S5 token dicuri | 401 dpop_key_mismatch, dpop_missing, dpop_replay; Wazuh 100110, SOAR dpop-replay, CAEP mencabut sesi Sari |
| S6 risiko adaptif | allow, step-up (R 40-59), allow setelah step-up, baca-saja (R 60-79, ekspor 403, baca 200), deny R >= 80 lalu CAEP |
| S7 segmentasi | Z1 tidak bisa menjangkau postgres, svc-hr, keycloak (nama tidak terselesaikan, IP tanpa rute); svc-hr menolak SVID svc-order |
| S8 honeytoken | dari akses sampai penolakan pertama 2,0 detik (Wazuh 0,05 detik, CAEP 1,64 detik) |
| S9 Defense Impairment | heartbeat hilang lebih dari 15 detik, Wazuh 100140, svc-hr dikarantina, GET /documents 503 |
| S10 ledger dirusak | verifikasi gagal tepat di blok yang diubah, Wazuh 100150 |

Pemetaan ATT&CK diverifikasi terhadap basis data MITRE Wazuh 4.14.11 (`/var/ossec/var/db/mitre.db`, modifikasi terakhir 2023-05-04, setara ATT&CK v13): T1005, T1550.001, T1078, T1562.001, T1070, T1021, T1528, T1040, T1557, T1566, T1195.002, T1083 semuanya ada. Taktik *Defense Impairment* (TA0112) mengikuti proposal; di basis data Wazuh T1562.001 tercatat di Defense Evasion.

## Keputusan tambahan

| ID | Keputusan | Alasan |
| --- | --- | --- |
| K12 | SVID per workload di folder sendiri (`.secrets/svid/<nama>/`), tiap container hanya memasang miliknya; kunci tanda tangan dipasang per berkas | Versi awal memasang seluruh folder SVID ke setiap container: identitas SPIFFE tidak terpisah. Diperbaiki sebelum tes Fase 1 |
| K13 | Penyerang dan harness tes berbagi container 172.30.1.66; node Peta diberi label "Klien uji dan penyerang" | IP yang sama juga dipakai sebagai IP sumber Tono di S6 (IOC) |
| K14 | Alert Wazuh (`alerts.json`) dibaca Vector dan diteruskan ke Ruang Kendali sebagai event `wazuh_alert` | Tes dan Mode Juri dapat menunjukkan ID aturan yang menyala, termasuk 100120 (level 8, tidak dikirim ke SOAR) |
| K15 | `window.gapuraApi` di Ruang Kendali memakai sesi halaman sendiri | Otomasi bukti memanggil API dengan token dan kunci DPoP yang sama dengan UI |
| K16 | S11: registry lokal 127.0.0.1:5000, kunci cosign lokal, tanda tangan tanpa unggahan Rekor (`--tlog-upload=false`, verifikasi `--insecure-ignore-tlog`) | Demo harus jalan luring. Tes S11 memeriksa event yang dicatat `just pasang` |
| K17 | Pemeriksaan aksesibilitas: axe-core 4.14.1 disuntikkan ke setiap layar lewat Playwright | Pustaka disimpan lokal di `evidence/axe.min.js` |

## Pekerjaan berikutnya

1. Benchmark B1 penuh (`just bench`), lalu layar Kinerja.
2. S11 (`scripts/tandatangani.sh`, `scripts/s11.sh`).
3. `just bukti` dari kondisi bersih, axe-core, laporan.
4. Butir yang butuh pengguna: persetujuan desain D1, Windows Hello (SS-08), screenshot manual SS-03, SS-04, SS-05, SS-07, izin memasang CA demo di store CurrentUser.
