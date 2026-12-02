# Sistem Desain GAPURA Prototipe

Dokumen ini mengikat. Kalau sebuah keputusan desain tidak tercakup di sini, pilih opsi yang paling sederhana dan paling tenang, lalu catat di STATUS.md. Semua nilai warna, jarak, dan tipografi diambil dari `design/tokens.css`. Komponen tidak boleh memakai nilai hex mentah atau kelas warna bawaan Tailwind (`slate`, `zinc`, `indigo`, dan sejenisnya).

## 1. Prinsip

1. **Bukti dulu.** Setiap elemen di layar menjawab pertanyaan juri: apa yang terjadi, siapa pelakunya, kenapa diputuskan begitu, berapa lama. Elemen yang tidak menjawab apa pun dibuang.
2. **Tenang dan padat.** Ruang Kendali meniru layar operasional NOC atau menara ATC: banyak informasi, sedikit hiasan, tidak ada yang bergerak tanpa sebab.
3. **Satu bahasa status.** Empat keputusan (diizinkan, *step-up*, baca-saja, ditolak) punya warna, ikon, dan kata yang sama di semua layar, di aplikasi, dan di laporan.
4. **Terbaca dari jauh.** Demo dilihat lewat berbagi layar 1920x1080. Ukuran huruf, kontras, dan jarak dirancang untuk itu.

## 2. Dua permukaan

| Permukaan | Karakter | Tema |
| --- | --- | --- |
| Ruang Kendali (`konsol`) | alat kerja analis SOC, padat data | gelap grafit |
| Aplikasi Nusa Niaga (`niaga`) | aplikasi bisnis biasa milik perusahaan fiktif, sederhana dan dapat dipercaya | terang |

Perbedaan tema membantu juri langsung tahu sedang melihat sisi pengguna atau sisi pertahanan.

## 3. Warna

### Ruang Kendali (gelap)

| Token | Nilai | Pemakaian |
| --- | --- | --- |
| `--k-bg` | #0F1112 | latar aplikasi |
| `--k-surface` | #161A1C | panel |
| `--k-surface-2` | #1D2225 | baris terpilih, panel bertingkat |
| `--k-line` | #2B3236 | garis pemisah, kisi grafik |
| `--k-line-strong` | #3B454A | batas panel aktif, garis zona |
| `--k-text` | #E6E3DC | teks utama (putih hangat, tidak putih murni) |
| `--k-text-2` | #A3A8A3 | teks sekunder |
| `--k-text-3` | #7F8783 | meta, satuan, label sumbu |
| `--k-accent` | #79A8B8 | fokus, tautan, pilihan aktif (biru batu andesit) |
| `--k-brand` | #B8643C | hanya glyph gapura dan garis bawah judul (merah bata) |

### Status keputusan (dipakai di kedua permukaan)

| Status | Token | Nilai gelap | Nilai terang | Ikon | Kata |
| --- | --- | --- | --- | --- | --- |
| Diizinkan | `--s-izin` | #5DAA6E | #2F7A43 | centang | DIIZINKAN |
| *Step-up* | `--s-stepup` | #D8B24A | #8A6A12 | kunci | STEP-UP |
| Baca-saja | `--s-baca` | #D98A3D | #9A5418 | mata | BACA-SAJA |
| Ditolak | `--s-tolak` | #E36A59 | #B23A2B | silang | DITOLAK |

Aturan:

- Status tidak pernah disampaikan hanya lewat warna. Selalu ada ikon dan kata.
- Warna status hanya untuk status. Jangan dipakai untuk hiasan, grafik umum, atau tombol.
- Label "SIMULASI" tidak punya warna khusus: teks `--k-text-2` dengan garis putus-putus 1 px. "REKAMAN" memakai pita penuh `--k-accent` dengan teks gelap.
- Kontras teks minimal 4,5:1 (WCAG AA). Teks `--k-text-3` hanya di atas `--k-bg` atau `--k-surface`.

### Aplikasi Nusa Niaga (terang)

