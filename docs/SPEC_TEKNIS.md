# Spesifikasi Teknis Prototipe GAPURA

Versi pasti setiap komponen dipilih di Fase 0 (versi stabil terbaru saat itu), dipin, lalu dicatat di STATUS.md. Angka dan nama di bawah adalah kontrak antarkomponen. Perubahan kontrak harus dicatat di STATUS.md beserta alasannya.

## 1. Struktur repo

```
05_Prototipe/
  CLAUDE.md  README.md  STATUS.md  justfile  compose.yaml  .env.example
  docs/                 spesifikasi (berkas ini dan lainnya)
  design/tokens.css     token desain
  crates/               workspace Rust
    gateway/            GAPURA Gateway (PEP)
    svc-order/  svc-customer/  svc-hr/
    soar/               SOAR mini + watchdog heartbeat
    ledger/             audit ledger (lib + server + CLI)
    console-api/        backend Ruang Kendali (SSE, runner skenario, rekaman)
    common/             skema event, risk, util TLS, SVID
    pki-tool/           pembuat CA internal dan SVID (rcgen)
    bench-client/       cadangan klien benchmark (bila k6 tidak memenuhi syarat)
  web/                  SvelteKit: Ruang Kendali + aplikasi Nusa Niaga
  policies/             skema dan kebijakan Cedar + tes kebijakan
  deploy/
    keycloak/           realm-export nusaniaga.json, tema login
    postgres/           init.sql (skema, seed, RLS), postgresql.conf
    vector/             vector.yaml
    wazuh/              ossec.conf tambahan, decoders, rules, integrations/custom-gapura
    sigma/              aturan Sigma rujukan (dipetakan ke aturan Wazuh)
    threatintel/        daftar IOC lokal (simulasi umpan MISP)
  redteam/              skrip penyerang Python + tes pytest per skenario
  trafficgen/           generator trafik persona
  bench/                skrip k6 dan hasil
  evidence/             skrip pengambilan bukti (Playwright, terminal render, pcap, env)
  laporan/              sumber Markdown, template reference.docx, hasil DOCX/PDF
  bukti/                keluaran bukti (screenshot, log, pcap, bench, tes, lingkungan, manifest)
  recordings/           rekaman sesi NDJSON
```

## 2. Topologi container

| Container | Image dasar | Jaringan | Port host | Peran |
| --- | --- | --- | --- | --- |
| gateway | debian:trixie-slim (binary Rust) | z1-internet, z2-ingress, z3-app, z5-sec | 127.0.0.1:443 (cadangan 8443) | PEP utama, terminasi TLS hibrida, proxy ke layanan, Keycloak, konsol |
| keycloak | quay.io/keycloak/keycloak 26.x | z5-sec | tidak ada (lewat gateway) | IdP, *passkey*, token |
| svc-order | debian:trixie-slim | z3-app, z4-data | tidak ada | API pesanan |
| svc-customer | debian:trixie-slim | z3-app, z4-data | tidak ada | API pelanggan dan ekspor |
| svc-hr | debian:trixie-slim | z3-app, z4-data | tidak ada | API dokumen SDM, berisi honeytoken |
| postgres | postgres:18 (trixie) | z4-data | tidak ada | data bisnis, RLS, pgAudit |
| vector | timberio/vector (debian) | z3-app, z5-sec | tidak ada | pengumpul dan normalisasi telemetri |
| wazuh-manager, wazuh-indexer, wazuh-dashboard | wazuh 4.x single-node | z5-sec | dashboard 127.0.0.1:8444 | SIEM |
| soar | debian:trixie-slim | z5-sec, z2-ingress | tidak ada | *playbook*, CAEP, watchdog heartbeat |
| ledger | debian:trixie-slim | z5-sec | tidak ada | *audit ledger* ML-DSA-65 (SQLite di volume) |
| console-api | debian:trixie-slim | z5-sec, z1-internet, z3-app | tidak ada (lewat gateway) | SSE, runner skenario, rekaman, sajian berkas statis UI |
| redteam | python:3.13-slim-trixie | z1-internet | tidak ada | penyerang dan tes skenario |
| trafficgen | debian:trixie-slim | z1-internet | tidak ada | trafik persona |
| bench | grafana/k6 | z1-internet | tidak ada | benchmark |
| pcap | debian:trixie-slim + tshark | `network_mode: service:gateway` | tidak ada | tangkap handshake untuk bukti |
| reporter | debian:trixie-slim + pandoc + LibreOffice | tidak ada jaringan | tidak ada | membangun laporan DOCX/PDF |

