# BAB 5 Hasil Skenario

Semua skenario dijalankan dua cara pada 3 Desember 2026: (1) lewat tombol Jalankan di Mode Juri oleh otomasi bukti (screenshot di bab ini), dan (2) sebagai tiga putaran tes otomatis berturut-turut, masing-masing dari `just reset`. Putaran pertama yang dimulai pukul 04.41 WIB gagal satu tes (S3) karena *race* di *harness*: tes memeriksa pita halaman sebelum SPA selesai dimuat. Kondisi yang diuji tidak diubah; tes diberi penantian elemen (commit `98e8865`), lalu tiga putaran diulang pukul 04.47 sampai 04.53 WIB dan semuanya lulus (15 tes per putaran, 45 dari 45). Kedua ringkasan putaran tersimpan di `bukti/tes/`.

| Skenario | Tes | Putaran 1 | Putaran 2 | Putaran 3 | Lewat Mode Juri |
| --- | --- | --- | --- | --- | --- |
| S1 | 2 | lulus | lulus | lulus | lulus (5,16 dtk) |
| S2 | 1 | lulus | lulus | lulus | lulus (7,35 dtk) |
| S3 | 1 | lulus | lulus | lulus | lulus (4,79 dtk) |
| S4 | 3 | lulus | lulus | lulus | lulus (15,95 dtk) |
| S5 | 1 | lulus | lulus | lulus | lulus (11,85 dtk) |
| S6 | 1 | lulus | lulus | lulus | lulus (13,91 dtk) |
| S7 | 2 | lulus | lulus | lulus | lulus (26,36 dtk) |
| S8 | 1 | lulus | lulus | lulus | lulus (9,48 dtk) |
| S9 | 1 | lulus | lulus | lulus | lulus (26,72 dtk) |
| S10 | 1 | lulus | lulus | lulus | lulus (16,66 dtk) |
| S11 | 1 | lulus | lulus | lulus | dijalankan dari `just pasang` |

Table: Tabel 5.1 Ringkasan hasil tes (putaran 04.47 sampai 04.53 WIB)

## 5.1 S1 Kanal hibrida pascakuantum

**Klaim yang diuji.** 100% kanal hibrida pascakuantum (P7); klien yang hanya mendukung kriptografi klasik ditolak di jalur API.

**Langkah.** `openssl s_client` (OpenSSL 3.5.9) dari zona Z1 ke `api.gapura.localhost` dengan grup X25519MLKEM768, lalu dengan X25519 saja, lalu X25519 ke host browser `niaga.gapura.localhost`. Permintaan API Sari memeriksa hop internal gateway ke svc-order. tshark menangkap ketiga *handshake*.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| klien hibrida mendapat X25519MLKEM768 | `Negotiated TLS1.3 group: X25519MLKEM768`, `Verification: OK` |
| klien klasik ditolak di `api` | *alert handshake failure* (40); gateway mencatat `NoKxGroupsInCommon` |
| host browser menerima cadangan klasik dengan peringatan | TLS 1.3 dengan X25519; event `tls` severity medium "koneksi jatuh ke grup klasik" |
| hop internal hibrida | event `internal_hop` svc-order: X25519MLKEM768 TLSv1.3; pcap: key share klien 1.216 byte, server 1.120 byte |

Table: Tabel 5.2 S1, diharapkan dan terjadi

![Gambar 5.1 openssl s_client: X25519MLKEM768 dinegosiasikan di api.gapura.localhost, klien klasik ditolak dengan alert handshake failure](bukti/ss/SS-06_openssl_s_client.png){width=15.5cm}

Gambar 5.1 dirender dari `bukti/log/S1_openssl.txt`. Baris `Negotiated TLS1.3 group: X25519MLKEM768` membuktikan pertukaran kunci hibrida. Percobaan kedua dengan `-groups X25519` berakhir dengan `SSL alert number 40`: gateway tidak menawarkan grup klasik untuk jalur API.

![Gambar 5.2 tshark: key_share X25519MLKEM768 (0x11EC) pada ClientHello dan ServerHello, publik dan hop internal](bukti/ss/SS-07b_tshark_keyshare.png){width=15.5cm}

