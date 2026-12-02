# PRD: Prototipe dan Simulasi GAPURA

## 1. Latar belakang

Proposal GAPURA menjanjikan arsitektur Zero Trust dengan kriptografi hibrida pascakuantum, jalur kritis *memory-safe*, dan respons insiden dalam hitungan detik. Banyak angka di proposal masih berupa estimasi rancangan. Babak final menilai demo atau prototipe sebesar 15% dari nilai final, dan juri perlu yakin bahwa rancangan ini bisa diimplementasikan.

Prototipe ini membangun potongan nyata dari arsitektur tersebut, menjalankannya di laptop, menyerangnya dengan skenario dari proposal, lalu merekam semua hasilnya sebagai bukti.

## 2. Tujuan

1. Membuktikan setiap klaim utama proposal dengan sistem yang benar-benar berjalan dan bisa diperiksa ulang.
2. Membuat juri memahami cara kerja GAPURA dalam 3 menit tanpa membaca kode.
3. Mengukur kinerja nyata untuk memvalidasi anggaran latensi di proposal.
4. Menghasilkan laporan uji lengkap dengan screenshot, keterangan, log, dan manifest bukti yang ditandatangani.

## 3. Pengguna dan kebutuhannya

| Pengguna | Kebutuhan |
| --- | --- |
| Juri | Melihat bukti yang meyakinkan dalam waktu singkat, memahami alur tanpa jargon berlebihan, bisa memverifikasi bahwa hasilnya nyata |
| Presenter (Bendi dan tim) | Menjalankan demo dengan andal, termasuk tanpa internet; punya cadangan (mode rekaman, video); bisa reset cepat di antara percobaan |
| Pembaca laporan | Memahami lingkungan uji, langkah, hasil, dan keterbatasan; bisa mereproduksi hasil |

## 4. Lingkup

### Termasuk

- GAPURA Gateway (Rust) sebagai PEP: TLS 1.3 hibrida, DPoP, Cedar, mesin skor risiko, *step-up*, penerima CAEP, emisi event.
- IdP Keycloak dengan *passkey* (WebAuthn).
- Tiga layanan bisnis Rust (Order, Customer, HR) dengan data dummy PT Nusa Niaga Digital.
- PostgreSQL 18 dengan TLS hibrida dan Row-Level Security.
- Telemetri Vector, SIEM Wazuh *single-node*, SOAR mini, *audit ledger* ML-DSA-65.
- Ruang Kendali GAPURA (konsol web) dan aplikasi Nusa Niaga (portal pelanggan dan karyawan).
- Skrip penyerang, generator trafik, benchmark, mode rekaman.
- Pengambilan bukti otomatis dan generator laporan DOCX/PDF.

### Tidak termasuk (ditampilkan jujur sebagai "di luar cakupan prototipe")

NGFW, HSM fisik, Talos Linux, Kubernetes dan Istio, multi-AZ dan situs DR, ZTNA untuk perangkat karyawan, PAM penuh, MDM/EDR nyata (diganti panel sinyal simulasi), Kafka (diganti buffer disk Vector), SD-WAN dan IPsec cabang.

## 5. Kebutuhan fungsional

