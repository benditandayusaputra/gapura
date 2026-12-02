# Skenario Uji dan Demo

Setiap skenario adalah (1) tes otomatis di `redteam/tests/`, (2) tombol di Mode Juri, dan (3) satu subbab di laporan. Ketiganya memakai ID yang sama. Nomor screenshot (SS-xx) merujuk ke daftar di `LAPORAN.md`.

Runner skenario mengirim header `x-gapura-scenario: <ID>` di setiap permintaan penyerang agar semua event bisa dikaitkan ke skenarionya.

## Ringkasan

| ID | Skenario | Klaim proposal yang dibuktikan | Tabel 5.5 | Prioritas |
| --- | --- | --- | --- | --- |
| S1 | Kanal hibrida pascakuantum | 100% kanal hibrida PQ (P7) | lalu lintas disadap untuk didekripsi kelak | Wajib |
| S2 | Login *passkey* dan akses sah | verifikasi eksplisit setiap permintaan | (alur normal) | Wajib |
| S3 | Phishing AiTM gagal | *passkey* menolak *origin* palsu | phishing AiTM | Should |
| S4 | BOLA: membaca order orang lain | Cedar dan RLS menolak | API dipakai membaca data pelanggan lain | Wajib |
| S5 | Token dicuri dan dipakai ulang | DPoP menolak, UEBA memicu CAEP | token sesi dicuri *malware* | Wajib |
| S6 | Risiko adaptif | ambang 40/60/80 bekerja | (trust algorithm) | Wajib (minimal pita ≥ 80) |
| S7 | Gerak lateral dan segmentasi | jaringan tidak datar, mTLS antarlayanan | ransomware menyebar | Should |
| S8 | Honeytoken memicu respons otomatis | penahanan < 1 menit, MTTD ≤ 5 menit | ransomware dari laptop terinfeksi | Wajib |
| S9 | Agen telemetri dimatikan | deteksi *Defense Impairment* | ransomware (tahap persiapan) | Should |
| S10 | Ledger dirusak | log anti-rekayasa ML-DSA-65 | (integritas bukti) | Wajib |
| S11 | Image tanpa tanda tangan | rantai pasok terverifikasi | *pipeline* CI/CD disusupi | Could |
| B1 | Benchmark kinerja | overhead keamanan ≤ 10 ms p95 | (anggaran latensi Tabel 3.2) | Wajib |

Urutan demo 3 menit: S1, S5, S8. Urutan demo dalam presentasi 10 menit (sekitar 4 menit): S1, S4, S5, S8, S10.

---

## S1. Kanal hibrida pascakuantum

- **Tujuan:** menunjukkan bahwa setiap kanal memakai pertukaran kunci X25519MLKEM768, dan klien klasik ditolak di jalur API.
- **Langkah:**
  1. Browser membuka `https://niaga.gapura.localhost`. Gateway mencatat grup TLS.
  2. Runner menjalankan `openssl s_client -connect api.gapura.localhost:443 -groups X25519MLKEM768` dari container berbasis Debian trixie (OpenSSL 3.5).
  3. Runner mengulang dengan `-groups X25519` (klien klasik).
  4. Container pcap menangkap kedua *handshake*, lalu tshark mengekstrak grup `key_share` dan ukuran ClientHello/ServerHello.
  5. Pcap juga menangkap *handshake* internal gateway ke svc-order.
