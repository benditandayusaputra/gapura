# Lampiran

## Lampiran A Cara mereproduksi

Prasyarat: Windows dengan Docker Desktop (backend WSL2, RAM WSL minimal 12 GB), Git, `just`, dan Python 3.10 atau lebih baru (hanya untuk screenshot). Toolchain Rust dan Node tidak dibutuhkan: semua build berjalan di container Debian trixie.

```
git clone https://github.com/benditandayusaputra/gapura.git
cd gapura
just bootstrap        # image Rust, CA internal, SVID, kunci, rahasia demo, sertifikat Wazuh
just up               # 17 container
just reset            # kondisi awal demo
just uji-ulang 3      # semua skenario, tiga putaran dari reset, JUnit ke bukti/tes/
just bench            # benchmark B1 (sekitar 40 menit)
just bukti            # lingkungan, screenshot, pcap, tes, manifest bertanda tangan
just verifikasi-bukti # verifikasi manifest dengan gapura-ledger dan OpenSSL 3.5
just laporan          # laporan DOCX dan PDF
```

Kode sumber ada di repositori publik [2]. Setiap perintah `just` punya padanan `docker compose` di `README.md`. Langkah deploy ke server dengan domain publik ada di `deploy/vps/README.md` (BAB 2.5). Rahasia demo dibuat ulang oleh `just bootstrap` di `.secrets/` dan `.env`; tidak ada kredensial di repositori.

## Lampiran B Daftar berkas bukti

Daftar lengkap beserta *hash* SHA-256 setiap berkas ada di `bukti/MANIFEST.sha256` (231 berkas, ditandatangani ML-DSA-65 di `bukti/MANIFEST.sig`). Ringkasan isinya:

| Folder | Isi |
| --- | --- |
| `bukti/ss/` | screenshot SS-01 sampai SS-31 dan screenshot Mode Juri per skenario (1920x1080) |
| `bukti/log/` | potongan log per skenario, `S8_timeline.json`, log event NDJSON, ringkasan pgAudit |
| `bukti/pcap/` | tangkapan handshake publik hibrida, klien klasik ditolak, hop internal |
| `bukti/bench/` | hasil mentah k6, statistik CPU dan RAM, metrik gateway, `summary.json` |
| `bukti/tes/` | JUnit XML setiap run skenario, ringkasan tiga putaran, hasil axe-core |
| `bukti/lingkungan/` | info perangkat, versi Docker dan WSL, daftar container, digest image, jaringan, port, commit Git |
| `bukti/kunci/` | kunci publik ML-DSA-65 ledger dan kunci publik cosign |
| `bukti/vps/` | deploy daring: JUnit semua putaran di VPS, ringkasan tiga putaran, log skenario, lingkungan server, konfigurasi Caddy |

Table: Tabel B.1 Isi folder bukti

## Lampiran C Hasil tes lengkap

Setiap berkas JUnit `bukti/tes/semua_*.xml` adalah satu putaran semua tes. Tiga putaran terakhir (04.47 sampai 04.53 WIB) semuanya tanpa kegagalan; putaran yang gagal karena *harness* S3 (BAB 5) juga tetap tersimpan.

| Berkas JUnit | Tes | Gagal | Galat | Durasi (detik) |
| --- | ---: | ---: | ---: | ---: |
| `semua_20261203_044120.xml` | 15 | 1 | 0 | 72,12 |
| `semua_20261203_044311.xml` | 15 | 0 | 0 | 80,06 |
| `semua_20261203_044508.xml` | 15 | 0 | 0 | 72,74 |
| `semua_20261203_044758.xml` | 15 | 0 | 0 | 75,35 |
| `semua_20261203_044950.xml` | 15 | 0 | 0 | 80,40 |
| `semua_20261203_045149.xml` | 15 | 0 | 0 | 77,87 |

Table: Tabel C.1 Putaran tes skenario

| Modul | Tes | Hasil | Durasi (detik) |
| --- | --- | --- | ---: |
| test_s1 | `test_s1_hybrid_only_on_api` | lulus | 2,41 |
| test_s1 | `test_s1_internal_hop_hybrid` | lulus | 1,62 |
| test_s2 | `test_s2_passkey_login_and_allow` | lulus | 1,64 |
| test_s3 | `test_s3_rpid_mismatch_rejected` | lulus | 1,42 |
| test_s4 | `test_s4_bola_denied_by_cedar` | lulus | 3,24 |
| test_s4 | `test_s4_rls_second_layer` | lulus | 0,02 |
| test_s4 | `test_s4_enumeration_alert` | lulus | 6,05 |
| test_s5 | `test_s5_token_theft` | lulus | 2,66 |
| test_s6 | `test_s6_bands_40_60_80` | lulus | 9,47 |
| test_s7 | `test_s7_z1_cannot_reach_internal` | lulus | 20,17 |
| test_s7 | `test_s7_mtls_peer_rejected` | lulus | 0,54 |
| test_s8 | `test_s8_honeytoken_to_revocation_under_60s` | lulus | 6,24 |
| test_s9 | `test_s9_heartbeat_loss_quarantine` | lulus | 18,52 |
| test_s10 | `test_s10_ledger_tamper_detected` | lulus | 3,23 |
| test_s11 | `test_s11_unsigned_image_refused` | lulus | 0,01 |