Catatan:

- `z2-ingress`, `z3-app`, `z4-data`, `z5-sec` dibuat `internal: true`. Hanya `z1-internet` yang punya akses ke host.
- Penyerang (`redteam`) hanya ada di `z1-internet`, jadi satu-satunya sasaran yang bisa dijangkaunya adalah gateway. Ini sengaja, untuk membuktikan segmentasi (S7).
- console-api terhubung ke `z1-internet` agar runner skenario bisa memanggil `redteam-agent` (endpoint HTTP kecil di container redteam yang menjalankan skrip skenario), dan ke `z3-app` khusus untuk endpoint kendali simulasi di layanan (S9). Jangan memasang Docker socket ke container mana pun.
- Container redteam memakai IP statis di `z1-internet` agar bisa dimasukkan ke daftar IOC lokal saat S6.
- Playwright untuk screenshot berjalan di Windows (Node di host) dengan Chrome asli (`channel: "chrome"`), supaya bukti berasal dari browser sungguhan.

## 3. Nama host dan TLS

| Host | Diteruskan gateway ke | Keterangan |
| --- | --- | --- |
| `konsol.gapura.localhost` | console-api | Ruang Kendali (wajib login peran `soc-analyst`) |
| `niaga.gapura.localhost` | console-api (berkas statis aplikasi Nusa Niaga) | Portal pelanggan dan karyawan |
| `api.gapura.localhost` | svc-order, svc-customer, svc-hr sesuai path | API bisnis, dilindungi penuh |
| `auth.gapura.localhost` | keycloak | Login dan *passkey* |
| `phish.localhost` | console-api (halaman tiruan, khusus S3) | Halaman phishing tiruan merek fiktif, diberi pita "SIMULASI PHISHING" |

- Chrome dan Edge otomatis mengarahkan `*.localhost` ke 127.0.0.1. Container di `z1-internet` memakai alias jaringan gateway untuk nama yang sama.
- Sertifikat sisi browser: CA lokal mkcert (perlu izin pengguna untuk `mkcert -install`; bisa dicabut setelah lomba dengan `mkcert -uninstall`). Sertifikat daun ECDSA P-256 untuk `*.gapura.localhost`.
- Sertifikat internal: "GAPURA Internal CA" dibuat `pki-tool` saat bootstrap. Setiap layanan mendapat SVID X.509 dengan URI SAN `spiffe://nusaniaga.local/<nama-layanan>`, masa berlaku 1 jam, diperbarui otomatis oleh layanan dari berkas yang diputar `pki-tool` (cukup simulasi rotasi, catat di STATUS.md).
- Grup TLS: `api.gapura.localhost` dan semua jalur internal hanya menerima `X25519MLKEM768`, tanpa cadangan klasik. `niaga`, `konsol`, dan `auth` menerima `X25519MLKEM768` lalu `X25519` sebagai cadangan kompatibilitas browser, dan setiap koneksi yang jatuh ke X25519 memicu event peringatan. Karena SNI menentukan kebijakan grup, gateway memakai resolver konfigurasi TLS per host.
- Tanda tangan sertifikat TLS di prototipe masih ECDSA. PKI ganda ML-DSA-65 adalah peta jalan produksi dan dinyatakan begitu di laporan. ML-DSA-65 dipakai nyata di ledger dan manifest bukti.
- Gateway mencatat grup yang dinegosiasikan untuk setiap koneksi lewat API rustls, lalu memasukkannya ke setiap event.