- **Hasil yang diharapkan:** langkah 2 menampilkan X25519MLKEM768 sebagai grup yang dinegosiasikan (baris `Negotiated TLS1.3 group` pada OpenSSL 3.5; sesuaikan bila format keluarannya berbeda). Langkah 3 gagal dengan *handshake failure* karena `api.gapura.localhost` hanya menerima grup hibrida. *Handshake* internal juga memakai X25519MLKEM768. Event `tls` untuk ketiganya muncul di Ruang Kendali.
- **Pemetaan:** perlindungan terhadap T1040 Network Sniffing (*harvest now, decrypt later*).
- **Narasi juri:** "Setiap koneksi ke GAPURA memakai kunci hibrida. Bagian klasiknya X25519, bagian pascakuantumnya ML-KEM. Klien yang hanya bisa kriptografi lama kami tolak di jalur API. Rekaman lalu lintas hari ini tetap aman walaupun komputer kuantum datang nanti."
- **Bukti:** SS-05, SS-06, SS-07, `bukti/pcap/S1_*.pcapng`, `bukti/log/S1_tshark.txt`.
- **Tes:** `test_s1_hybrid_only_on_api`, `test_s1_internal_hop_hybrid`.

Catatan spesifikasi: `api.gapura.localhost` dan semua jalur internal hanya menerima X25519MLKEM768. `niaga` dan `konsol` menerima X25519 sebagai cadangan kompatibilitas browser, dan setiap koneksi cadangan memicu event peringatan.

## S2. Login *passkey* dan akses sah

- **Tujuan:** menunjukkan alur normal: *passkey*, token terikat DPoP, Cedar mengizinkan, skor risiko rendah.
- **Langkah:**
  1. Sari membuka Nusa Niaga dan masuk dengan *passkey* (Windows Hello saat demo langsung, *virtual authenticator* saat tes).
  2. Aplikasi membuat kunci DPoP di browser (WebCrypto, kunci tidak dapat diekspor) dan meminta token.
  3. Sari membuka "Pesanan saya".
- **Hasil yang diharapkan:** token berisi `cnf.jkt`. Keputusan `allow` oleh kebijakan `customer-own-orders`. R di bawah 40 dengan rincian empat komponen. Rincian latensi per tahap tercatat.
- **Narasi juri:** "Sari masuk tanpa kata sandi, cukup sidik jari atau PIN. Tokennya terikat ke kunci di perangkatnya. Setiap permintaan tetap diperiksa: siapa dia, dari perangkat apa, dan seberapa berisiko."
- **Bukti:** SS-08, SS-09, SS-10.
- **Tes:** `test_s2_passkey_login_and_allow`.

## S3. Phishing AiTM gagal

- **Tujuan:** menunjukkan bahwa *passkey* tidak bisa dipancing oleh situs tiruan.
- **Langkah:**
  1. Korban diarahkan ke `https://phish.localhost`, halaman tiruan merek fiktif Nusa Niaga dengan pita "SIMULASI PHISHING" yang selalu terlihat.
  2. Halaman tiruan mencoba memanggil WebAuthn dengan `rpId: "gapura.localhost"` sambil meneruskan tantangan asli (pola AiTM).
  3. Halaman menampilkan galat yang dikembalikan browser di panel penjelas.
- **Hasil yang diharapkan:** browser menolak dengan `SecurityError` karena RP ID tidak cocok dengan *origin*. Tidak ada kata sandi yang bisa dicuri. Tidak ada asersi yang sampai ke penyerang.
- **Pemetaan:** T1557 Adversary-in-the-Middle, T1566 Phishing.
- **Narasi juri:** "Situs palsu ini terlihat mirip. Tapi *passkey* terikat ke alamat asli, jadi browser menolak memberikannya. Penyerang pulang dengan tangan kosong."
- **Bukti:** SS-11.
- **Tes:** `test_s3_rpid_mismatch_rejected` (Playwright).

## S4. BOLA: membaca order orang lain

- **Tujuan:** menunjukkan otorisasi per objek oleh Cedar, dengan RLS sebagai lapis kedua.
- **Langkah:**
  1. Dengan sesi sah Sari, penyerang mengubah ID di `GET /orders/{id}` menjadi order milik Budi.
  2. Penyerang mencoba tiga ID lain secara berurutan (enumerasi).
  3. `just uji S4` menjalankan kueri langsung di PostgreSQL sebagai peran aplikasi dengan `app.principal_id` milik Sari untuk order milik Budi.
