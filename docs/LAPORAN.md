# Spesifikasi Laporan Uji dan Bukti

Laporan ini membuktikan kepada juri bahwa arsitektur GAPURA benar-benar berjalan di laptop lokal. Pembaca harus bisa menjawab tiga pertanyaan: apa yang diuji, apa hasilnya, dan bagaimana memastikan hasil itu asli.

## 1. Keluaran

| Berkas | Isi |
| --- | --- |
| `laporan/Laporan_Uji_Prototipe_GAPURA.docx` | versi yang bisa diedit (bisa diimpor ke Google Docs) |
| `laporan/Laporan_Uji_Prototipe_GAPURA.pdf` | versi untuk dikumpulkan |
| `bukti/ss/` | screenshot final SS-01 sampai SS-31 (PNG 1920x1080) |
| `bukti/log/` | potongan log per skenario dan timeline JSON |
| `bukti/pcap/` | tangkapan *handshake* |
| `bukti/bench/` | hasil benchmark mentah (JSON) dan ringkasan |
| `bukti/tes/` | hasil tes JUnit XML dan ringkasan |
| `bukti/lingkungan/` | info perangkat, versi perangkat lunak, daftar container, digest image |
| `bukti/kunci/` | kunci publik ML-DSA-65 ledger |
| `bukti/MANIFEST.sha256` dan `bukti/MANIFEST.sig` | daftar *hash* seluruh bukti dan tanda tangan ML-DSA-65 |

## 2. Format dokumen

Mengikuti gaya proposal agar konsisten: A4, margin 3 cm, Times New Roman 11 pt untuk isi, spasi 1,15, judul bab berurutan, keterangan "Gambar n.m" di bawah gambar dan "Tabel n.m" di atas tabel, nomor halaman di kaki. Sampul memuat judul, nama tim (biarkan `[NAMA TIM]` bila belum diisi pengguna, dan sebutkan di STATUS.md), tanggal uji, dan glyph GAPURA.

Judul: **Laporan Uji Prototipe GAPURA: Bukti Implementasi Arsitektur Zero Trust Pascakuantum di Lingkungan Lokal**.

Dibangun dengan `just laporan`: container `reporter` (pandoc + LibreOffice) mengubah `laporan/sumber/*.md` dengan `laporan/reference.docx` menjadi DOCX, lalu LibreOffice mengubahnya menjadi PDF. Setelah dibangun, setiap halaman PDF dirender menjadi gambar dan diperiksa: tidak ada gambar terpotong, tabel meluber, atau halaman kosong.

## 3. Struktur isi

**Ringkasan Eksekutif** (maksimal 1 halaman): tujuan, satu tabel "klaim proposal, hasil uji, status, ID bukti" untuk semua skenario, angka utama (waktu respons S8, overhead p95, selisih ukuran *handshake*), dan satu paragraf keterbatasan.

**BAB 1 Pendahuluan**: tujuan pengujian, cakupan, rujukan ke proposal (Tabel 5.4 dan 5.5, Lampiran D).

**BAB 2 Lingkungan Uji**:
- Perangkat: model CPU, RAM, OS dan build, versi WSL, versi Docker Desktop.
- Perangkat lunak: versi semua komponen (dari STATUS.md dan SBOM).
- Tabel container: nama, image, digest, jaringan, port host.
- Bukti lokal: semua port terikat ke `127.0.0.1`, jaringan Z2 sampai Z5 bersifat internal, uji luring dengan Wi-Fi dimatikan, *commit* Git dan status *working tree* bersih, jam uji (WIB).
- Gambar topologi prototipe (dibuat dari `compose.yaml`, gaya visual mengikuti diagram proposal).

**BAB 3 Pemetaan Prototipe ke Arsitektur**: tabel komponen rancangan dengan status "dibangun nyata", "disimulasikan", atau "di luar cakupan", beserta alasannya. Tabel perbedaan antara prototipe dan rancangan produksi (misalnya buffer Vector menggantikan Kafka, sertifikat TLS ECDSA, *virtual authenticator* untuk tes otomatis).

**BAB 4 Metodologi**: cara skenario dijalankan (runner, header skenario), sumber waktu, cara bukti dikumpulkan, kriteria lulus, pengulangan tiga kali.

**BAB 5 Hasil Skenario**: satu subbab per skenario (S1 sampai S11, yang dikerjakan saja). Isi setiap subbab:
1. Tujuan dan klaim proposal yang diuji.
2. Langkah singkat.
3. Tabel "yang diharapkan" dan "yang terjadi", dengan stempel waktu.
4. Satu sampai tiga screenshot, masing-masing dengan keterangan.
5. Potongan log atau keluaran terminal maksimal 15 baris.
6. Pemetaan ATT&CK atau OWASP.
7. Status: lulus atau gagal. Bila gagal, jelaskan sebabnya dengan jujur.