| Token | Nilai | Pemakaian |
| --- | --- | --- |
| `--n-bg` | #F5F3EE | latar (kertas hangat) |
| `--n-surface` | #FFFFFF | area isi |
| `--n-line` | #DAD6CC | garis |
| `--n-text` | #1E2120 | teks utama |
| `--n-text-2` | #575D59 | teks sekunder |
| `--n-brand` | #1F6B57 | tombol utama, tautan (hijau Nusa Niaga) |
| `--n-brand-ink` | #FFFFFF | teks di atas tombol utama |

## 4. Tipografi

- Huruf: **IBM Plex Sans** untuk teks antarmuka, **IBM Plex Mono** untuk data teknis (ID, *hash*, grup TLS, stempel waktu, JSON). Wordmark Nusa Niaga memakai IBM Plex Serif. Semua berkas font disajikan lokal.
- Angka selalu `font-variant-numeric: tabular-nums` agar kolom angka sejajar.
- Format angka Indonesia lewat `Intl.NumberFormat('id-ID')`: 1.250 permintaan, 1,8 ms, Rp 1.249.000.
- Waktu selalu WIB (`Asia/Jakarta`) dengan detik; tabel keputusan memakai milidetik.

| Token | Ukuran / tinggi baris | Pemakaian |
| --- | --- | --- |
| `--t-meta` | 13/18 | meta, label sumbu, satuan |
| `--t-dense` | 13/20 | baris tabel padat |
| `--t-body` | 14/22 | teks isi |
| `--t-panel` | 16/24, berat 600 | judul panel |
| `--t-screen` | 20/28, berat 600 | judul layar |
| `--t-figure` | 28/32, berat 600 | angka utama (KPI) |
| `--t-timer` | 40/44, berat 600, mono | penghitung waktu insiden |

Huruf kapital penuh hanya untuk kata status dan pita (SIMULASI, REKAMAN, LOKAL). Jangan menjadikan semua label huruf kapital berjarak lebar.

## 5. Tata letak

- Basis jarak 4 px: 4, 8, 12, 16, 24, 32, 48.
- Radius: 2 px untuk badge, 4 px untuk panel dan tombol. Tabel tanpa radius.
- Garis 1 px. Tidak ada bayangan. Satu-satunya efek adalah cincin fokus 2 px `--k-accent`.
- Ruang Kendali dirancang untuk 1920x1080 dan tetap rapi di 1440x900. Di bawah 1280 px cukup tampilkan pesan bahwa konsol dirancang untuk layar lebar.

Kerangka Ruang Kendali:

```
+-----------------------------------------------------------------------------------------------+
| [glyph] GAPURA  Ruang Kendali | LOKAL . 16 container sehat . commit 3f2a9c1 | LANGSUNG | 22:41:07 WIB | Anggit (soc-analyst) |
+------------+----------------------------------------------------------------------------------+
| Peta       |                                                                                  |
| Mode Juri  |                               area utama                                         |
| Keputusan  |                                                                                  |
| Insiden    |                                                                                  |
| Kinerja    |                                                                                  |
| Ledger     |                                                                                  |
| Sinyal     |                                                                                  |
+------------+----------------------------------------------------------------------------------+
```

- Bilah status (tinggi 40 px) selalu terlihat, termasuk di setiap screenshot laporan. Isinya: lingkungan "LOKAL", jumlah container sehat, *commit* Git, mode (LANGSUNG atau pita REKAMAN), jam WIB berdetik, pengguna dan perannya. Bilah ini sekaligus menjadi bukti bahwa demo berjalan di lokal.
- Rel navigasi kiri lebar 184 px, ikon dan label selalu tampil.

## 6. Layar Ruang Kendali

### 6.1 Peta Arsitektur Hidup

```
+---------------------------------------------------------------+---------------------------+
|  Z1 Internet   |  Z2 Ingress   |  Z3 Aplikasi    |  Z4 Data    |  Aliran keputusan          |
|  [Browser]     |               |  [svc-order]    |             |  22:41:05.112 DITOLAK ...  |
|  [Penyerang]---+--[GATEWAY]----+--[svc-customer]-+-[Postgres]  |  22:41:04.870 DIIZINKAN... |
|  [Trafik]      |               |  [svc-hr]       |             |  ...                       |
|----------------+---------------+-----------------+-------------|                           |
|  Z5 Keamanan: [Keycloak] [Vector] [Wazuh] [SOAR] [Ledger]       |                           |
|  Di luar cakupan prototipe: [Z6 Manajemen] [Z7 Pengguna] [Z8]   |                           |
+---------------------------------------------------------------+---------------------------+
```