- **Hasil yang diharapkan:** keempat permintaan ditolak 403 walaupun token dan DPoP sah. Event menunjukkan kebijakan `customer-own-orders` tidak cocok. Setelah tiga penolakan, aturan Wazuh 100120 menyala dan S_perilaku naik. Kueri RLS mengembalikan 0 baris.
- **Pemetaan:** OWASP API1:2023 Broken Object Level Authorization.
- **Narasi juri:** "Tokennya sah, tapi order ini milik Budi. Cedar memeriksa kepemilikan setiap objek, jadi permintaan ditolak. Kalaupun gateway terlewati, basis data tetap hanya mengembalikan data milik Sari."
- **Bukti:** SS-12, SS-13, `bukti/log/S4_rls.txt`.
- **Tes:** `test_s4_bola_denied_by_cedar`, `test_s4_rls_second_layer`, `test_s4_enumeration_alert`.

## S5. Token dicuri dan dipakai ulang

- **Tujuan:** menunjukkan bahwa token curian tidak berguna tanpa kunci perangkat, dan percobaan pemakaian ulang memicu respons.
- **Langkah:**
  1. Sari masuk dan aktif seperti biasa (kunci DPoP K1).
  2. Runner mensimulasikan *malware* yang mencuri token akses Sari (token diambil dari *harness* tes, kunci K1 tidak ikut karena tidak dapat diekspor).
  3. Penyerang memakai token dengan kunci DPoP miliknya sendiri (K2).
  4. Penyerang memakai token tanpa bukti DPoP.
  5. Penyerang memutar ulang satu permintaan Sari yang tersadap lengkap dengan bukti DPoP-nya (`jti` yang sama).
- **Hasil yang diharapkan:** langkah 3, 4, dan 5 ditolak 401 dengan alasan berbeda (*thumbprint* tidak cocok, bukti hilang, `jti` dipakai ulang). Aturan Wazuh 100110 menyala, SOAR menjalankan *playbook* `dpop-replay`, dan sesi Sari dicabut lewat CAEP sebagai tindakan pencegahan. Sari diminta masuk ulang dengan *passkey*.
- **Pemetaan:** T1528 Steal Application Access Token, T1550.001 Application Access Token.
- **Narasi juri:** "*Malware* mencuri token Sari. Tapi token ini terikat ke kunci di laptop Sari. Penyerang tidak punya kuncinya, jadi semua percobaannya ditolak. Sistem juga mencabut sesi Sari untuk berjaga-jaga."
- **Bukti:** SS-14, SS-15.
- **Tes:** `test_s5_foreign_key_rejected`, `test_s5_missing_proof_rejected`, `test_s5_replay_rejected`, `test_s5_caep_revokes_session`.

## S6. Risiko adaptif

- **Tujuan:** menunjukkan trust algorithm dan ketiga ambangnya bekerja dengan sinyal yang berubah.
- **Langkah (sinyal diubah lewat panel Sinyal, berlabel simulasi):**
  1. Tono (analis data) masuk dari perangkat terkelola dan meminta ekspor yang sudah disetujui Maya.
  2. Perangkat Tono ditandai "tidak terkelola" (simulasi MDM).
  3. IP sumber dimasukkan ke daftar IOC (simulasi umpan MISP). Tono meminta ekspor lagi.
  4. Tono menyelesaikan *step-up* dengan *passkey*.
  5. Kunci DPoP baru dan enumerasi data pelanggan menaikkan skor. Tono meminta ekspor dan membaca data.
  6. Token Tono dicoba dari kunci lain.