| ID | Kebutuhan | Prioritas |
| --- | --- | --- |
| F1 | Gateway menerima TLS 1.3 dengan grup X25519MLKEM768 dan mencatat grup yang dinegosiasikan di setiap koneksi | Wajib |
| F2 | Gateway memverifikasi JWT secara lokal (JWKS di-cache), memverifikasi bukti DPoP termasuk `htm`, `htu`, `iat`, `jti` (anti-*replay*), `ath`, dan kecocokan `cnf.jkt` | Wajib |
| F3 | Gateway mengevaluasi kebijakan Cedar di dalam proses untuk setiap permintaan dan mencatat kebijakan yang menentukan keputusan | Wajib |
| F4 | Mesin skor risiko menghitung R dari empat sinyal dan menerapkan ambang 40/60/80 | Wajib |
| F5 | Gateway mengirim tantangan *step-up* (RFC 9470) untuk aksi sensitif saat R 40-59 | Should |
| F6 | Gateway menerima SET CAEP `session-revoked` dari SOAR, memverifikasi tanda tangannya, lalu mencabut sesi | Wajib |
| F7 | Keycloak: realm `nusaniaga`, login *passkey*, token 5 menit terikat DPoP (atau cadangan BFF, lihat PLAN.md) | Wajib |
| F8 | Layanan Order, Customer, HR dengan data dummy realistis; komunikasi gateway ke layanan memakai mTLS hibrida dengan identitas bergaya SPIFFE | Wajib (mTLS: Should) |
| F9 | PostgreSQL 18 dengan RLS sebagai lapis kedua BOLA; koneksi layanan ke basis data memakai TLS hibrida | RLS Wajib, TLS hibrida Should |
| F10 | Vector mengumpulkan event gateway, layanan, dan audit basis data, menormalisasi ke skema bergaya OCSF, lalu mengirim ke Wazuh dan Ruang Kendali | Wajib |
| F11 | Wazuh dengan decoder dan aturan kustom (honeytoken, *replay* DPoP, BOLA, risiko tinggi, *Defense Impairment*) serta integrasi *webhook* ke SOAR | Wajib |
| F12 | SOAR mini menjalankan *playbook*: CAEP ke gateway, logout atau nonaktifkan akun di Keycloak, catat ke ledger, catat stempel waktu tiap langkah | Wajib |
| F13 | *Audit ledger*: rantai *hash*, blok ditandatangani ML-DSA-65, perintah dan API verifikasi, demo perusakan | Wajib |
| F14 | Ruang Kendali: Peta Arsitektur Hidup, Mode Juri, Keputusan Akses, Insiden, Kinerja, Ledger, panel Sinyal | Wajib |
| F15 | Aplikasi Nusa Niaga: masuk dengan *passkey*, pesanan saya, portal karyawan (dokumen SDM, data pelanggan, ekspor dengan persetujuan orang kedua) | Wajib |
| F16 | Generator trafik persona (pelanggan, agen CS, staf HR, analis data) dengan laju yang bisa diatur dan dijeda | Should |
| F17 | Benchmark *baseline* vs GAPURA penuh, dapat diulang, hasil tersimpan JSON dan tampil di layar Kinerja | Wajib |
| F18 | Mode rekaman: rekam event satu sesi, putar ulang dengan waktu asli, label "REKAMAN" | Should |
| F19 | Pengambilan bukti otomatis (`just bukti`) dan generator laporan (`just laporan`) | Wajib |
| F20 | Manifest SHA-256 seluruh berkas bukti yang ditandatangani ML-DSA-65, beserta perintah verifikasi | Wajib |

## 6. Kebutuhan nonfungsional

| ID | Kebutuhan |
| --- | --- |
| N1 | Satu perintah untuk menyalakan semuanya: `just demo`. *Cold start* di bawah 5 menit (di luar unduhan image pertama) |
| N2 | Berjalan penuh tanpa internet setelah image terunduh |
| N3 | Total RAM seluruh stack ≤ 12 GB; laptop acuan i7 gen 11, RAM 24 GB |
| N4 | Semua port hanya di `127.0.0.1`; jaringan Z3, Z4, Z5 bersifat internal |
| N5 | Tambahan latensi kontrol keamanan diukur dan dibandingkan dengan target ≤ 10 ms p95; hasil dilaporkan apa adanya |
| N6 | Build dapat direproduksi: versi dipin, `Cargo.lock` dan `package-lock.json` di-commit |
| N7 | UI terbaca saat dibagikan lewat layar 1920x1080: teks isi minimal 14 px, teks padat minimal 13 px |
| N8 | Kontras WCAG 2.2 AA; tidak ada pelanggaran serius dari axe-core |
| N9 | Reset ke kondisi awal demo di bawah 2 menit (`just reset`) |
| N10 | Komponen yang menerima input dari Z1 ditulis dalam Rust (gateway). Tidak ada komponen C/C++ buatan sendiri di jalur input |

## 7. Kriteria sukses

1. Semua skenario Wajib di SKENARIO.md lulus sebagai tes otomatis tiga kali berturut-turut dari kondisi bersih.
2. Skenario honeytoken (S8): dari akses honeytoken sampai sesi tercabut tercatat di bawah 60 detik.
3. Bukti handshake X25519MLKEM768 terekam dari tiga sumber: browser, `openssl s_client`, dan pcap.
4. Hasil benchmark tersimpan beserta metodologinya, termasuk bila target tidak tercapai.
5. Laporan DOCX dan PDF lengkap tanpa satu pun placeholder, dengan semua screenshot wajib dan keterangannya.
6. Uji luring berhasil: seluruh skenario Wajib lulus saat Wi-Fi laptop dimatikan.
7. Demo versi 3 menit dan 10 menit sudah dilatih, dan reset terbukti di bawah 2 menit.

## 8. Urutan pemangkasan bila waktu habis

Pangkas berurutan dari atas: S11 rantai pasok, S3 phishing AiTM, S9 *Defense Impairment*, TLS hibrida ke basis data, variasi persona generator trafik, mode rekaman (ganti dengan video cadangan). Jangan pernah memangkas S1, S4, S5, S8, S10, benchmark, dan laporan.