Gambar 5.2 menunjukkan grup 4588 (0x11EC, X25519MLKEM768) di tiga tangkapan: koneksi publik dari Z1, dan hop internal gateway (172.30.3.10) ke svc-order (172.30.3.11). Klien klasik hanya mengirim ClientHello 319 byte dan dijawab *alert* 40.

**Pemetaan.** T1040 Network Sniffing (*harvest now, decrypt later*). **Status: lulus.**

## 5.2 S2 Login passkey dan akses sah

**Klaim yang diuji.** Verifikasi eksplisit setiap permintaan: *passkey*, token terikat DPoP, Cedar, skor risiko.

**Langkah.** Sari masuk dengan *passkey*, aplikasi meminta token dengan bukti DPoP, lalu membuka Pesanan saya.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| token berisi `cnf.jkt` milik kunci perangkat | `cnf.jkt` sama dengan *thumbprint* kunci DPoP pemohon |
| keputusan `allow` oleh `customer-own-orders` | `allow`, kebijakan `customer-own-orders`, HTTP 200, hanya pesanan milik Sari |
| R < 40 dengan empat komponen | R = 22 (I 40, P 20, B 20, A 0) |
| rincian latensi per tahap | JWT 0,12 ms, DPoP 0,10 ms, PIP 0,01 ms, risiko 0,01 ms, Cedar 0,28 ms, *upstream* 2,45 ms, total 3,00 ms (`bukti/log/S2_decision.json`, putaran terakhir) |

Table: Tabel 5.3 S2, diharapkan dan terjadi

![Gambar 5.3 Nusa Niaga, Pesanan saya: daftar pesanan Sari dan panel info keamanan koneksi (X25519MLKEM768, token terikat kunci perangkat)](bukti/ss/SS-09_niaga_pesanan_saya.png){width=15.5cm}

![Gambar 5.4 Keputusan Akses, baris S2 dibuka: DIIZINKAN, rincian skor risiko, kebijakan, grup TLS, dan air terjun latensi per tahap](bukti/ss/SS-10_keputusan_S2_rinci.png){width=15.5cm}

Gambar 5.3 diambil dari Chrome di Windows setelah login *passkey*. Panel kanan bawah membaca grup TLS dari header respons gateway dan membandingkan `cnf.jkt` token dengan kunci WebCrypto yang tidak dapat diekspor. Gambar 5.4 (diambil saat run lewat Mode Juri, sehingga angkanya sedikit berbeda dari tabel) menunjukkan satu keputusan lengkap: komponen I bernilai 40 karena tes S1 sebelumnya sudah memakai kunci DPoP lain untuk Sari, sehingga aturan "kunci DPoP baru" menambah 30 poin; R tetap jauh di bawah 40.

**Status: lulus.**

## 5.3 S3 Phishing AiTM gagal

**Klaim yang diuji.** *Passkey* tidak bisa dipancing situs tiruan.

**Langkah.** Halaman tiruan di `https://phish.localhost` (pita SIMULASI PHISHING) memanggil WebAuthn dengan `rpId: "gapura.localhost"` saat Sari menekan Masuk dengan passkey.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| browser menolak dengan `SecurityError` | `SecurityError`: "The relying party ID is not a registrable domain suffix of, nor equal to the current domain" |
| tidak ada asersi yang dibuat | signCount *passkey* Sari sebelum dan sesudah sama (`bukti/log/S3_phishing.txt`) |

Table: Tabel 5.4 S3, diharapkan dan terjadi

![Gambar 5.5 Halaman phishing tiruan: pita SIMULASI PHISHING dan galat SecurityError dari Chrome](bukti/ss/SS-11_phishing_securityerror.png){width=15.5cm}

Gambar 5.5 diambil dari Chrome asli dengan *passkey* Sari tersedia di *authenticator*. Chrome bahkan mencoba memeriksa `.well-known/webauthn` milik RP ID yang diklaim, lalu tetap menolak. Tidak ada kata sandi yang bisa dicuri karena alur masuk GAPURA tidak memakai kata sandi.

**Pemetaan.** T1557 Adversary-in-the-Middle, T1566 Phishing. **Status: lulus.**

## 5.4 S4 BOLA: membaca order orang lain

