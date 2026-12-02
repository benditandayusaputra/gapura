# Daftar Periksa Demo

## H-1

| Butir | Cara memeriksa |
| --- | --- |
| Stack menyala dari dingin | `just down`, `just up`; catat waktunya (target di bawah 5 menit di luar unduhan image) |
| Semua skenario lulus tiga kali | `just uji-ulang 3`; simpan ringkasannya dari `bukti/tes/` |
| Reset di bawah 2 menit | `just reset`; waktu dicetak di baris terakhir |
| Uji luring | matikan Wi-Fi, `just reset`, `just uji-semua`; semua lulus |
| Windows Hello | masuk Ruang Kendali sebagai Anggit dan Nusa Niaga sebagai Sari dengan Windows Hello |
| CA demo tepercaya | `https://konsol.gapura.localhost` terbuka tanpa peringatan sertifikat |
| Rekaman cadangan | Sinyal, Rekaman: rekam satu putaran S1, S4, S5, S8, S10; coba putar ulang, pita REKAMAN tampil |
| Video cadangan | rekam OBS satu putaran demo 4 menit, simpan di `bukti/video/` |
| Laporan | `just verifikasi-bukti` lulus; PDF terbaru di `laporan/` |
| Daya dan tampilan | laptop terhubung charger, mode daya performa tinggi, resolusi berbagi layar 1920x1080, notifikasi Windows dimatikan |

## Hari H (30 menit sebelum tampil)

1. Docker Desktop sudah menyala, `just up`, tunggu `semua container berjalan`.
2. `just reset`.
3. Buka dua jendela Chrome sesuai `docs/NASKAH_DEMO.md` bagian Persiapan layar, masuk dengan Windows Hello.
4. Jalankan S2 sekali dari Mode Juri sebagai pemanasan, lalu `just reset` lagi.
5. Periksa bilah status: LOKAL, jumlah container sehat, commit, LANGSUNG, jam WIB berdetik.
6. Generator trafik: Lanjut pada 5 per detik untuk Peta, Jeda sebelum menekan Jalankan.
7. Siapkan video cadangan dan berkas rekaman di tab terpisah.
8. Tutup aplikasi lain yang memakan CPU.
