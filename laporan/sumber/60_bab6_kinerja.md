# BAB 6 Kinerja

## 6.1 Metodologi B1

Benchmark memvalidasi anggaran latensi Tabel 3.2 proposal: tambahan latensi seluruh kontrol keamanan paling banyak 10 ms pada p95. Dua profil gateway dibandingkan pada kondisi yang sama:

- **baseline**: TLS 1.3 dengan grup X25519 saja, tanpa JWT, DPoP, Cedar, skor risiko, dan event. Gateway langsung meneruskan permintaan ke svc-order.
- **GAPURA penuh**: X25519MLKEM768, verifikasi JWT lokal, bukti DPoP baru per permintaan (ES256, dibuat k6 lewat WebCrypto), skor risiko, Cedar, *assertion* identitas bertanda tangan, dan event ke Vector.

Jalur *upstream* sama untuk kedua profil: mTLS hibrida ke svc-order, lalu PostgreSQL dengan RLS. Sasaran adalah `GET https://api.gapura.localhost/orders/ORD-2026-00106` (pesanan milik Sari).

Beban dibuat k6 1.8.3 dengan laju tetap 500 permintaan per detik (beban puncak studi kasus), pemanasan 30 detik, pengukuran 120 detik, tiga kali per kombinasi. Dua pola koneksi diuji: koneksi dipakai ulang (kondisi normal) dan koneksi baru per permintaan (menonjolkan biaya *handshake*). Angka yang dilaporkan adalah median dari tiga pengulangan. Data mentah setiap permintaan (sekitar 60.000 per run) tersimpan di `bukti/bench/raw/`, diolah `scripts/bench_summary.py` menjadi `bukti/bench/summary.json`. CPU dan RAM container gateway direkam setiap detik dengan `docker stats`.

Benchmark dijalankan pukul 02.58 sampai 03.35 WIB pada commit `ce5cd79`. Perubahan sesudahnya tidak menyentuh jalur `GET /orders/{id}` selain satu kebijakan Cedar tambahan (`approval:read`) yang dievaluasi bersama kebijakan lain.

Seluruh komponen berjalan di satu laptop (Intel Core i7-11800H, RAM 23,7 GB, 17 container), termasuk k6 sendiri, Wazuh, dan Keycloak. Generator trafik dijeda selama pengukuran.

## 6.2 Hasil

| Profil | Pola koneksi | p50 | p95 | p99 | Throughput | Galat | CPU gateway |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline | dipakai ulang | 4,13 ms | 9,31 ms | 17,35 ms | 500,0/dtk | 0,00% | 50% |
| GAPURA penuh | dipakai ulang | 6,29 ms | 18,27 ms | 38,69 ms | 500,0/dtk | 0,00% | 113% |
| baseline | baru per permintaan | 5,65 ms | 41,95 ms | 264,24 ms | 499,6/dtk | 0,00% | 123% |
| GAPURA penuh | baru per permintaan | 10,57 ms | 58,50 ms | 111,90 ms | 500,0/dtk | 0,00% | 219% |

Table: Tabel 6.1 Latensi B1 (median dari tiga pengulangan, 500 permintaan per detik)

| Pola koneksi | Tambahan p95 akibat kontrol GAPURA | Target proposal | Status |
| --- | ---: | ---: | --- |
| dipakai ulang | 8,96 ms | <= 10 ms | tercapai |
| baru per permintaan | 16,55 ms | <= 10 ms | tidak tercapai |

Table: Tabel 6.2 Selisih p95 terhadap target

![Gambar 6.1 Layar Kinerja Ruang Kendali: p50, p95, p99 kedua profil, garis p95 per detik, selisih terhadap target, dan ukuran handshake](bukti/ss/SS-29_kinerja.png){width=15.5cm}

Gambar 6.1 menunjukkan layar Kinerja yang membaca `summary.json` yang sama dengan tabel di atas. Batang terang adalah profil GAPURA, batang gelap baseline. Garis p95 per detik memperlihatkan lonjakan sesaat di kedua profil.

![Gambar 6.2 Ringkasan k6 asli untuk pengulangan pertama, dirender dari log asli](bukti/ss/SS-30_k6_ringkasan.png){width=15.5cm}

## 6.3 Biaya kontrol di dalam gateway