**Klaim yang diuji.** Otorisasi per objek oleh Cedar, RLS sebagai lapis kedua.

**Langkah.** Dengan sesi sah, Sari meminta `ORD-2026-00107` milik Budi, lalu tiga ID lain. Kueri langsung di PostgreSQL sebagai peran aplikasi dengan `app.principal_id = sari`.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| empat permintaan ditolak 403 walau token dan DPoP sah | ORD-2026-00107, 00108 (Budi), 00113, 00120 (pelanggan lain): semuanya 403, kebijakan `customer-own-orders (tidak cocok)` |
| S_perilaku naik | B naik 19, 34, 49, 63 (+15 per penolakan BOLA); R 22, 26, 29, 33 |
| Wazuh 100120 menyala | aturan 100120 level 8 (3 penolakan BOLA dari sesi sama dalam 5 menit) |
| RLS mengembalikan 0 baris | peran `svc_order`, `app.principal_id=sari`: pesanan Budi 0 baris, pesanan Sari 1 baris |

Table: Tabel 5.5 S4, diharapkan dan terjadi

![Gambar 5.6 Nusa Niaga: pesan "Anda tidak punya akses ke pesanan ini." saat Sari membuka pesanan Budi](bukti/ss/SS-12_niaga_akses_ditolak.png){width=15.5cm}

![Gambar 5.7 Mode Juri S4 selesai: empat penolakan, kebijakan tidak cocok, RLS 0 baris, aturan Wazuh 100120](bukti/ss/SS-13_juri_S4.png){width=15.5cm}

Gambar 5.7 menunjukkan langkah S4 dari event nyata. Tokennya sah, tetapi pemilik setiap pesanan bukan Sari, sehingga kebijakan kepemilikan tidak cocok. Baris RLS berasal dari svc-order yang menjalankan kueri sebagai peran aplikasi: basis data tetap hanya memberi data milik Sari walaupun gateway terlewati.

```
peran basis data: svc_order
SET LOCAL app.principal_id = $principal; SELECT count(*) FROM orders WHERE id = $order
app.principal_id=sari, order ORD-2026-00107 (milik Budi): 0 baris
app.principal_id=sari, order ORD-2026-00101 (milik Sari): 1 baris
```

**Pemetaan.** OWASP API1:2023 Broken Object Level Authorization. **Status: lulus.**

## 5.5 S5 Token dicuri dan dipakai ulang

**Klaim yang diuji.** Token curian tidak berguna tanpa kunci perangkat; percobaan pemakaian ulang memicu respons.

**Langkah.** Sari aktif dengan kunci K1. *Malware* mengambil token (tanpa K1). Penyerang memakai token dengan kuncinya sendiri (K2), tanpa bukti DPoP, dan memutar ulang permintaan Sari yang tersadap.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| tiga percobaan ditolak 401 dengan alasan berbeda | `dpop_key_mismatch`, `dpop_missing`, `dpop_replay` (`bukti/log/S5_attempts.txt`) |
| Wazuh 100110, SOAR `dpop-replay` | aturan 100110 level 10, *playbook* `dpop-replay` |
| sesi Sari dicabut lewat CAEP | SET `session-revoked` ES256 diterima gateway; permintaan Sari berikutnya 401 `session_revoked`; Keycloak me-*logout* Sari |

Table: Tabel 5.6 S5, diharapkan dan terjadi

![Gambar 5.8 Mode Juri S5: tiga alasan penolakan berbeda, alert Wazuh 100110, CAEP, dan sesi Sari dicabut](bukti/ss/SS-14_juri_S5.png){width=15.5cm}

![Gambar 5.9 Wazuh dashboard: alert aturan 100110 (bukti DPoP gagal) dengan level dan waktu](bukti/ss/SS-15_wazuh_100110.png){width=15.5cm}

Gambar 5.8 memperlihatkan bahwa penyerang memegang token yang sah tetapi gagal tiga kali dengan tiga alasan berbeda, karena token terikat ke *thumbprint* kunci di perangkat Sari. Gambar 5.9 adalah alert yang sama di Wazuh dashboard, dengan kolom skenario dari event asal.