Table: Tabel C.2 Tes per skenario, putaran terakhir (`semua_20261203_045149.xml`)

Tes unit Rust (`just tes-rust`): 14 tes kebijakan Cedar dan skor risiko di gateway (termasuk validasi skema mode *strict*), 2 tes rantai ledger, dan 3 tes kesesuaian ML-DSA-65 dengan vektor NIST ACVP; semuanya lulus.

| Layar | Pelanggaran serius/kritis | Total temuan |
| --- | ---: | ---: |
| `konsol/` | 0 | 0 |
| `konsol/juri` | 0 | 0 |
| `konsol/keputusan` | 0 | 0 |
| `konsol/insiden` | 0 | 0 |
| `konsol/kinerja` | 0 | 0 |
| `konsol/ledger` | 0 | 0 |
| `konsol/sinyal` | 0 | 0 |
| `niaga/pesanan` | 0 | 0 |
| `niaga/pesanan/ORD-2026-00107` | 0 | 0 |

Table: Tabel C.3 Pemeriksaan aksesibilitas axe-core 4.14.1 (aturan WCAG 2.0 sampai 2.2 AA dan praktik terbaik)

## Lampiran D Versi komponen

Versi perangkat lunak ada di Tabel 2.2. Versi pustaka dikunci di `Cargo.lock` (Rust) dan `web/package-lock.json` (web). Digest image yang dipakai saat bukti diambil:

| Image | Digest |
| --- | --- |
| `gapura/rust:dev` | `sha256:589c747b7060f33e...` |
| `gapura/keycloak:26.8.2` | `sha256:178f750360c49653...` |
| `gapura/redteam:dev` | `sha256:9fc875be7b3966aa...` |
| `gapura/wazuh-manager:4.14.11` | `sha256:9ff938d3a3e38fb7...` |
| `gapura/postgres:18.7` | `sha256:d16b57ce26674ff7...` |
| `wazuh/wazuh-dashboard:4.14.11` | `sha256:af5d20412a212fe2...` |
| `wazuh/wazuh-indexer:4.14.11` | `sha256:d7ebaad728e96640...` |
| `timberio/vector:0.63.0-debian` | `sha256:66a72f7c2ba5e0a8...` |
| `grafana/k6:1.8.3` | `sha256:2cd9cd09e4119340...` |

Table: Tabel D.1 Digest image (lengkap di `bukti/lingkungan/image_digests.txt`)

## Lampiran E Log pilihan

Potongan `bukti/log/S1_tshark.txt` (tshark atas tiga pcap S1):

```
## S1_publik_hibrida.pcapng
Dec  2\, 2026 21:40:06.482239430 UTC,172.30.1.66,172.30.1.10,1,1495,4588,1216,
Dec  2\, 2026 21:40:06.482681839 UTC,172.30.1.10,172.30.1.66,2,1206,4588,1120,
## S1_klien_klasik_ditolak.pcapng
Dec  2\, 2026 21:40:24.962809542 UTC,172.30.1.66,172.30.1.10,1,319,29,32,
Dec  2\, 2026 21:40:24.962925749 UTC,172.30.1.10,172.30.1.66,,,,,40
## S1_hop_internal.pcapng
Dec  2\, 2026 21:40:45.377831352 UTC,172.30.3.10,172.30.3.11,1,1517,4588,1216,
Dec  2\, 2026 21:40:45.379495371 UTC,172.30.3.11,172.30.3.10,2,1212,4588,1120,
```

Potongan `bukti/log/S8_timeline.json` (total_s 1,002, target_s 60, mttd_s 0,048):

```
-0,001 dtk  04:53:02.511  svc-hr mencatat akses honeytoken
+0,000 dtk  04:53:02.512  Penyerang membuka honeytoken (gateway mengizinkan)
+0,048 dtk  04:53:02.560  Wazuh menyalakan aturan 100100 (level 15)
+0,783 dtk  04:53:03.295  SOAR menerima alert
+0,796 dtk  04:53:03.308  Gateway mencabut sesi (CAEP diterima)
+0,797 dtk  04:53:03.309  SOAR mengirim CAEP session-revoked
+0,811 dtk  04:53:03.323  Keycloak me-logout semua sesi Dimas
+0,831 dtk  04:53:03.343  Akun Dimas dikarantina
+0,976 dtk  04:53:03.488  Langkah respons dicatat ke ledger (blok #47, ML-DSA-65)
+1,002 dtk  04:53:03.514  Permintaan penyerang berikutnya DITOLAK 401
```
