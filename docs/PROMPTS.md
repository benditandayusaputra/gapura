# Prompt Siap Tempel untuk Claude Code

Pakai model Opus 5.5 dengan effort xHigh. Tempel satu prompt per fase. Tunggu gerbang fase lulus sebelum menempel prompt berikutnya.

## Fase 0

```
Baca CLAUDE.md lalu semua berkas di docs/ dan design/tokens.css. Kerjakan Fase 0 di docs/PLAN.md.
Mulai dari T0.1: periksa prasyarat dan laporkan hasilnya kepadaku sebelum memasang atau mengubah apa pun.
Minta izinku sebelum menjalankan mkcert -install atau mengubah .wslconfig.
Untuk setiap spike, catat versi yang dipakai, hasil, bukti (perintah dan keluarannya), dan keputusan cadangan di STATUS.md.
Berhenti di gerbang G0 dan tampilkan ringkasan dalam bentuk tabel.
```

## Fase 1

```
Baca STATUS.md, lalu kerjakan Fase 1 di docs/PLAN.md sesuai docs/SPEC_TEKNIS.md dan docs/SKENARIO.md.
Tulis tes skenario lebih dulu dari implementasinya bila memungkinkan.
Saat login passkey pertama dengan Windows Hello, beri aku instruksi langkah demi langkah dan tunggu konfirmasiku.
Commit per tugas. Di akhir, jalankan tes S1, S2, S4, S5 tiga kali berturut-turut dari just reset dan tunjukkan hasilnya.
Berhenti di gerbang G1.
```

## Fase 2

```
Baca STATUS.md, lalu kerjakan Fase 2 di docs/PLAN.md.
Untuk S8, ukur dan simpan stempel waktu setiap langkah playbook ke bukti/log/S8_timeline.json.
Verifikasi ulang ID teknik ATT&CK yang dipakai di aturan Wazuh dan catat versi ATT&CK di STATUS.md.
Jangan menurunkan ambang atau mengubah tes agar lulus. Kalau target tidak tercapai, laporkan angka sebenarnya.
Berhenti di gerbang G2.
```

## Fase 3

```
Baca STATUS.md, docs/DESAIN.md, dan design/tokens.css dengan teliti. Kerjakan Fase 3 di docs/PLAN.md.
Mulai dengan layar Peta dan Mode Juri memakai rekaman event nyata dari recordings/.
Ambil screenshot 1920x1080 keduanya, periksa sendiri terhadap daftar periksa DESAIN.md bagian 10, lalu tunjukkan kepadaku untuk gerbang D1. Jangan lanjut ke layar lain sebelum aku setuju.
Setelah D1 disetujui, kerjakan T3.4 sampai T3.8.
Tidak boleh ada angka karangan di UI. Setiap angka harus berasal dari event atau berkas hasil.
Berhenti di gerbang G3.
```

## Fase 4

```
Baca STATUS.md dan docs/LAPORAN.md. Kerjakan Fase 4 di docs/PLAN.md.
Jalankan just bukti dari kondisi bersih. Setelah itu pandu aku mengambil screenshot manual SS-03, SS-04, SS-05, SS-07, SS-08 satu per satu: sebutkan apa yang harus dibuka, apa yang harus terlihat, dan nama berkasnya.
Minta izinku sebelum menjalankan perintah PowerShell untuk info perangkat.
Tulis laporan dari hasil nyata saja, lengkap dengan keterangan dan paragraf penjelas setiap gambar sesuai LAPORAN.md bagian 5.
Bangun DOCX dan PDF, render setiap halaman PDF menjadi gambar, periksa, perbaiki, lalu bangun ulang.
Berhenti di gerbang G4 dan tunjukkan ringkasan isi laporan beserta daftar bukti.
```

## Fase 5

```
Baca STATUS.md. Kerjakan Fase 5 di docs/PLAN.md.
Buat naskah demo 3 menit dan bagian demo 4 menit untuk presentasi 10 menit. Kalimatnya pendek dan natural untuk diucapkan, tidak memakai pola "bukan X, tapi Y", dan tidak mengulang konsep yang sudah dijelaskan.
Uji just reset dan catat waktunya. Siapkan daftar periksa H-1 dan hari H.
Jangan deploy ke VPS kecuali aku memintanya.
```

## Melanjutkan pekerjaan (bila sesi terputus atau konteks penuh)

```
Baca CLAUDE.md dan STATUS.md. Ringkas posisi pekerjaan terakhir, tugas yang belum selesai, dan masalah terbuka.
Lanjutkan dari tugas berikutnya di fase yang sedang berjalan sesuai docs/PLAN.md.
```

## Kritik desain (opsional, boleh dengan model lain)

```
Baca docs/DESAIN.md dan design/tokens.css. Lihat semua screenshot di bukti/ss/dev/.
Nilai setiap layar terhadap daftar larangan dan daftar periksa di DESAIN.md bagian 10.
Tulis temuan per layar: masalah, alasan, perbaikan konkret (token atau komponen yang diubah). Jangan menyentuh kode skenario atau keamanan.
```
