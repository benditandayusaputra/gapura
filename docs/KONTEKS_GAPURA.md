# Konteks Arsitektur GAPURA (ringkasan proposal)

Dokumen ini merangkum bagian proposal yang harus diikuti prototipe. Kalau ada keraguan, rujuk proposal lengkap di `../01_Proposal`. Prototipe tidak boleh bertentangan dengan angka dan istilah di bawah ini.

## 1. Identitas karya

- Nama: **GAPURA**, "Arsitektur Zero Trust Pascakuantum dan Memory-Safe untuk Transformasi Digital Enterprise yang Aman dan Tangguh".
- Lomba: IT System Architecture Competition DEFORKA FEST 2026 (UST x PERMIKOMNAS), Subtema 3 Zero Trust Security Architecture.
- Makna nama: gerbang tradisional Nusantara. Siapa pun yang melintas harus diperiksa, tanpa terkecuali.

## 2. Studi kasus

Organisasi fiktif **PT Nusa Niaga Digital** (ritel dan layanan digital B2C/B2B):

- 1.200 karyawan, kantor pusat Jakarta, tiga cabang (Yogyakarta, Surabaya, Makassar).
- 2 juta pelanggan, sekitar 150 ribu transaksi per hari, beban puncak 500 permintaan API per detik.
- Sistem: CRM, order dan pembayaran, SDM dan *payroll*, ERP.

## 3. Prinsip dan model logis