- **Hasil yang diharapkan:** langkah 1 diizinkan. Langkah 3 mendapat tantangan *step-up* (RFC 9470). Langkah 4 diizinkan setelah *step-up*. Langkah 5: ekspor ditolak, baca tetap diizinkan (pita 60-79). Langkah 6: semua ditolak (R ≥ 80) dan sesi dicabut lewat CAEP. Setiap perubahan R tampil dengan rincian empat komponen.
- **Pemetaan:** T1078 Valid Accounts.
- **Narasi juri:** "Kepercayaan di GAPURA tidak pernah permanen. Saat perangkat Tono berubah status dan alamatnya masuk daftar ancaman, sistem meminta verifikasi ulang. Saat risikonya terus naik, aksesnya menyempit jadi baca-saja. Di atas 80, sesinya diputus."
- **Bukti:** SS-16, SS-17, SS-18, SS-19.
- **Tes:** `test_s6_bands_40_60_80`.

## S7. Gerak lateral dan segmentasi

- **Tujuan:** menunjukkan jaringan bersegmen dan mTLS antarlayanan membatasi radius serangan.
- **Langkah:**
  1. Penyerang di Z1 mencoba terhubung langsung ke `postgres:5432`, `svc-hr`, dan `keycloak`.
  2. Lewat kendali simulasi, svc-order yang dianggap sudah dikuasai penyerang mencoba memanggil svc-hr.
- **Hasil yang diharapkan:** langkah 1 gagal karena host tidak terjangkau dari Z1 (nama tidak terselesaikan atau koneksi ditolak). Langkah 2 ditolak svc-hr karena SVID svc-order tidak diizinkan, dan event penolakan mTLS tercatat.
- **Pemetaan:** T1021 Remote Services, TA0008 Lateral Movement.
- **Narasi juri:** "Penyerang yang masuk dari internet hanya bisa melihat gerbang. Basis data tidak terlihat sama sekali. Bahkan layanan di dalam pun tidak bisa saling memanggil tanpa izin eksplisit."
- **Bukti:** SS-20.
- **Tes:** `test_s7_z1_cannot_reach_internal`, `test_s7_mtls_peer_rejected`.

## S8. Honeytoken memicu respons otomatis

- **Tujuan:** menunjukkan siklus deteksi dan respons tertutup, terukur dalam detik.
- **Langkah:**
  1. Akun Dimas (staf HR) dianggap sudah dikuasai lewat laptop yang terinfeksi: penyerang memegang token sekaligus kunci DPoP-nya.
  2. Penyerang menelusuri dokumen SDM lalu membuka "Rekap Gaji Direksi 2026.xlsx" (*honeytoken*).
  3. Penyerang terus mencoba mengakses dokumen lain setiap detik.
- **Hasil yang diharapkan:** akses *honeytoken* diizinkan (jebakan). svc-hr mengirim event, Vector meneruskan ke Wazuh, aturan 100100 (level 15) menyala, integrasi memanggil SOAR, SOAR mengirim CAEP `session-revoked`, gateway mencabut sesi, Keycloak me-*logout* Dimas, dan langkah dicatat ke ledger. Permintaan penyerang berikutnya ditolak 401. Waktu setiap langkah tampil di timeline. Total dari akses *honeytoken* sampai permintaan pertama ditolak di bawah 60 detik.
- **Pemetaan:** T1005 Data from Local System, T1083 File and Directory Discovery, TA0009 Collection.
- **Narasi juri:** "Berkas ini tidak pernah dibuka siapa pun dalam pekerjaan normal. Begitu disentuh, alarm menyala. Dalam hitungan detik, sesi penyerang diputus otomatis tanpa menunggu analis."
- **Bukti:** SS-21, SS-22, SS-23, SS-24, `bukti/log/S8_timeline.json`.
- **Tes:** `test_s8_honeytoken_to_revocation_under_60s`.

## S9. Agen telemetri dimatikan

- **Tujuan:** menunjukkan deteksi *Defense Impairment*, pola yang muncul sebelum enkripsi ransomware (seperti kasus PDNS 2).
- **Langkah:**
  1. Lewat kendali simulasi, penyerang yang dianggap sudah menguasai host svc-hr mematikan heartbeat telemetri.