## 4. GAPURA Gateway

Rust, axum + hyper + tokio + rustls (penyedia aws-lc-rs) + cedar-policy. Rujukan konfigurasi TLS: `../03_Dokumentasi_Teknis/konfigurasi/gateway/tls_config.rs`.

Urutan pemeriksaan per permintaan ke `api.gapura.localhost`:

1. Terminasi TLS, catat grup dan versi.
2. *Rate limit* per sesi dan per IP.
3. Verifikasi JWT lokal (algoritma dipin, `iss`, `aud`, `exp`, JWKS di-cache dan diperbarui berkala).
4. Cek daftar sesi tercabut (diisi CAEP). Bila tercabut: 401 `invalid_token` dengan deskripsi "sesi dicabut".
5. Verifikasi bukti DPoP: tanda tangan, `typ=dpop+jwt`, `htm`, `htu`, `iat` (jendela 60 detik), `jti` unik (cache 5 menit), `ath` sama dengan hash token, *thumbprint* kunci sama dengan `cnf.jkt` di token.
6. Hitung skor risiko (bagian 7).
7. Bentuk permintaan Cedar (principal, action, resource, context) lalu evaluasi.
8. Bila R 40-59 dan aksi termasuk sensitif tanpa *step-up* segar (5 menit): 401 dengan `WWW-Authenticate: Bearer error="insufficient_user_authentication", acr_values="gapura:passkey-stepup"`.
9. Teruskan ke layanan lewat mTLS hibrida, sertakan header identitas yang ditandatangani gateway (`x-gapura-principal`, `x-gapura-session`).
10. Kirim event keputusan secara asinkron (tidak menambah latensi).

Endpoint internal (hanya di `z5-sec`):

- `POST /ssf/v1/events`: menerima SET (RFC 8417) bertanda tangan ES256 dari SOAR. Tipe event yang didukung: `https://schemas.openid.net/secevent/caep/event-type/session-revoked`. Subjek dalam format `iss_sub`. Gateway memverifikasi tanda tangan, `aud`, dan `iat`, lalu mencabut semua sesi subjek tersebut.
- `GET /internal/metrics`: metrik Prometheus (latensi per tahap, jumlah keputusan, grup TLS).
- `POST /internal/profile`: mengganti profil benchmark (`baseline` atau `gapura`). Hanya aktif bila `GAPURA_BENCH=1`.

Profil benchmark:

- `baseline`: TLS 1.3 dengan grup X25519 saja, tanpa JWT, DPoP, Cedar, skor risiko, dan event. Hanya meneruskan ke svc-order.
- `gapura`: semua kontrol aktif dengan grup X25519MLKEM768.

## 5. Identitas (Keycloak)

- Realm `nusaniaga`. Klien publik `niaga-web` (PKCE wajib) dan `konsol-web`. Klien rahasia `soar` untuk Admin API.
- Kebijakan WebAuthn *passwordless*: `userVerification=required`, RP ID `gapura.localhost`. Login dengan *passkey* sebagai cara utama.
- Token akses 5 menit, *refresh token* dirotasi, sesi SSO karyawan 8 jam.
- DPoP: aktifkan dukungan DPoP Keycloak bila tersedia di versi terpasang sehingga token berisi `cnf.jkt` (spike B). Bila tidak memenuhi, pakai cadangan BFF di PLAN.md.
- Peran: `customer`, `cs-agent`, `hr-staff`, `data-analyst`, `approver`, `soc-analyst`.
- Pengguna demo (semua fiktif):