- Zona digambar sebagai pita berlabel dengan garis `--k-line-strong`, mengikuti urutan Gambar 3.2 proposal agar juri mengenali hubungannya.
- Node: persegi panjang 1 px dengan nama layanan (Plex Sans) dan satu baris status (Plex Mono, misalnya `X25519MLKEM768 . 1,8 ms`). Node yang dikarantina diberi garis `--s-tolak` dan label "DIKARANTINA".
- Jalur permintaan Z1 ke Z4 berupa garis padat. Telemetri ke Z5 berupa garis putus-putus. Jalur CAEP dari SOAR ke gateway berwarna `--k-accent`.
- Komponen di luar cakupan digambar putus-putus dengan teks `--k-text-3`.

### 6.2 Mode Juri

```
+---------------------------+-------------------------------------------+------------------------+
| Skenario                  | S8 Honeytoken memicu respons otomatis      | Bukti langsung          |
| S1 Kanal hibrida  LULUS   | Narasi (2-4 kalimat)                      | Keputusan: ...          |
| S4 BOLA           LULUS   |                                           | Aturan Wazuh: 100100    |
| S5 Token dicuri   LULUS   | Langkah                         waktu     | CAEP: session-revoked   |
| S8 Honeytoken     BERJALAN|  1 Penyerang membuka dokumen    +0,00 dtk  | Total: 6,4 dtk          |
| S10 Ledger        -       |  2 Wazuh menyalakan aturan      +1,92 dtk  |                         |
| ...                       |  3 SOAR mengirim CAEP           +2,31 dtk  | ATT&CK T1005, TA0009    |
|                           |  4 Permintaan berikutnya DITOLAK+2,48 dtk  |                         |
| [Jalankan] [Ulangi] [Reset]                                            |                         |
+---------------------------+-------------------------------------------+------------------------+
```

- Daftar skenario berupa baris, tidak berupa kartu. Setiap baris: ID, judul, status (belum dijalankan, berjalan, lulus, gagal), durasi.
- Langkah muncul satu per satu saat event nyatanya datang, dengan waktu relatif terhadap langkah pertama.
- Panel kanan hanya berisi fakta yang bisa dicek: keputusan, kebijakan, ID aturan, grup TLS, waktu total, pemetaan ATT&CK.
- Tombol "Jalankan" adalah satu-satunya tombol utama di layar ini.

### 6.3 Keputusan Akses

Tabel padat dengan kolom: Waktu (mono, milidetik), Principal, Aksi, Sumber daya, Keputusan (badge), R (angka + batang empat segmen), Kebijakan, Grup TLS, Latensi. Baris dapat dibuka untuk menampilkan batang air terjun latensi per tahap (TLS, JWT, DPoP, risiko, Cedar, *upstream*) dan JSON event mentah. Filter: keputusan, skenario, principal. Aliran baru masuk di atas tanpa menggeser baris yang sedang dibaca bila pengguna sedang menggulir.

Batang empat segmen R: lebar total sebanding dengan R, tiap segmen sebanding dengan kontribusi berbobot (identitas, perangkat, perilaku, ancaman). Segmen memakai empat tingkat abu-abu `--k-text-2` sampai `--k-line-strong` dengan label huruf (I, P, B, A). Warna status hanya untuk penanda ambang 40, 60, 80 di skala.

### 6.4 Insiden

Daftar insiden di kiri. Insiden terpilih menampilkan: tingkat keparahan, status, penghitung waktu besar ("Akses honeytoken sampai sesi dicabut: 6,4 detik"), timeline vertikal setiap langkah *playbook* dengan jam absolut dan selisih, pemetaan ATT&CK, entri ledger terkait, dan batas pemberitahuan UU PDP Pasal 46 (waktu deteksi + 3×24 jam, dihitung nyata).