**Pemetaan.** T1528 Steal Application Access Token, T1550.001 Application Access Token. **Status: lulus.**

## 5.6 S6 Risiko adaptif

**Klaim yang diuji.** Trust algorithm R = 0,30 I + 0,25 P + 0,25 B + 0,20 A dengan ambang 40, 60, 80. Sinyal perangkat dan IOC diubah lewat panel Sinyal berlabel simulasi.

| Langkah | HTTP | Keputusan | R | I | P | B | A |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 1 ekspor dari perangkat terkelola (disetujui Maya) | 200 | diizinkan | 8 | 10 | 0 | 20 | 0 |
| 3 perangkat tidak terkelola dan IP masuk IOC, ekspor | 401 | *step-up* | 46 | 10 | 80 | 20 | 90 |
| 4 setelah *step-up passkey*, ekspor | 200 | diizinkan | 46 | 10 | 80 | 20 | 90 |
| 5 kunci DPoP baru dan enumerasi 110 pelanggan, ekspor | 403 | baca-saja | 70 | 40 | 80 | 79 | 90 |
| 5 baca data pelanggan | 200 | diizinkan | 70 | 40 | 80 | 79 | 90 |
| 6 token Tono dicoba dua kali dari kunci lain, baca | 403 | ditolak | 88 | 100 | 80 | 79 | 90 |
| 6 sesi dicabut lewat CAEP | 401 | sesi dicabut | | | | | |

Table: Tabel 5.7 S6, setiap perubahan R dengan empat komponennya (`bukti/log/S6_bands.json`)

![Gambar 5.10 Sinyal (simulasi): Tono tidak terkelola, IP browser di daftar IOC, skor risiko pada pita step-up dengan rincian komponen](bukti/ss/SS-16_sinyal_pita_stepup.png){width=15.5cm}

![Gambar 5.11 Nusa Niaga: dialog Konfirmasi dengan passkey saat Tono meminta ekspor pada pita step-up](bukti/ss/SS-17_niaga_stepup.png){width=15.5cm}

![Gambar 5.12 Keputusan Akses S6: ekspor BACA-SAJA dan baca DIIZINKAN pada R 70, lalu DITOLAK pada R 88](bukti/ss/SS-18_keputusan_S6_baca_saja.png){width=15.5cm}

![Gambar 5.13 Mode Juri S6: penolakan R >= 80 dan sesi dicabut lewat CAEP](bukti/ss/SS-19_juri_S6_ditolak_caep.png){width=15.5cm}

Gambar 5.10 dan 5.11 diambil dari alur UI dengan Chrome asli: setelah sinyal simulasi diubah, Tono meminta ekspor dan gateway menjawab `insufficient_user_authentication` (RFC 9470) sehingga aplikasi menampilkan dialog *step-up*. Gambar 5.12 menunjukkan pita baca-saja: pada R yang sama (70), ekspor ditolak oleh `read-only-band` sementara baca tetap diizinkan. Di atas 80, kebijakan `deny-high-risk` menolak semua akses, Wazuh 100130 menyala, dan SOAR mencabut sesi lewat CAEP (Gambar 5.13).

**Pemetaan.** T1078 Valid Accounts. **Status: lulus.**

## 5.7 S7 Gerak lateral dan segmentasi

**Klaim yang diuji.** Jaringan tidak datar; mTLS antarlayanan membatasi radius serangan.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| dari Z1, layanan internal tidak terjangkau | `postgres`, `svc-hr`, `keycloak`: nama tidak terselesaikan; 172.30.4.10:5432, 172.30.3.13:8443, 172.30.5.20:8080: tidak ada rute; hanya gateway yang terjangkau |
| svc-order (dianggap dikuasai) tidak bisa memanggil svc-hr | svc-hr menutup koneksi: SVID `spiffe://nusaniaga.local/svc-order` tidak diizinkan; event `mtls_peer_rejected` |

Table: Tabel 5.8 S7, diharapkan dan terjadi

![Gambar 5.14 Mode Juri S7: percobaan dari Z1 gagal menjangkau layanan internal dan penolakan mTLS oleh svc-hr](bukti/ss/SS-20_juri_S7.png){width=15.5cm}