| Nama | Peran | Region | Catatan |
| --- | --- | --- | --- |
| Sari Wulandari | customer | JKT | korban di S5 |
| Budi Santoso | customer | SBY | pemilik order yang diincar di S4 |
| Rina Lestari | cs-agent | YOG | akses data pelanggan region YOG |
| Dimas Pratama | hr-staff | JKT | akunnya "dibobol" di S8 |
| Tono Hartanto | data-analyst | JKT | pemohon ekspor |
| Maya Kusuma | approver | JKT | penyetuju orang kedua |
| Anggit Prasetyo | soc-analyst | JKT | operator Ruang Kendali |

Setiap pengguna mendaftarkan *passkey* sendiri saat demo pertama (Windows Hello). Untuk tes otomatis, pakai *virtual authenticator* WebAuthn di Playwright/CDP agar tes tidak butuh interaksi manusia. Laporan harus menyebut dengan jelas mana yang memakai Windows Hello asli dan mana yang memakai *virtual authenticator*.

## 6. Layanan dan data

- svc-order: `GET /orders` (milik sendiri), `GET /orders/{id}`, `POST /orders`. 40 order dummy dengan produk dan nominal Rupiah yang masuk akal.
- svc-customer: `GET /customers?region=`, `GET /customers/{id}`, `POST /customers/export` (butuh `approval` dari orang kedua lewat `POST /approvals`). 500 pelanggan dummy di empat region (JKT, YOG, SBY, MKS). Kolom sensitif (NIK fiktif, nomor telepon) dienkripsi per kolom dan ditampilkan termask.
- svc-hr: `GET /documents`, `GET /documents/{id}`. Berisi dokumen SDM dummy dan satu *honeytoken*: "Rekap Gaji Direksi 2026.xlsx" (ID tetap, tidak dipakai proses bisnis apa pun).
- Kendali simulasi tiap layanan berjalan di port terpisah yang hanya menerima SVID milik console-api: `POST /sim/heartbeat/pause` dipakai S9 untuk mensimulasikan penyerang yang sudah menguasai host dan mematikan agen telemetri. Setiap pemanggilan endpoint ini dicatat dengan `simulated: true`.
- Layanan memverifikasi SVID gateway (mTLS) dan tanda tangan header identitas. Layanan menolak koneksi dari identitas lain (bukti mikrosegmentasi di S7).
- PostgreSQL 18: `ssl = on`, `ssl_min_protocol_version = TLSv1.3`, `ssl_groups = 'X25519MLKEM768'` (spike G). RLS: setiap query order dijalankan dengan `SET app.principal_id`, dan kebijakan RLS hanya mengembalikan baris milik principal tersebut. pgAudit mencatat akses tabel sensitif.

## 7. Mesin skor risiko

Setiap sinyal bernilai 0-100 (makin tinggi makin berisiko). Nilai awal di bawah ini boleh dikalibrasi di Fase 2, tetapi setiap perubahan dicatat di STATUS.md dan ditampilkan di UI.

| Sinyal | Sumber di prototipe | Aturan awal |
| --- | --- | --- |
| S_identitas | token dan riwayat sesi | AAL3: 0, *passkey* AAL2: 10, lainnya: 50. +30 bila kunci DPoP baru untuk pengguna ini. +40 bila dalam 10 menit token yang sama dicoba dengan kunci lain. Maksimum 100 |
| S_perangkat | panel Sinyal (simulasi MDM) | terkelola dan patuh: 0; terkelola tapi tidak patuh: 60; tidak terkelola: 80. Pelanggan: dasar 20 |
| S_perilaku | UEBA ringan di gateway | +15 per penolakan BOLA dalam 5 menit; +40 bila lebih dari 100 permintaan per menit; +20 bila mengakses jenis sumber daya yang belum pernah diakses. Meluruh 10 poin per menit |
| S_ancaman | daftar IOC lokal (simulasi MISP) | IP sumber ada di daftar IOC: 90; selain itu: 0 |

R dihitung ulang pada setiap permintaan dan disimpan per sesi. Event keputusan memuat keempat komponen dan bobotnya agar UI bisa menampilkan rinciannya.

Contoh eskalasi untuk S6 (angka ilustrasi, hasil sebenarnya dari event):