Gateway mengukur sendiri waktu setiap tahap untuk setiap permintaan. Rata-rata dari 449.874 permintaan profil GAPURA selama benchmark:

| Tahap | Rata-rata |
| --- | ---: |
| verifikasi JWT (ES256, JWKS di-cache) | 0,31 ms |
| verifikasi bukti DPoP (ES256, `htm`, `htu`, `iat`, `ath`, `jti`, `cnf.jkt`) | 0,32 ms |
| atribut sumber daya (PIP, di-cache) | 0,03 ms |
| skor risiko | 0,01 ms |
| evaluasi Cedar | 0,72 ms |
| **jumlah kontrol** | **1,39 ms** |
| *upstream* (svc-order dan PostgreSQL) | 8,24 ms |

Table: Tabel 6.3 Biaya per tahap di dalam gateway pada 500 permintaan per detik

Di luar beban, evaluasi Cedar saja berjalan dengan p50 92,5 µs dan p99 188 µs (mikro-benchmark 20.000 keputusan, Spike C). Kenaikan menjadi 0,72 ms di bawah beban berasal dari perebutan CPU, bukan dari kebijakannya.

## 6.4 Ukuran handshake

| Pesan | Baseline (X25519) | GAPURA (X25519MLKEM768) | Selisih | Proposal |
| --- | ---: | ---: | ---: | ---: |
| ClientHello | 319 byte | 1.495 byte | 1.176 byte | 1.184 byte |
| ServerHello | 118 byte | 1.206 byte | 1.088 byte | 1.088 byte |
| Jumlah | 437 byte | 2.701 byte | 2.264 byte | 2.272 byte |

Table: Tabel 6.4 Panjang pesan handshake TLS hasil tshark

*Key share* klien naik dari 32 menjadi 1.216 byte (tepat 1.184 byte, kunci publik ML-KEM-768) dan *key share* server dari 32 menjadi 1.120 byte (tepat 1.088 byte, ciphertext ML-KEM-768), sama dengan angka proposal. ClientHello klasik 8 byte lebih panjang di luar materi kunci karena OpenSSL menyertakan ekstensi `ec_point_formats` (4 byte isi ditambah 4 byte header) hanya bila grup kurva eliptik klasik ditawarkan (diperiksa dengan `tshark -V`). Karena itu selisih ClientHello terukur 1.184 dikurangi 8, yaitu 1.176 byte.

## 6.5 Pembahasan

1. **Koneksi dipakai ulang (kondisi normal) memenuhi target.** Seluruh kontrol GAPURA menambah 8,96 ms pada p95. Gateway sendiri hanya menghabiskan rata-rata 1,39 ms untuk kontrol; sisanya adalah antrean CPU karena k6 (yang membuat bukti DPoP baru per permintaan), pengiriman 500 event per detik ke Vector, dan Ruang Kendali berbagi CPU yang sama.
2. **Koneksi baru per permintaan tidak memenuhi target** (16,55 ms). Pola ini memaksa *handshake* penuh 500 kali per detik. CPU gateway naik dari 123% menjadi 219%, dan k6 juga melakukan pertukaran kunci ML-KEM di laptop yang sama. Di produksi, klien memakai koneksi persisten dan *session resumption* (tiket sesi TLS 1.3), sehingga pola ini jarang terjadi; namun angka ini menunjukkan bahwa kapasitas terminasi TLS hibrida harus direncanakan untuk lonjakan koneksi baru.
3. **Variansi tinggi.** p95 antarpengulangan bervariasi, misalnya baseline koneksi baru 41,95 / 157,35 / 8,75 ms. Lonjakan p95 per detik sampai sekitar 1 detik muncul di kedua profil, sehingga sumbernya adalah lingkungan (laptop yang juga menjalankan Wazuh, Keycloak, Docker Desktop, dan Windows), bukan profil yang diuji. Karena itu laporan memakai median dari tiga pengulangan dan menampilkan setiap pengulangan di `summary.json`.
4. **Galat 0%** di semua run: tidak ada permintaan sah yang ditolak oleh kontrol selama beban.

Rencana perbaikan: menjalankan k6 di mesin terpisah agar beban klien tidak bersaing dengan gateway, mengaktifkan *session resumption* di jalur klien, dan menguji ulang di server dengan CPU terdedikasi.