- **Hasil yang diharapkan:** setelah 15 detik, watchdog SOAR mengirim event `heartbeat_missing`, aturan 100140 (level 15) menyala, *playbook* `defense-impairment` mengarantina svc-hr (gateway berhenti meneruskan ke svc-hr dan menjawab 503 "layanan dikarantina"), insiden naik ke kritis, dan langkah tercatat di ledger. Node svc-hr di Peta berubah status menjadi "dikarantina".
- **Pemetaan:** T1562.001 Impair Defenses: Disable or Modify Tools (taktik *Defense Impairment*).
- **Narasi juri:** "Sebelum mengenkripsi, penyerang biasanya mematikan pengawas dulu. Di GAPURA, sunyinya log justru jadi alarm. Layanan yang diam langsung dikarantina."
- **Bukti:** SS-25.
- **Tes:** `test_s9_heartbeat_loss_quarantine`.

## S10. Ledger dirusak

- **Tujuan:** menunjukkan bahwa jejak audit tidak bisa diubah diam-diam.
- **Langkah:**
  1. Ruang Kendali menjalankan verifikasi ledger.
  2. `just rusak-ledger` mengubah satu keputusan `deny` menjadi `allow` langsung di SQLite, seolah penyerang menghapus jejak.
  3. Verifikasi dijalankan lagi.
- **Hasil yang diharapkan:** langkah 1: semua blok valid, jumlah blok dan kunci publik ML-DSA-65 ditampilkan. Langkah 3: verifikasi gagal tepat di blok yang diubah (*hash* tidak cocok), dan aturan 100150 menyala.
- **Pemetaan:** T1070 Indicator Removal.
- **Narasi juri:** "Setiap catatan audit dirantai dan ditandatangani dengan ML-DSA-65, algoritma tanda tangan pascakuantum. Kami ubah satu baris. Verifikasi langsung menunjuk blok yang dirusak."
- **Bukti:** SS-26, SS-27.
- **Tes:** `test_s10_ledger_tamper_detected`.

## S11. Image tanpa tanda tangan

- **Tujuan:** menunjukkan gerbang rantai pasok sebelum layanan dijalankan.
- **Langkah:**
  1. Semua image layanan ditandatangani cosign dengan kunci lokal saat build (tanpa unggahan ke *transparency log*, catat alasannya).
  2. Dibuat image tiruan `svc-order:disusupi` yang tidak bertanda tangan.
  3. `just pasang svc-order:disusupi` menjalankan `cosign verify` sebelum mengganti container.
- **Hasil yang diharapkan:** verifikasi gagal dan penggantian ditolak. Event `system` tercatat.
- **Pemetaan:** T1195.002 Compromise Software Supply Chain.
- **Narasi juri:** "Image yang tidak ditandatangani pipeline kami tidak akan pernah jalan."
- **Bukti:** SS-28.
- **Tes:** `test_s11_unsigned_image_refused`.

## B1. Benchmark kinerja

- **Tujuan:** memvalidasi anggaran latensi di Tabel 3.2 proposal.
- **Langkah:** lihat SPEC_TEKNIS.md bagian 14.
- **Hasil yang diharapkan:** tabel p50/p95/p99 untuk profil `baseline` dan `gapura`, dua pola koneksi, tiga kali ulang. Selisih p95 dibandingkan dengan target ≤ 10 ms. Selisih ukuran *handshake* dibandingkan dengan 2.272 byte. Semua hasil dilaporkan apa adanya.
- **Narasi juri:** "Keamanan yang memperlambat layanan biasanya dimatikan. Jadi kami ukur. Di laptop ini, seluruh kontrol GAPURA menambah sekian milidetik pada p95." (Isi angka dari hasil nyata.)
- **Bukti:** SS-29, SS-30, `bukti/bench/*.json`.
