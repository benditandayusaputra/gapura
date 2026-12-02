# Naskah Demo GAPURA

Dua versi: demo 3 menit (S1, S5, S8) dan bagian demo sekitar 4 menit di dalam presentasi 10 menit (S1, S4, S5, S8, S10). Kalimat dibuat pendek agar enak diucapkan. Angka diucapkan dari layar saat itu, bukan dihafal: semua angka di Ruang Kendali berasal dari event nyata.

## Persiapan layar (sebelum juri masuk)

1. `just reset` (sekitar 10 detik).
2. Chrome jendela 1: `https://konsol.gapura.localhost`, masuk sebagai Anggit (Windows Hello), buka **Peta**.
3. Chrome jendela 2: `https://niaga.gapura.localhost`, belum masuk.
4. Sinyal: generator trafik **Lanjut** pada 5 permintaan per detik, supaya Peta terlihat hidup. Jeda lagi sebelum menekan Jalankan di Mode Juri.
5. Cadangan: video demo penuh di `bukti/video/` dan mode rekaman (Sinyal, Rekaman, Putar).

## Demo 3 menit

**[0:00 Peta]**
Ini Ruang Kendali GAPURA. Semua yang bergerak di layar adalah permintaan sungguhan di laptop ini. Bilah atas menunjukkan semuanya lokal: container, commit, dan jam WIB.
Setiap titik adalah satu permintaan. Hijau diizinkan, merah ditolak. Satu-satunya pintu masuk adalah gateway di tengah.

**[0:25 S1, Mode Juri]**
Pertama, kanal. Kami tekan Jalankan.
Klien modern mendapat kunci hibrida X25519MLKEM768: klasik dan pascakuantum sekaligus. Klien yang hanya bisa X25519 kami tolak di jalur API. Di dalam pun sama: hop ke layanan juga hibrida.
Jadi lalu lintas yang disadap hari ini tetap aman walaupun komputer kuantum datang nanti.

**[1:00 S5]**
Sekarang token Sari dicuri malware. Jalankan.
Penyerang mencoba tiga cara. Pakai kunci sendiri: ditolak. Tanpa bukti DPoP: ditolak. Memutar ulang permintaan Sari: ditolak.
Token itu terikat ke kunci di laptop Sari, dan kunci itu tidak bisa diekspor. Lihat baris terakhir: Wazuh menyala, SOAR mengirim CAEP, dan sesi Sari dicabut untuk berjaga-jaga.

**[1:45 S8]**
Terakhir, akun Dimas di SDM sudah dikuasai. Penyerang membuka berkas "Rekap Gaji Direksi". Berkas ini jebakan. Tidak ada pekerjaan normal yang membukanya.
Perhatikan waktunya. Wazuh menyala, SOAR mengirim CAEP, Keycloak me-logout Dimas, dan permintaan penyerang berikutnya ditolak. Totalnya di kanan: sekian detik. Target proposal kurang dari satu menit.

**[2:30 Insiden]**
Ini insidennya. Setiap langkah ada jam dan selisihnya, ada pemetaan ATT&CK, ada blok ledger yang ditandatangani ML-DSA-65, dan batas lapor UU PDP tiga kali dua puluh empat jam yang dihitung otomatis.
Semua ini tanpa analis menyentuh keyboard.

## Bagian demo dalam presentasi 10 menit (sekitar 4 menit)

**[0:00 Peta, 20 detik]** sama dengan demo 3 menit.

**[0:20 S1, 40 detik]** sama dengan demo 3 menit.

**[1:00 S4, 40 detik]**
Sari sudah masuk dengan sah. Lalu ia mengganti nomor pesanan di URL menjadi milik Budi.
Tokennya sah, kuncinya sah. Tapi Cedar memeriksa pemilik setiap objek, jadi empat percobaan ditolak dengan alasan yang sama: kebijakan kepemilikan tidak cocok.
Kalaupun gateway terlewati, basis data punya Row-Level Security. Kueri dengan identitas Sari untuk pesanan Budi mengembalikan nol baris.

**[1:40 S5, 40 detik]** sama dengan demo 3 menit.

**[2:20 S8, 60 detik]** sama dengan demo 3 menit, ditutup dengan layar Insiden.

**[3:20 S10, 40 detik]**
Terakhir, jejak audit. Ledger saat ini valid, semua blok ditandatangani ML-DSA-65.
Penyerang mengubah satu keputusan ditolak menjadi diizinkan langsung di basis data. Kami verifikasi lagi.
Verifikasi gagal tepat di blok yang diubah. Blok sesudahnya ditandai tidak dapat dipercaya. Wazuh menyalakan alarm integritas.

## Jika ada gangguan

| Gangguan | Tindakan |
| --- | --- |
| Tombol Jalankan tidak merespons | buka Mode Juri lagi; bila skenario lain sedang berjalan, tunggu status LULUS |
| Satu skenario GAGAL | tunjukkan langkah yang tercatat, jelaskan, lanjut ke skenario berikutnya; jalankan `just reset` di jeda |
| Stack bermasalah | Sinyal, Rekaman, putar `recordings/` (pita REKAMAN muncul di bilah atas) |
| Laptop bermasalah | putar video cadangan |