| Kondisi | I | P | B | A | R | Keputusan |
| --- | --- | --- | --- | --- | --- | --- |
| Login normal dari perangkat terkelola | 10 | 0 | 0 | 0 | 3 | diizinkan |
| Perangkat ditandai tidak terkelola | 10 | 80 | 0 | 0 | 23 | diizinkan |
| IP masuk daftar IOC | 10 | 80 | 0 | 90 | 41 | *step-up* |
| Kunci DPoP baru dan enumerasi | 40 | 80 | 60 | 90 | 65 | baca-saja |
| Token dicoba dari kunci lain | 100 | 80 | 60 | 90 | 83 | ditolak, CAEP |

## 8. Kebijakan Cedar

Mulai dari `../03_Dokumentasi_Teknis/konfigurasi/kebijakan/gapura.cedar` dan skemanya, lalu perluas di `policies/`:

- Entitas tambahan: `Document` (atribut `sensitivity`, `is_honeytoken`), aksi `document:read`, `document:list`, `order:create`.
- Ambang risiko sebagai kebijakan `forbid`:
  - `deny-high-risk`: tolak semua bila `risk_score >= 80`.
  - `read-only-band`: tolak aksi tulis dan ekspor (`order:create`, `customer:export`) bila `risk_score >= 60`.
  - `step-up-band`: tolak aksi sensitif bila `risk_score >= 40` dan `!context.step_up_fresh`. Gateway mengubah penolakan oleh kebijakan ini menjadi tantangan *step-up*.
- `customer-own-orders` dilonggarkan agar `order:read` tetap boleh di pita 60-79 (baca-saja), sesuai ambang di proposal.
- Honeytoken tidak diblokir oleh Cedar untuk staf HR. Tujuannya menjebak: akses diizinkan, lalu dideteksi.
- Tes kebijakan wajib: unit test Rust untuk setiap kebijakan, dan validasi skema mode *strict* di CI lokal.
- Catat di STATUS.md bahwa kebijakan prototipe adalah versi perluasan dari Lampiran B proposal.

## 9. Skema event

Semua komponen mengirim JSON satu baris (NDJSON) bergaya OCSF:

```json
{
  "time": "2026-12-05T14:21:07.412+07:00",
  "class": "authorization",
  "activity": "decide",
  "severity": "info",
  "source": "gateway",
  "trace_id": "b1f4...",
  "scenario": "S4",
  "actor": {"principal": "Customer::\"sari\"", "session": "s_9c2e", "ip": "172.20.0.9", "dpop_jkt": "x7Q..."},
  "resource": {"type": "Order", "id": "ORD-2026-00117", "owner": "Customer::\"budi\""},
  "action": "order:read",
  "decision": "deny",
  "policy": ["customer-own-orders (tidak cocok)"],
  "risk": {"r": 18, "identity": 10, "device": 20, "behavior": 15, "threat": 0, "weights": [0.30, 0.25, 0.25, 0.20]},
  "tls": {"version": "TLSv1.3", "group": "X25519MLKEM768"},
  "latency_us": {"tls": 0, "jwt": 41, "dpop": 96, "risk": 12, "cedar": 38, "upstream": 2140, "total": 2390},
  "attack": {"mitre": "T1550.001", "owasp_api": "API1:2023"},
  "simulated": false
}
```

Kelas event: `authentication`, `authorization`, `detection`, `response`, `ledger`, `heartbeat`, `tls`, `system`. Field `scenario` diisi runner skenario lewat header `x-gapura-scenario` agar setiap event bisa dikaitkan ke skenario di laporan.

## 10. Telemetri, deteksi, respons

- Gateway dan layanan mengirim event ke Vector lewat HTTP (mTLS internal). Vector juga membaca log pgAudit PostgreSQL dan log Keycloak.
- Vector menulis ke tiga tujuan: Wazuh manager (TCP syslog dengan isi JSON), console-api (HTTP), dan berkas NDJSON harian di volume `events` (sumber laporan). Buffer disk Vector menggantikan Kafka di prototipe.
- Wazuh: decoder JSON dan aturan kustom di `deploy/wazuh/rules/gapura_rules.xml`. Aturan minimal:

| ID aturan | Kondisi | Level | Pemetaan |
| --- | --- | --- | --- |
| 100100 | akses dokumen `is_honeytoken=true` | 15 | T1005, TA0009 Collection |
| 100110 | bukti DPoP gagal atau `jti` dipakai ulang | 10 | T1550.001 |
| 100120 | 3 penolakan BOLA dari sesi sama dalam 5 menit | 8 | OWASP API1:2023 |
| 100130 | keputusan `deny` karena R ≥ 80 | 12 | T1078 |
| 100140 | heartbeat layanan hilang lebih dari 15 detik | 15 | T1562.001, Defense Impairment |
| 100150 | verifikasi ledger gagal | 15 | T1070 |

Verifikasi ulang ID teknik ATT&CK ke versi ATT&CK terbaru saat implementasi dan catat versinya.

- Integrasi Wazuh: blok `<integration>` bernama `custom-gapura` dengan `hook_url` ke `http://soar:8080/wazuh`, `level` minimal 10, `alert_format` json.
- Aturan Sigma rujukan disimpan di `deploy/sigma/` (mulai dari `../03_Dokumentasi_Teknis/konfigurasi/deteksi/honeytoken-hr-payroll.yml`) dengan catatan pemetaan ke ID aturan Wazuh.
- SOAR (Rust) menerima alert, memilih *playbook*, lalu menjalankan langkah sambil mencatat stempel waktu:
  - `honeytoken`: kirim CAEP `session-revoked` ke gateway, logout semua sesi pengguna di Keycloak, tandai pengguna "karantina", catat ke ledger.
  - `defense-impairment`: nonaktifkan akun pada layanan terkait, karantina principal di gateway, catat ke ledger, naikkan insiden ke kritis.
  - `dpop-replay` dan `high-risk`: CAEP untuk sesi terkait, catat ke ledger.
- Watchdog heartbeat di SOAR: setiap layanan mengirim heartbeat setiap 5 detik. Bila hilang lebih dari 15 detik, SOAR mengirim event `heartbeat_missing` ke Wazuh.

## 11. Audit ledger

- Penyimpanan SQLite di volume `ledger-data`. Tabel `blocks(seq, ts, prev_hash, payload_hash, payload, signature)`.
- `payload_hash = SHA-256(payload)`, `block_hash = SHA-256(seq || ts || prev_hash || payload_hash)`. Tanda tangan ML-DSA-65 atas `block_hash`.
- Pustaka ML-DSA dipilih di spike D (aws-lc-rs fitur ML-DSA atau crate `fips204`) dan diuji dengan vektor uji resmi bila tersedia.
- Kunci publik diekspor ke `bukti/kunci/ledger_mldsa65.pub`.
- CLI: `gapura-ledger verify` (mengembalikan nomor blok pertama yang rusak), `gapura-ledger sign-manifest`, `gapura-ledger verify-manifest`.
- `just rusak-ledger` mengubah satu kolom payload langsung di SQLite untuk demo S10.

## 12. Ruang Kendali (console-api dan web)

- console-api (Rust, axum): `GET /api/stream` (SSE event langsung atau rekaman), `GET /api/events?scenario=`, `POST /api/scenarios/{id}/run`, `GET /api/scenarios/{id}/status`, `POST /api/signals` (panel Sinyal: postur perangkat, IOC), `GET /api/bench`, `GET /api/ledger/verify`, `POST /api/recordings`, `POST /api/replay`, `GET /api/env` (info lingkungan untuk bilah status).
- Ruang Kendali sendiri dilindungi gateway dan hanya untuk peran `soc-analyst`. Ini menunjukkan bahwa konsol keamanan pun tunduk pada Zero Trust.
- Web: SvelteKit 2 + Svelte 5 + TypeScript + Tailwind 4 yang dipetakan ke `design/tokens.css`, dibangun statis (`adapter-static`). Grafik dibuat sendiri dengan SVG + d3-scale dan d3-shape. Jangan memakai pustaka grafik dengan gaya bawaan.
- Font IBM Plex Sans dan IBM Plex Mono disimpan lokal (`web/static/fonts`). Satu set ikon (Lucide atau Phosphor, pilih satu), stroke 1,5 px, disajikan lokal.