### 6.5 Kinerja

- Grafik batang berkelompok p50, p95, p99 untuk `baseline` dan `gapura`, per pola koneksi, dengan label angka langsung di ujung batang.
- Garis latensi p95 per detik selama uji.
- Tabel angka lengkap, selisih terhadap target ≤ 10 ms, dan ukuran *handshake* terukur dibanding 2.272 byte.
- Catatan lingkungan di bawah grafik: CPU, RAM, jumlah container, tanggal uji.

### 6.6 Ledger

Pita horizontal blok terakhir (kotak kecil bernomor). Blok valid bergaris `--k-line-strong`. Blok yang gagal verifikasi bergaris `--s-tolak`, dan blok sesudahnya diberi arsiran dengan keterangan "tidak dapat dipercaya". Panel detail: nomor blok, waktu, *hash* sebelumnya, *hash* isi, algoritma "ML-DSA-65", sidik jari kunci publik, hasil verifikasi.

### 6.7 Sinyal

Layar kendali simulasi, diberi judul "Sinyal (simulasi)":

- Postur perangkat per pengguna: terkelola dan patuh, terkelola tidak patuh, tidak terkelola.
- Daftar IOC lokal: tambah atau hapus IP.
- Generator trafik: laju per detik, jeda, lanjut.
- Rekaman: mulai, hentikan, putar ulang berkas.

## 7. Aplikasi Nusa Niaga

- Pita tipis di atas setiap halaman: "Aplikasi demo fiktif untuk prototipe GAPURA". Ini mencegah salah paham dan menjelaskan konteks kepada juri.
- Halaman: Masuk, Pesanan saya, Detail pesanan, Portal karyawan (Dokumen SDM, Data pelanggan, Ekspor dan persetujuan).
- Masuk: satu tombol "Masuk dengan passkey", satu kalimat penjelas "Gunakan sidik jari, wajah, atau PIN perangkat Anda." Tidak ada kolom kata sandi sama sekali.
- Pesanan saya: tabel nomor pesanan, tanggal, total (Rp), status. Tanpa gambar produk tiruan.
- Verifikasi ulang (*step-up*): dialog sederhana berjudul "Konfirmasi dengan passkey", satu kalimat alasan, satu tombol utama, satu tombol batal.
- Panel kecil "Info keamanan koneksi" di pojok bawah: grup TLS dan status DPoP sesi ini. Panel ini membantu juri melihat bahwa sisi pengguna pun memakai kanal hibrida.

## 8. Gerak

- Gerak hanya terjadi karena event nyata.
- Denyut permintaan: titik 6 px bergerak sepanjang jalur dalam 500 ms (*ease-out*), warnanya mengikuti keputusan. Lebih dari 20 denyut bersamaan digabung menjadi label laju di jalur (misalnya "34/dtk").
- Node berkedip lewat penebalan garis selama 200 ms saat menerima event.
- Baris tabel baru masuk dengan geser 120 ms.
- Tidak ada animasi berulang tanpa akhir. Indikator LANGSUNG berupa teks statis.
- Hormati `prefers-reduced-motion`: semua gerak diganti perubahan status instan.

## 9. Tulisan antarmuka

- Bahasa Indonesia baku yang lugas, kalimat pendek. Istilah teknis tetap dalam bentuk aslinya (token, *passkey*, *handshake*, DPoP, Cedar).
- Angka selalu dengan satuan.
- Pesan galat menyebut apa yang terjadi dan apa yang bisa dilakukan.

| Konteks | Tulis begini |
| --- | --- |
| BOLA ditolak (aplikasi) | Anda tidak punya akses ke pesanan ini. |
| Sesi dicabut | Sesi Anda dihentikan karena aktivitas mencurigakan. Masuk lagi dengan passkey. |
| *Step-up* | Aksi ini butuh verifikasi ulang. Konfirmasi dengan passkey untuk melanjutkan. |
| Baca-saja | Akses sementara dibatasi ke baca-saja. Ekspor tidak tersedia. |
| Kosong (konsol) | Belum ada event. Jalankan skenario dari Mode Juri atau nyalakan generator trafik di Sinyal. |
| Layanan dikarantina | svc-hr dikarantina oleh SOAR pukul 22:41:19 WIB. |

