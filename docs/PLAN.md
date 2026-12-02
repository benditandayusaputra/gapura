# Rencana Kerja Prototipe GAPURA

Jadwal mengikuti WIB. Setiap fase punya gerbang (G). Fase berikutnya hanya dimulai setelah gerbang lulus dan hasilnya tercatat di STATUS.md. Kalau satu tugas melewati batas waktu lebih dari 50%, berhenti, catat masalahnya, lalu pakai rencana cadangan atau urutan pemangkasan di PRD.md bagian 8.

## Fase 0. Fondasi dan uji risiko (3 Desember, sekitar 5 jam)

| ID | Tugas | Hasil |
| --- | --- | --- |
| T0.1 | Cek prasyarat: versi Docker Desktop dan WSL2, RAM WSL, port 443 dan 8443 bebas, Node, `just`, mkcert, Chrome | Laporan prasyarat di STATUS.md. Minta izin sebelum mengubah apa pun |
| T0.2 | Kerangka repo sesuai SPEC_TEKNIS.md bagian 1, `justfile`, `compose.yaml` dengan jaringan z1 sampai z5 | `just up` menyalakan container kosong yang sehat |
| T0.3 | PKI: mkcert (setelah izin) untuk `*.gapura.localhost`, `pki-tool` untuk CA internal dan SVID | Sertifikat di `.secrets/`, tidak masuk Git |
| T0.4 | Spike A: gateway "halo" TLS 1.3 dengan X25519MLKEM768, kebijakan grup per SNI | Bukti dari Chrome, `openssl s_client` (Debian trixie), dan tshark |
| T0.5 | Spike B: Keycloak 26 dengan *passkey* (Windows Hello) lewat gateway di `auth.gapura.localhost`, dan token terikat DPoP | Login berhasil, token berisi `cnf.jkt`, atau cadangan BFF dipilih |
| T0.6 | Spike C: cedar-policy di dalam proses dengan skema mode *strict*, ukur latensi evaluasi | Angka mikro-benchmark |
| T0.7 | Spike D: ML-DSA-65 tanda tangan dan verifikasi (aws-lc-rs atau `fips204`), uji dengan vektor uji | Pustaka terpilih dan alasannya |
| T0.8 | Spike E: Vector ke Wazuh (syslog TCP JSON), satu aturan kustom menyala, integrasi memanggil *stub webhook* | Alert sampai ke *stub* |
| T0.9 | Spike F: k6 menegosiasikan X25519MLKEM768 ke gateway dan membuat bukti DPoP ES256 per permintaan | Grup tercatat di event gateway, atau cadangan `bench-client` dipilih |
| T0.10 | Spike G: PostgreSQL 18 `ssl_groups = 'X25519MLKEM768'` dengan klien Rust | Grup tercatat, atau ditandai Should dan ditunda |

**Gerbang G0:** semua spike punya hasil (lulus atau cadangan dipilih), versi dipin, STATUS.md diperbarui, dan pengguna sudah melihat ringkasannya.

## Fase 1. Jalur akses (3 Desember malam sampai 4 Desember)

| ID | Tugas |
| --- | --- |
| T1.1 | Gateway lengkap: routing per host, JWT lokal + JWKS cache, DPoP lengkap dengan cache `jti`, Cedar, skor risiko v1, *step-up* RFC 9470, daftar sesi tercabut, emisi event asinkron, rincian latensi per tahap |
| T1.2 | Skema dan kebijakan Cedar di `policies/` beserta tes unit setiap kebijakan |
| T1.3 | svc-order, svc-customer, svc-hr dengan mTLS hibrida dan verifikasi SVID; data dummy PT Nusa Niaga (nama Indonesia, Rupiah, region JKT, YOG, SBY, MKS) |
| T1.4 | PostgreSQL: skema, seed, RLS, pgAudit, enkripsi kolom sensitif |
| T1.5 | Realm Keycloak `nusaniaga` sebagai kode (`realm-export`), pengguna dan peran demo |
| T1.6 | Aplikasi Nusa Niaga versi fungsional (belum dipoles): masuk *passkey*, pesanan, portal karyawan, *step-up* |
| T1.7 | `redteam` + `redteam-agent`, tes S1, S2, S4, S5 (dan S3 bila waktu cukup) dengan *virtual authenticator* |
| T1.8 | Rekam satu sesi lengkap S1 sampai S5 ke `recordings/` sebagai bahan desain Fase 3 |

**Gerbang G1:** tes S1, S2, S4, S5 lulus tiga kali berturut-turut dari `just reset`. Bukti handshake S1 tersimpan. Login Windows Hello asli berhasil minimal sekali.

## Fase 2. Deteksi, respons, dan integritas (4 sampai 5 Desember)

| ID | Tugas |
| --- | --- |
| T2.1 | Vector: sumber gateway, layanan, pgAudit, Keycloak; normalisasi; tiga tujuan (Wazuh, console-api, berkas NDJSON) |
| T2.2 | Wazuh: decoder, aturan 100100 sampai 100150, integrasi `custom-gapura`, batas memori indexer |
| T2.3 | SOAR: *playbook* `honeytoken`, `dpop-replay`, `high-risk`, `defense-impairment`; klien CAEP (SET ES256); Admin API Keycloak; watchdog heartbeat |
| T2.4 | Penerima CAEP di gateway dan karantina layanan |
| T2.5 | Ledger: penyimpanan, rantai *hash*, ML-DSA-65, CLI verifikasi, `just rusak-ledger` |
| T2.6 | Mesin risiko v2: UEBA ringan, daftar IOC, panel sinyal lewat API |
| T2.7 | Tes S6, S7, S8, S9, S10 (dan S11 bila waktu cukup) |
| T2.8 | Rekam sesi S6 sampai S10 |