**BAB 6 Kinerja**: metodologi B1, tabel p50/p95/p99, grafik, selisih terhadap target ≤ 10 ms, ukuran *handshake* terukur dibanding 2.272 byte, pembahasan, dan keterbatasan (semua komponen berbagi satu laptop).

**BAB 7 Bukti Kriptografi**: grup TLS dari tiga sumber (browser, `openssl s_client`, pcap), *handshake* internal, ML-DSA-65 pada ledger dan manifest.

**BAB 8 Integritas Bukti**: cara manifest dibuat, kunci publik, dan langkah verifikasi yang bisa diulang juri.

**BAB 9 Keterbatasan**: daftar jujur hal yang belum dibuktikan dan alasannya.

**BAB 10 Kesimpulan**: singkat, berbasis angka.

**Lampiran**: A cara mereproduksi, B daftar berkas bukti (isi manifest), C hasil tes lengkap, D versi komponen, E log pilihan.

## 4. Daftar screenshot wajib

Semua screenshot Ruang Kendali harus memperlihatkan bilah status (LOKAL, jumlah container, *commit*, jam WIB). Screenshot otomatis diambil Playwright dengan Chrome asli di Windows. Screenshot manual diambil pengguna dengan Win+Shift+S lalu disimpan ke `bukti/ss/manual/` dengan nama yang tertera. Keluaran terminal dirender dari log asli menjadi gambar dan diberi keterangan "dirender dari log asli".

| ID | Isi | Sumber | Yang harus terlihat |
| --- | --- | --- | --- |
| SS-01 | Peta Arsitektur Hidup saat trafik berjalan | otomatis | semua zona, denyut aktif, bilah status lengkap |
| SS-02 | Keluaran `docker compose ps` | render terminal | semua container sehat, port hanya `127.0.0.1` |
| SS-03 | Docker Desktop atau Task Manager | manual | daftar container dan pemakaian sumber daya di laptop |
| SS-04 | Uji luring | manual | ikon Wi-Fi mati dan hasil `just uji-semua` lulus di layar yang sama |
| SS-05 | Chrome DevTools, panel Security, di `niaga.gapura.localhost` | manual | tulisan X25519MLKEM768 |
| SS-06 | `openssl s_client` hibrida berhasil dan klasik ditolak | render terminal | grup X25519MLKEM768 yang dinegosiasikan dan *handshake failure* untuk klien klasik |
| SS-07 | Wireshark: ClientHello `key_share` | manual | grup X25519MLKEM768 (0x11EC) dan panjang `key_share` |
| SS-08 | Dialog Windows Hello saat login *passkey* | manual | dialog Windows Hello di atas halaman `auth.gapura.localhost` |
| SS-09 | Nusa Niaga, Pesanan saya | otomatis | daftar pesanan Sari, panel info keamanan koneksi |
| SS-10 | Keputusan Akses, baris S2 dibuka | otomatis | DIIZINKAN, rincian R, kebijakan, grup TLS, air terjun latensi |
| SS-11 | Halaman phishing tiruan | otomatis | pita SIMULASI PHISHING dan galat `SecurityError` |
| SS-12 | Nusa Niaga, pesan akses ditolak | otomatis | "Anda tidak punya akses ke pesanan ini." |
| SS-13 | Mode Juri S4 selesai | otomatis | empat penolakan, kebijakan tidak cocok, RLS 0 baris |
| SS-14 | Mode Juri S5 selesai | otomatis | tiga alasan penolakan berbeda dan CAEP |
| SS-15 | Wazuh dashboard, alert 100110 | otomatis | ID aturan, level, waktu |
| SS-16 | Sinyal dan batang risiko pada pita *step-up* | otomatis | label simulasi, R 40-59, rincian komponen |
| SS-17 | Dialog *step-up* di Nusa Niaga | otomatis | "Konfirmasi dengan passkey" |
| SS-18 | Pita baca-saja: ekspor ditolak, baca diizinkan | otomatis | dua keputusan berdampingan |
| SS-19 | R ≥ 80: ditolak dan sesi dicabut | otomatis | DITOLAK dan event CAEP |
| SS-20 | Mode Juri S7 | otomatis | koneksi Z1 ke internal gagal dan penolakan mTLS |
| SS-21 | Mode Juri S8, timeline lengkap | otomatis | setiap langkah dengan selisih waktu dan total |
| SS-22 | Layar Insiden S8 | otomatis | penghitung waktu, *playbook*, batas UU PDP |
| SS-23 | Wazuh dashboard, alert 100100 | otomatis | level 15, dokumen *honeytoken* |
| SS-24 | Keycloak Admin, sesi Dimas kosong | otomatis | tidak ada sesi aktif setelah respons |
| SS-25 | Peta dengan svc-hr dikarantina | otomatis | label DIKARANTINA dan alert 100140 |
| SS-26 | Ledger terverifikasi | otomatis | semua blok valid, ML-DSA-65, sidik jari kunci |
| SS-27 | Ledger setelah dirusak | otomatis | blok rusak bertanda, verifikasi gagal di blok tersebut |
| SS-28 | `cosign verify` gagal untuk image disusupi | render terminal | penolakan pemasangan |
| SS-29 | Layar Kinerja | otomatis | grafik p50/p95/p99, selisih terhadap target |
| SS-30 | Ringkasan k6 atau `bench-client` | render terminal | angka mentah sesuai grafik |
| SS-31 | `just verifikasi-bukti` | render terminal | manifest dan tanda tangan ML-DSA-65 valid |