## 13. Simulasi

- Generator trafik: persona pelanggan (lihat dan buat order), agen CS (lihat pelanggan region sendiri), staf HR (lihat dokumen), analis data (minta ekspor). Laju bawaan 5 permintaan per detik agar peta terlihat hidup tanpa membanjiri. Bisa diatur dan dijeda dari Ruang Kendali. Persona trafik memakai *virtual authenticator* dan kunci DPoP sendiri, sehingga ikut melewati semua kontrol.
- Mode rekaman: console-api merekam aliran event ke `recordings/<tanggal>_<label>.ndjson`. Putar ulang mengikuti selisih waktu asli. UI menampilkan pita "REKAMAN, direkam <tanggal> <jam> WIB" selama pemutaran.

## 14. Benchmark

- Alat utama k6 (disebut di proposal). Spike F memastikan klien k6 menegosiasikan X25519MLKEM768 (cek grup di event gateway) dan mampu membuat bukti DPoP ES256 per permintaan. Bila salah satu tidak terpenuhi, pakai `bench-client` (Rust, reqwest + rustls aws-lc-rs) dan catat alasannya.
- Beban: laju tetap 500 permintaan per detik (beban puncak studi kasus), pemanasan 30 detik, durasi 120 detik, tiga kali per profil.
- Dua pola koneksi: koneksi dipakai ulang (kondisi normal) dan koneksi baru per permintaan (menonjolkan biaya *handshake*).
- Ukur p50, p95, p99, *throughput*, tingkat galat, CPU dan RAM container gateway. Simpan JSON mentah di `bukti/bench/`.
- Ukuran *handshake*: tangkap pcap untuk profil `baseline` dan `gapura`, ukur ukuran ClientHello dan ServerHello dengan tshark, lalu bandingkan dengan angka 2.272 byte di proposal.
- Hasil dilaporkan apa adanya, beserta spesifikasi laptop dan catatan bahwa semua komponen berbagi satu mesin.

## 15. Perintah `just`

| Perintah | Fungsi |
| --- | --- |
| `just bootstrap` | buat CA, SVID, rahasia, kunci ledger, realm Keycloak |
| `just up` / `just down` | nyalakan atau matikan stack |
| `just demo` | `up` + seed + cek kesehatan + buka Ruang Kendali |
| `just reset` | kembali ke kondisi awal demo (target < 2 menit) |
| `just uji <ID>` / `just uji-semua` | jalankan tes skenario (pytest) dan simpan JUnit |
| `just bench` | jalankan benchmark lengkap |
| `just rekam <label>` / `just putar <berkas>` | rekam atau putar ulang sesi |
| `just rusak-ledger` | demo perusakan ledger (S10) |
| `just bukti` | pengambilan bukti otomatis lengkap (lihat LAPORAN.md) |
| `just laporan` | bangun DOCX dan PDF laporan |
| `just verifikasi-bukti` | verifikasi manifest dan tanda tangan ML-DSA-65 |
| `just pasang <image>` | verifikasi cosign lalu ganti container layanan (S11) |
| `just lint-desain` | cari nilai hex mentah dan kelas warna bawaan Tailwind di `web/src` |
| `just lint-teks` | cari kata terlarang (DESAIN.md bagian 9) dan karakter em dash di UI, dokumen, dan laporan |

Setiap perintah juga ditulis padanannya dalam `docker compose` di README prototipe, untuk berjaga-jaga bila `just` tidak tersedia.