- Model NIST SP 800-207: *Policy Engine* (Cedar) dan *Policy Administrator* membentuk PDP. Lima PEP menjadi satu-satunya jalan ke sumber daya: GAPURA Gateway, ZTNA, ztunnel/*waypoint*, PAM, proksi basis data.
- Tiga pembeda: (1) kriptografi hibrida pascakuantum di seluruh kanal sejak hari pertama, (2) jalur data kritis *memory-safe* dengan Rust, (3) siklus deteksi dan respons tertutup lewat CAEP.
- Enam prinsip: verifikasi eksplisit dan berkelanjutan; asumsikan sudah dibobol; pascakuantum sejak awal; *memory-safe* di jalur kritis; semua sebagai kode; keamanan yang sadar kinerja.

## 4. Zona jaringan

| Zona | Isi di rancangan | Di prototipe |
| --- | --- | --- |
| Z1 Internet/edge | pengguna, CDN/WAF | jaringan `z1-internet`: browser, penyerang, generator trafik, benchmark |
| Z2 Ingress/DMZ | GAPURA Gateway, ZTNA proxy | jaringan `z2-ingress`: GAPURA Gateway |
| Z3 Aplikasi | klaster Kubernetes | jaringan `z3-app`: svc-order, svc-customer, svc-hr |
| Z4 Data | PostgreSQL, tokenisasi, *object storage* | jaringan `z4-data`: PostgreSQL 18 |
| Z5 Keamanan | HSM, IdP, OpenBao, SIEM/SOAR | jaringan `z5-sec`: Keycloak, Vector, Wazuh, SOAR, ledger, console-api |
| Z6 Manajemen OOB | PAM, BMC, Talos API | di luar cakupan prototipe |
| Z7 Pengguna | LAN/Wi-Fi 802.1X | di luar cakupan prototipe |
| Z8 Terisolasi | Wi-Fi tamu, IoT/CCTV | di luar cakupan prototipe |

## 5. Trust algorithm

R = 0,30·S_identitas + 0,25·S_perangkat + 0,25·S_perilaku + 0,20·S_ancaman (skala 0-100)

| Skor R | Keputusan |
| --- | --- |
| < 40 | diizinkan |
| 40-59 | *step-up* dengan *passkey* untuk aksi sensitif |
| 60-79 | baca-saja tanpa ekspor |
| ≥ 80 | ditolak dan sesi dicabut lewat CAEP |

Bobot awal dikalibrasi dengan data UEBA.

## 6. Identitas dan otorisasi

- *Passkey*: pelanggan AAL2 (*passkey* tersinkron, OTP aplikasi sebagai cadangan, tanpa SMS), karyawan AAL2 tahan *phishing*, admin AAL3 dengan kunci keamanan FIDO2 perangkat keras.
- Token akses 5 menit, terikat DPoP (RFC 9449), PKCE wajib, *refresh token* dirotasi, JWT diverifikasi lokal dengan JWKS yang di-cache.
- Cedar disematkan di dalam proses. `forbid` selalu mengalahkan `permit`. Kebijakan rujukan: `../03_Dokumentasi_Teknis/konfigurasi/kebijakan/gapura.cedar`.
- RLS PostgreSQL menjadi lapis kedua terhadap BOLA/IDOR.
- OpenID SSF dan CAEP untuk pencabutan sesi seketika. Autentikasi ulang karyawan setiap 8 jam. SVID TTL 1 jam.

## 7. Kriptografi

- TLS 1.3 dengan X25519MLKEM768: menambah 2.272 byte per *handshake* (1.184 byte dari klien, 1.088 byte dari server).
- SSH `mlkem768x25519-sha256`, IPsec IKEv2 dengan ML-KEM tambahan, Istio `COMPLIANCE_POLICY=pqc`, PostgreSQL 18 `ssl_groups`.
- PKI rantai ganda ML-DSA-65 dan ECDSA (rancangan produksi). *Audit ledger* ditandatangani ML-DSA-65. Arsip memakai SLH-DSA. AES-256 untuk data tersimpan.

## 8. Deteksi dan respons

- Vector menormalisasi telemetri ke OCSF, Wazuh dan OpenSearch menganalisis. Rancangan produksi memakai buffer Kafka 72 jam.
- Aturan Sigma dipetakan ke MITRE ATT&CK, termasuk *Defense Impairment* (TA0112).
- *Honeytoken* memicu karantina. SOAR mengirim sinyal CAEP ke PEP.
- *Playbook* ransomware: penahanan sekitar 30 detik, triase 15 menit, tim krisis 1 jam, pemberantasan 4 jam, pemulihan layanan SDM 24 jam, notifikasi UU PDP paling lambat 3×24 jam.

## 9. Target kinerja

- API p95 ≤ 150 ms. Tambahan latensi seluruh kontrol keamanan ≤ 10 ms pada p95.
- Anggaran per titik: edge 2-5 ms, gateway < 2 ms, mesh < 1 ms per hop, data 1-2 ms, telemetri 0 ms (asinkron).
- Angka di proposal adalah estimasi rancangan yang "akan divalidasi dengan uji beban k6". Prototipe inilah validasinya.

## 10. Indikator keberhasilan (Tabel 5.4 proposal)

| Masalah | Indikator |
| --- | --- |
| P1 akses lemah | 0 admin tanpa kunci keamanan; pencabutan sesi < 60 detik |
| P2 tidak terenkripsi | 100% kanal TLS 1.3; 0 data spesifik *plaintext* |
| P3 jaringan datar | 100% *namespace default-deny* |
| P4 tanpa pemantauan | MTTD ≤ 5 menit |
| P5 risiko kebocoran | 100% *image* produksi bertanda tangan |
| P6 tanpa prosedur IR | penahanan < 1 menit |
| P7 ancaman kuantum | 100% kanal hibrida PQ |
| P8 *memory safety* | 0 komponen C/C++ menerima input internet |

## 11. Skenario serangan di proposal (Tabel 5.5)

Phishing AiTM, token sesi dicuri, API dipakai membaca data pelanggan lain (BOLA), ransomware dari laptop terinfeksi, *pipeline* CI/CD disusupi, lalu lintas disadap untuk didekripsi kelak. Skenario prototipe di `SKENARIO.md` dipetakan ke daftar ini.

## 12. Rencana prototipe di proposal (Lampiran D)

Mini GAPURA Gateway Rust (axum, rustls dengan X25519MLKEM768, cedar-policy, DPoP), Keycloak dengan *passkey*, Vector ke Wazuh *single-node*, *honeytoken* dengan aturan Sigma/Wazuh dan *webhook* SOAR untuk pencabutan sesi, serta *audit ledger* dengan rantai *hash* dan tanda tangan ML-DSA. Prototipe ini memenuhi lalu memperluas rencana tersebut.
