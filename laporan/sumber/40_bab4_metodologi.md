# BAB 4 Metodologi

## 4.1 Cara skenario dijalankan

Setiap skenario punya tiga wujud dengan ID yang sama: tes otomatis pytest di `redteam/tests/`, tombol "Jalankan" di Mode Juri Ruang Kendali, dan satu subbab di BAB 5. Tombol Jalankan memanggil `POST /api/scenarios/{ID}/run` di console-api. Permintaan itu sendiri melewati gateway dan Cedar (hanya peran `soc-analyst`). console-api lalu memanggil `redteam-agent`, endpoint HTTP kecil di container penyerang, yang menjalankan tes skenario tersebut dan menyimpan hasil JUnit.

Container penyerang hanya terhubung ke jaringan `z1-internet`. Satu-satunya sasaran yang bisa dijangkaunya adalah gateway. Setiap permintaan penyerang membawa header `x-gapura-scenario: <ID>` sehingga setiap event dapat dikaitkan ke skenarionya.

Login di tes memakai *virtual authenticator* WebAuthn di Chromium (Chrome DevTools Protocol). Kunci DPoP tes dipegang *harness* dan berperan sebagai kunci perangkat pengguna. Di aplikasi Nusa Niaga yang dipakai presenter, kunci DPoP dibuat WebCrypto dengan `extractable: false`.

## 4.2 Sumber waktu

Semua komponen memakai jam laptop yang sama (satu host Docker), sehingga stempel waktu antarkomponen dapat dibandingkan langsung. Setiap event memuat waktu WIB dengan milidetik. Waktu alert Wazuh dicatat Wazuh dalam UTC lalu dinormalisasi Vector ke WIB.

Satu kesalahan label ditemukan setelah bukti ditandatangani: baris judul blok di berkas `bukti/log/*` (contoh `# 2026-12-02 21:39:13 WIB`) ditulis dengan jam container penyerang yang berjalan dalam UTC, tetapi diberi label WIB. Waktu WIB sebenarnya adalah tujuh jam lebih lambat (contoh tersebut berarti 3 Desember 04.39 WIB). Stempel waktu event di dalam berkas tidak terdampak. Berkas bertanda tangan tidak diubah; penulisan judul sudah diperbaiki untuk pengambilan berikutnya.

## 4.3 Cara bukti dikumpulkan

| Jenis bukti | Cara | Lokasi |
| --- | --- | --- |
| Event | setiap komponen mengirim NDJSON bergaya OCSF ke Vector; Vector menulis berkas harian | `bukti/log/*.ndjson` |
| Hasil tes | JUnit XML dari setiap tes skenario | `bukti/tes/` |
| Screenshot otomatis | Playwright dengan Chrome asli di Windows (`channel: chrome`), 1920x1080 | `bukti/ss/` |
| Keluaran terminal | log asli dirender menjadi gambar | `bukti/ss/` |
| Handshake | tshark di namespace jaringan gateway | `bukti/pcap/`, `bukti/log/S1_tshark.txt` |
| Benchmark | k6, JSON mentah per permintaan | `bukti/bench/` |
| Lingkungan | info perangkat, versi Docker, daftar container, digest image, jaringan, port | `bukti/lingkungan/` |

Table: Tabel 4.1 Sumber bukti

Seluruh pengambilan bukti dijalankan satu perintah, `just bukti`, dari kondisi bersih (`just reset`).

## 4.4 Kriteria lulus dan pengulangan

Kriteria lulus setiap skenario adalah hasil yang diharapkan di `docs/SKENARIO.md`, ditulis sebagai *assert* di tes. Ambang batas tidak diubah agar tes lulus. Seluruh tes dijalankan tiga putaran berturut-turut, setiap putaran dimulai dari `just reset`. Skenario dinyatakan lulus bila lulus di ketiga putaran.