Gambar 5.14 menggabungkan dua sisi. Container penyerang melaporkan apa yang bisa dan tidak bisa dijangkaunya; svc-hr mencatat penolakan SVID svc-order. Layanan hanya menerima SVID gateway di port API dan SVID console-api di port kendali simulasi.

**Pemetaan.** T1021 Remote Services, TA0008 Lateral Movement. **Status: lulus.**

## 5.8 S8 Honeytoken memicu respons otomatis

**Klaim yang diuji.** Penahanan kurang dari 1 menit (P6) dan MTTD paling lama 5 menit (P4), tanpa analis.

**Langkah.** Akun Dimas (staf SDM) dianggap sudah dikuasai: penyerang memegang token dan kunci DPoP-nya. Penyerang membuka "Rekap Gaji Direksi 2026.xlsx", lalu mencoba dokumen lain setiap detik.

| Waktu (WIB) | Selisih | Langkah |
| --- | ---: | --- |
| 04.53.02,512 | +0,000 dtk | penyerang membuka *honeytoken*; gateway mengizinkan (jebakan) |
| 04.53.02,511 | -0,001 dtk | svc-hr mencatat akses *honeytoken* (gateway menulis eventnya sendiri setelah respons, 1 ms kemudian) |
| 04.53.02,560 | +0,048 dtk | Wazuh menyalakan aturan 100100 (level 15) |
| 04.53.03,295 | +0,783 dtk | SOAR menerima alert dari integrasi `custom-gapura` |
| 04.53.03,308 | +0,796 dtk | gateway menerima CAEP `session-revoked` dan mencabut semua sesi Dimas |
| 04.53.03,323 | +0,811 dtk | Keycloak me-*logout* semua sesi Dimas |
| 04.53.03,343 | +0,831 dtk | akun Dimas dikarantina (dinonaktifkan) |
| 04.53.03,488 | +0,976 dtk | langkah respons dicatat ke ledger (blok #47, ML-DSA-65) |
| 04.53.03,514 | +1,002 dtk | permintaan penyerang berikutnya DITOLAK 401 |

Table: Tabel 5.9 Timeline S8 (`bukti/log/S8_timeline.json`, putaran terakhir)

![Gambar 5.15 Mode Juri S8: timeline lengkap dari akses honeytoken sampai penolakan, dengan selisih waktu setiap langkah](bukti/ss/SS-21_juri_S8_timeline.png){width=15.5cm}

![Gambar 5.16 Insiden S8: penghitung waktu, langkah playbook, pemetaan ATT&CK, blok ledger, dan batas pemberitahuan UU PDP Pasal 46](bukti/ss/SS-22_insiden_S8.png){width=15.5cm}

![Gambar 5.17 Wazuh dashboard: alert 100100 level 15 untuk dokumen honeytoken](bukti/ss/SS-23_wazuh_100100.png){width=15.5cm}

![Gambar 5.18 Keycloak Admin: akun Dimas dinonaktifkan dan tidak ada sesi aktif setelah respons](bukti/ss/SS-24_keycloak_sesi_dimas.png){width=15.5cm}

Tabel 5.9 menunjukkan bahwa Wazuh menyalakan aturan 100100 hanya 0,048 detik setelah berkas dibuka, dan sesi penyerang sudah dicabut di gateway pada detik ke-0,796. Permintaan penyerang berikutnya, yang dikirim sekitar satu detik kemudian, ditolak pada detik ke-1,002. Hasil ini memenuhi indikator P6 (penahanan kurang dari 1 menit) dan P4 (MTTD paling lama 5 menit). Gambar 5.15 adalah run S8 terpisah lewat tombol Mode Juri (mulai 04.36.57 WIB) dengan hasil yang hampir sama: CAEP pada detik ke-0,76 dan penolakan pertama pada detik ke-1,01. Kedua run jauh di bawah target 60 detik. Gambar 5.16 menghitung batas pemberitahuan UU PDP Pasal 46 dari waktu deteksi ditambah 3 x 24 jam, dan Gambar 5.18 mengonfirmasi dari sisi Keycloak bahwa Dimas tidak punya sesi aktif.

**Pemetaan.** T1005 Data from Local System, T1083 File and Directory Discovery, TA0009 Collection. **Status: lulus.**

## 5.9 S9 Agen telemetri dimatikan

**Klaim yang diuji.** Deteksi *Defense Impairment*, pola yang muncul sebelum enkripsi ransomware.

| Yang diharapkan | Yang terjadi (putaran terakhir) |
| --- | --- |
| setelah 15 detik tanpa heartbeat, watchdog mengirim `heartbeat_missing` | 04.53.18,585 WIB: heartbeat svc-hr hilang 15,6 detik |
| Wazuh 100140 menyala | 04.53.18,638 WIB (+0,053 dtk) |
| svc-hr dikarantina | 04.53.19,418 WIB (+0,833 dtk); `GET /documents` dijawab 503 "svc-hr dikarantina oleh SOAR" |

Table: Tabel 5.10 S9, diharapkan dan terjadi

![Gambar 5.19 Peta dengan svc-hr dikarantina, aturan Wazuh 100140, dan playbook defense-impairment](bukti/ss/SS-25_peta_svc_hr_dikarantina.png){width=15.5cm}

Gambar 5.19 menunjukkan node svc-hr bergaris merah dengan label DIKARANTINA, node Wazuh dengan aturan 100140, dan node SOAR dengan *playbook* `defense-impairment`. Pemadaman heartbeat dilakukan lewat kendali simulasi (dicatat `simulated: true`), mewakili penyerang yang sudah menguasai host.

**Pemetaan.** T1562.001 Impair Defenses: Disable or Modify Tools. **Status: lulus.**

## 5.10 S10 Ledger dirusak

**Klaim yang diuji.** Jejak audit tidak bisa diubah diam-diam.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| verifikasi awal: semua blok valid, ML-DSA-65, kunci publik | 59 blok valid dalam 3,4 ms; sidik jari kunci `sha256:5f436ad1...b3cd0` |
| satu keputusan `deny` diubah menjadi `allow` langsung di SQLite | blok #59 diubah, tanpa tanda tangan ulang |
| verifikasi gagal tepat di blok tersebut, Wazuh 100150 | gagal di blok #59: "hash isi tidak cocok: payload diubah setelah ditandatangani"; aturan 100150 level 15 menyala |

Table: Tabel 5.11 S10, diharapkan dan terjadi

![Gambar 5.20 Ledger terverifikasi: semua blok valid, ML-DSA-65, sidik jari kunci](bukti/ss/SS-26_ledger_valid.png){width=15.5cm}

![Gambar 5.21 Ledger setelah dirusak: blok rusak bertanda merah, blok sesudahnya diarsir sebagai tidak dapat dipercaya](bukti/ss/SS-27_ledger_dirusak.png){width=15.5cm}

Gambar 5.21 menunjukkan bahwa verifikasi menunjuk blok yang diubah. Payload blok itu kini berisi `"decision": "allow"`, tetapi *hash* isinya tidak lagi cocok dengan *hash* yang ditandatangani ML-DSA-65.

**Pemetaan.** T1070 Indicator Removal. **Status: lulus.**

## 5.11 S11 Image tanpa tanda tangan

**Klaim yang diuji.** 100% *image* produksi bertanda tangan (P5).

**Langkah.** Image layanan didorong ke registry lokal dan ditandatangani cosign dengan kunci lokal, tanpa unggahan ke *transparency log* karena demo harus berjalan luring. *Image* tiruan `svc-order:disusupi` dibuat tanpa tanda tangan. `just pasang` menjalankan `cosign verify` sebelum mengganti container.

| Yang diharapkan | Yang terjadi |
| --- | --- |
| *image* bertanda tangan lolos | `The cosign claims were validated`; boleh dipasang |
| *image* tanpa tanda tangan ditolak, container tidak berubah | `Error: no signatures found`; "PEMASANGAN DITOLAK"; event `image_rejected` tercatat |

Table: Tabel 5.12 S11, diharapkan dan terjadi

![Gambar 5.22 cosign verify: image pipeline lolos, image disusupi ditolak dan pemasangan dibatalkan](bukti/ss/SS-28_cosign.png){width=15.5cm}

**Pemetaan.** T1195.002 Compromise Software Supply Chain. **Status: lulus.**
