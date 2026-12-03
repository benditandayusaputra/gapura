# Ringkasan Eksekutif

Prototipe menjalankan potongan nyata arsitektur GAPURA di satu laptop (18 container), menyerangnya dengan 11 skenario dari proposal, dan merekam hasilnya. Semua tes lulus tiga putaran berturut-turut dari kondisi bersih (45 dari 45). Seluruh bukti ditandatangani ML-DSA-65 dan dapat diverifikasi ulang dengan OpenSSL 3.5. Kode yang sama juga berjalan daring di VPS dan lulus tiga putaran yang sama di server (45 dari 45). Dari internet, `api` publik hanya menerima X25519MLKEM768 dan konsol admin tertutup. Alamat repositori dan demo daring ada di BAB 1.4.

| Klaim proposal | ID | Hasil uji | Status | Bukti |
| --- | --- | --- | --- | --- |
| 100% kanal hibrida PQ (P7) | S1 | `api` hanya X25519MLKEM768, klien klasik ditolak; hop internal, basis data, telemetri hibrida | lulus | SS-06, SS-07b |
| verifikasi setiap permintaan | S2 | *passkey*, token terikat DPoP, Cedar mengizinkan, R = 22 | lulus | SS-09, SS-10 |
| *passkey* tahan phishing | S3 | Chrome menolak dengan `SecurityError` | lulus | SS-11 |
| Cedar dan RLS menolak BOLA | S4 | 4/4 ditolak 403, RLS 0 baris, Wazuh 100120 | lulus | SS-12, SS-13 |
| token curian tidak berguna | S5 | 3 alasan 401 berbeda, sesi dicabut lewat CAEP | lulus | SS-14, SS-15 |
| ambang risiko 40/60/80 | S6 | R 8 izin, 46 *step-up*, 70 baca-saja, 88 ditolak | lulus | SS-16 s.d. SS-19 |
| jaringan bersegmen, mTLS | S7 | Z1 tidak menjangkau layanan internal, SVID asing ditolak | lulus | SS-20 |
| penahanan < 1 menit (P6), MTTD <= 5 menit (P4) | S8 | sesi penyerang ditolak 1,00 detik setelah akses *honeytoken* | lulus | SS-21 s.d. SS-24 |
| deteksi *Defense Impairment* | S9 | svc-hr dikarantina 0,83 detik setelah heartbeat hilang | lulus | SS-25 |
| log anti-rekayasa ML-DSA-65 | S10 | verifikasi gagal tepat di blok #59 yang diubah | lulus | SS-26, SS-27 |
| *image* bertanda tangan (P5) | S11 | `cosign verify` menolak *image* tanpa tanda tangan | lulus | SS-28 |
| tambahan latensi <= 10 ms p95 | B1 | +8,96 ms koneksi dipakai ulang; +16,55 ms koneksi baru | sebagian | SS-29, SS-30 |

Table: Tabel 0.1 Klaim proposal dan hasil uji

**Angka utama.** Respons S8 dari akses *honeytoken* sampai penolakan pertama 1,00 detik (target < 60 detik); Wazuh menyala 0,05 detik setelah akses. Biaya seluruh kontrol di dalam gateway rata-rata 1,39 ms per permintaan pada 500 permintaan per detik. Selisih ukuran *handshake* hibrida 2.264 byte (proposal 2.272 byte).

**Keterbatasan.** Semua komponen berbagi satu laptop sehingga target 10 ms tidak tercapai pada pola koneksi baru per permintaan. Sertifikat TLS masih ECDSA, tiga hop di Z5 belum hibrida, sinyal perangkat dan ancaman disimulasikan, login otomatis memakai *virtual authenticator*, dan screenshot manual presenter belum direkam (BAB 9).