SS-11, SS-20, SS-25, dan SS-28 hanya wajib bila skenarionya dikerjakan.

## 5. Keterangan setiap screenshot

Setiap gambar di laporan punya dua bagian:

1. **Keterangan gambar** satu baris di bawahnya. Contoh: "Gambar 5.8 Timeline respons otomatis S8: akses honeytoken sampai sesi dicabut dalam 6,4 detik".
2. **Paragraf penjelas** dua sampai empat kalimat di teks sekitarnya: apa yang terlihat, bagian mana yang perlu diperhatikan, dan klaim mana yang dibuktikan. Contoh: "Gambar 5.8 menunjukkan enam langkah *playbook honeytoken*. Wazuh menyalakan aturan 100100 1,92 detik setelah berkas dibuka, lalu SOAR mengirim CAEP 0,39 detik kemudian. Permintaan penyerang berikutnya ditolak pada detik ke-6,4. Hasil ini memenuhi indikator P6 di proposal (penahanan kurang dari 1 menit)."

Angka di keterangan harus sama persis dengan angka di log bukti. Kalau screenshot diambil ulang, perbarui keterangannya.

## 6. Bukti bahwa sistem berjalan di lokal

Laporan wajib memuat semua butir ini (BAB 2):

1. Info perangkat dari PowerShell (`Get-ComputerInfo` disaring: nama perangkat, CPU, RAM, OS). Minta izin pengguna sebelum menjalankan.
2. `docker version`, `docker compose ps`, dan `docker image ls --digests` untuk image proyek.
3. Daftar port yang terbuka dan bukti semuanya di `127.0.0.1`.
4. Definisi jaringan dari `compose.yaml` yang menunjukkan `internal: true`.
5. Uji luring: seluruh skenario Wajib lulus saat Wi-Fi dimatikan (SS-04).
6. *Commit* Git yang diuji dan bukti *working tree* bersih saat `just bukti` berjalan.
7. Stempel waktu WIB di setiap screenshot dan log.

## 7. Integritas bukti

- `just bukti` menulis `bukti/MANIFEST.sha256` berisi *hash* SHA-256 setiap berkas bukti.
- Ledger menandatangani manifest dengan ML-DSA-65 menjadi `bukti/MANIFEST.sig`. Kunci publik ada di `bukti/kunci/`.
- `just verifikasi-bukti` memeriksa *hash* setiap berkas dan tanda tangan manifest. Langkah ini ditulis lengkap di BAB 8 agar juri bisa mengulangnya.

## 8. Gaya penulisan laporan

- Bahasa Indonesia baku, kalimat pendek, data lebih dulu.
- Tanpa pembukaan basa-basi ("Di era digital ini" dan sejenisnya), tanpa kesimpulan umum yang tidak berbasis angka, tanpa emoji, tanpa tebal berlebihan.
- Karakter em dash dilarang di seluruh laporan.
- Istilah sama dengan proposal (PEP, PDP, CAEP, DPoP, *passkey*, X25519MLKEM768).
- Format angka Indonesia: 6,4 detik; 1.250 permintaan.
- Hasil yang tidak mencapai target ditulis apa adanya beserta analisis penyebab dan rencana perbaikan.
- Tidak boleh ada placeholder, "TODO", atau angka yang belum diisi di versi final.