Kata yang dilarang: "Selamat datang kembali", "canggih", "revolusioner", "mulus", "next-gen", "berbasis AI", "solusi terdepan", tanda seru, emoji, "Oops", "Terjadi kesalahan" tanpa penjelasan, campuran Inggris yang tidak perlu ("Dashboard Overview"). Karakter em dash juga dilarang.

## 10. Larangan AI slop dan daftar periksa

Larangan visual:

- Gradien di latar, tombol, teks, atau garis tepi.
- *Glassmorphism*, *backdrop blur*, efek kaca.
- Cahaya neon, bayangan berpendar, bayangan tebal pada kartu.
- Ungu, indigo, atau violet sebagai aksen.
- Emoji sebagai ikon atau penanda daftar.
- Ilustrasi stok, bentuk 3D melayang, gumpalan abstrak, avatar palsu.
- Pola "tiga kartu dengan ikon, judul, dan deskripsi", bagian *hero*, atau tata letak gaya landing page di dalam konsol.
- Kartu dengan sudut besar (lebih dari 4 px) ditambah bayangan.
- *Sparkline* atau grafik hiasan yang tidak menjawab pertanyaan.
- Animasi gradien, *shimmer* di semua tempat, *skeleton* yang tidak perlu.
- Ikon tanpa label di navigasi.
- Teks abu-abu di atas abu-abu dengan kontras rendah.
- Angka contoh, persentase karangan, atau `Math.random()` untuk data tampilan.

Daftar periksa sebelum satu layar dinyatakan selesai:

1. Semua nilai warna, jarak, dan huruf berasal dari token (cek dengan `just lint-desain`, yang mencari hex mentah dan kelas warna bawaan Tailwind di `web/src`).
2. Screenshot 1920x1080 dan 1440x900 diambil, lalu diperiksa: tidak ada teks terpotong, tumpang tindih, atau baris yatim.
3. axe-core: nol pelanggaran *serious* dan *critical*.
4. Setiap angka di layar bisa ditelusuri ke event atau berkas hasil nyata.
5. Status selalu tampil dengan warna, ikon, dan kata.
6. Tidak ada satu pun pola dari daftar larangan.
7. Teks lolos aturan bagian 9 (cek kata terlarang dan em dash dengan `just lint-teks`).
8. Bilah status lengkap dan benar.
9. Layar masih masuk akal bila dilihat sekilas selama 5 detik: juri tahu apa yang sedang terjadi.
10. Gerak hanya muncul karena event, dan mati saat `prefers-reduced-motion`.

## 11. Ikon, glyph, dan grafik

- Satu set ikon saja (Lucide atau Phosphor), stroke 1,5 px, ukuran 16 atau 20 px, warna mengikuti teks.
- Glyph GAPURA: siluet candi bentar, yaitu dua menara bertingkat tiga yang simetris dengan celah di tengah selebar sepertiga lebar menara. Digambar sebagai SVG sederhana tanpa detail ornamen, warna `--k-brand`, tinggi 20 px, hanya di pojok kiri atas konsol dan sampul laporan.
- Grafik: SVG buatan sendiri dengan d3-scale dan d3-shape. Garis 1,5 px, kisi `--k-line`, label langsung di data, legenda hanya bila label langsung tidak mungkin. Tidak ada diagram lingkaran dan tidak ada efek 3D.

## 12. Proses desain

1. Mulai Fase 3 dengan dua layar saja: Peta dan Mode Juri, diisi event nyata hasil rekaman Fase 1 dan 2.
2. Ambil screenshot keduanya (1920x1080) dan minta persetujuan pengguna (gerbang D1).
3. Setelah disetujui, bangun layar lain dengan bahasa visual yang sama.
4. Akhiri dengan satu putaran kritik desain: bandingkan setiap layar dengan bagian 10, perbaiki, lalu ambil screenshot ulang.

Pustaka headless (misalnya bits-ui) boleh dipakai untuk aksesibilitas dialog dan menu, tetapi tanpa gaya bawaan. Jangan memakai kit UI siap pakai.