**Gerbang G2:** S6, S8, S10 lulus tiga kali berturut-turut. S8 tercatat di bawah 60 detik dari akses *honeytoken* sampai penolakan pertama. Semua tes Fase 1 tetap lulus.

## Fase 3. Ruang Kendali dan simulasi (5 sampai 6 Desember)

| ID | Tugas |
| --- | --- |
| T3.1 | console-api: SSE, runner skenario, endpoint sinyal, rekam dan putar ulang, info lingkungan untuk bilah status |
| T3.2 | Fondasi web: token, font lokal, komponen dasar (bilah status, rel, panel, badge status, tabel padat, batang risiko) |
| T3.3 | Layar Peta dan Mode Juri dengan data rekaman nyata. Screenshot 1920x1080 untuk **gerbang D1** (persetujuan pengguna) |
| T3.4 | Layar Keputusan, Insiden, Ledger, Sinyal |
| T3.5 | Generator trafik dan layar Kinerja |
| T3.6 | Benchmark B1 lengkap (`just bench`) |
| T3.7 | Poles aplikasi Nusa Niaga sesuai DESAIN.md bagian 7 |
| T3.8 | `just lint-desain`, `just lint-teks`, axe-core, satu putaran kritik desain penuh (DESAIN.md bagian 12) |

**Gerbang G3:** daftar periksa DESAIN.md bagian 10 lulus untuk semua layar. Screenshot pengembangan tersimpan. Hasil benchmark tersimpan, dan semua tes skenario tetap lulus.

## Fase 4. Bukti dan laporan (6 Desember)

| ID | Tugas |
| --- | --- |
| T4.1 | `just bukti`: reset bersih, info lingkungan, semua skenario, screenshot otomatis, render keluaran terminal, pcap, benchmark, JUnit |
| T4.2 | Sesi screenshot manual bersama pengguna (daftar di LAPORAN.md bagian 4), termasuk uji luring dengan Wi-Fi dimatikan |
| T4.3 | Manifest SHA-256 seluruh bukti dan tanda tangan ML-DSA-65; `just verifikasi-bukti` |
| T4.4 | Tulis sumber laporan dari hasil nyata, lalu `just laporan` menghasilkan DOCX dan PDF |
| T4.5 | Periksa PDF halaman per halaman (render ke gambar), perbaiki, bangun ulang |

**Gerbang G4:** laporan lengkap tanpa placeholder, semua SS ada beserta keterangannya, `just verifikasi-bukti` lulus.

## Fase 5. Gladi demo (6 Desember malam)

| ID | Tugas |
| --- | --- |
| T5.1 | Naskah demo 3 menit (S1, S5, S8) dan bagian demo dalam presentasi 10 menit (S1, S4, S5, S8, S10) |
| T5.2 | Rekam video cadangan demo penuh (OBS) |
| T5.3 | Uji `just reset` di bawah 2 menit; daftar periksa H-1 dan hari H |
| T5.4 | Opsional dan hanya dengan izin: deploy versi ringan (mode rekaman, tanpa Wazuh) ke VPS dengan subdomain |

**Gerbang G5:** demo berjalan lancar dua kali berturut-turut dari kondisi bersih, dan video cadangan tersimpan.

## Daftar risiko dan cadangan

| Risiko | Tanda | Cadangan |
| --- | --- | --- |
| Keycloak tidak menerbitkan token terikat DPoP | Spike B gagal | Pola BFF: setelah login OIDC, gateway menerbitkan token akses 5 menit miliknya sendiri yang terikat DPoP (`cnf.jkt`), ditandatangani kunci gateway. Catat di laporan |
| WebAuthn gagal di `*.gapura.localhost` | Galat RP ID atau konteks aman | Pakai satu origin `https://gapura.localhost` dengan *routing* per path |
| Port 443 terpakai di Windows | `just up` gagal mengikat port | Pakai 8443 di semua URL |
| k6 tidak menegosiasikan grup hibrida | Event gateway menunjukkan X25519 | `bench-client` Rust; laporan menyebut alat yang dipakai |
| Wazuh terlalu berat | RAM WSL penuh atau indexer gagal | Batasi heap indexer 1 GB; bila tetap gagal, pakai mesin aturan bawaan console-api dan nyatakan di laporan |
| PostgreSQL hibrida gagal | Spike G gagal | Tetap TLS 1.3 klasik ke basis data, nyatakan sebagai keterbatasan |
| ML-DSA belum matang di pustaka pilihan | Spike D gagal | Pakai pustaka alternatif; uji vektor resmi wajib lulus |
| Waktu habis | Gerbang terlambat lebih dari setengah hari | Urutan pemangkasan di PRD.md bagian 8 |
| Proposal belum terkirim | Tanggal 4 Desember | Prototipe berhenti sementara sampai proposal terkirim |
