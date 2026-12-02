# CLAUDE.md: GAPURA Prototipe

Kamu membangun prototipe yang membuktikan bahwa arsitektur GAPURA (proposal IT System Architecture Competition DEFORKA FEST 2026, Subtema 3 Zero Trust) benar-benar berjalan di laptop lokal. Juri akan melihat demo langsung dan membaca laporan bukti. Bukti yang jujur dan bisa diverifikasi lebih penting daripada jumlah fitur.

## Baca sebelum mulai

1. `docs/KONTEKS_GAPURA.md`: arsitektur yang harus diikuti.
2. `docs/PRD.md`, `docs/PLAN.md`, `docs/SPEC_TEKNIS.md`, `docs/SKENARIO.md`.
3. Untuk pekerjaan UI: `docs/DESAIN.md` dan `design/tokens.css`. Wajib, tanpa pengecualian.
4. Untuk bukti dan laporan: `docs/LAPORAN.md`.

Rujukan tambahan (hanya baca): proposal di `../01_Proposal`, konfigurasi rujukan di `../03_Dokumentasi_Teknis/konfigurasi`, catatan riset di `../04_Riset`.

## Cara kerja

- Kerjakan per fase sesuai `docs/PLAN.md`. Jangan mulai fase berikutnya sebelum gerbang fase yang sedang berjalan lulus.
- Catat progres, keputusan, versi yang dipin, penyimpangan dari spesifikasi, dan hasil spike di `STATUS.md` (buat jika belum ada). Perbarui setiap selesai satu tugas.
- Hal berisiko diuji lewat spike dulu (daftar di PLAN.md). Kalau spike gagal, pakai rencana cadangan yang tertulis, lalu catat alasannya.
- Commit Git kecil per tugas dengan pesan yang jelas.
- Sebelum menyatakan sesuatu selesai: build, jalankan tes, dan untuk UI ambil screenshot Playwright lalu periksa sendiri gambarnya.
- Kalau ragu soal perilaku sistem, ukur dan tunjukkan datanya. Jangan berasumsi.

## Aturan teknis

- Semua kode Rust dikompilasi dan dites di dalam container berbasis Debian trixie. Jangan memasang toolchain Rust di Windows.
- Pin semua versi: tag dan digest untuk image, `Cargo.lock`, `package-lock.json`. Catat versi di STATUS.md.
- Semua port hanya di-bind ke `127.0.0.1`. Jaringan internal Docker memakai `internal: true` agar tidak punya jalan keluar ke internet.
- Tidak ada aset dari CDN. Font, ikon, dan skrip disimpan lokal supaya demo jalan tanpa internet.
- Rahasia demo dibuat saat bootstrap dan disimpan di `.secrets/` (masuk `.gitignore`). Jangan menulis kredensial nyata di mana pun.
- Skrip penyerang hanya boleh menyasar stack lokal ini: host `*.gapura.localhost` dan jaringan Docker proyek ini.
- Identifier, kode, dan komentar kode dalam bahasa Inggris. Teks UI, dokumen, laporan, dan narasi dalam bahasa Indonesia.
- Jangan pernah memakai karakter em dash di teks UI, dokumen, laporan, maupun pesan commit. Pakai koma, titik dua, atau kurung.

## Kejujuran bukti

- Setiap angka, status, dan animasi di UI harus berasal dari event nyata stack ini. Dilarang memakai angka karangan atau data acak untuk tampilan.
- Sinyal yang disimulasikan (postur perangkat MDM, umpan threat intel) diberi label "simulasi" yang terlihat jelas.
- Komponen rancangan yang tidak dibangun ditampilkan sebagai "di luar cakupan prototipe". Jangan dipalsukan.
- Jangan mengubah tes atau ambang batas supaya lulus. Kalau target tidak tercapai (misalnya overhead lebih dari 10 ms), laporkan angka sebenarnya beserta analisisnya.
- Mode rekaman selalu diberi label "REKAMAN" beserta waktu perekamannya.

## Minta izin pengguna dulu sebelum

- Memasang root CA lokal (`mkcert -install`) atau mengubah pengaturan Windows/WSL (`.wslconfig`, `vm.max_map_count`).
- Menulis di luar folder ini.
- Push ke GitHub, membuat repo publik, atau deploy ke VPS.
- Menghapus image, volume, atau container yang bukan milik proyek ini.
- Melakukan apa pun yang butuh interaksi pengguna (Windows Hello, screenshot manual). Beri instruksi langkah demi langkah dan tunggu konfirmasi.

## Desain

Ikuti `docs/DESAIN.md` tanpa improvisasi gaya. Sebelum menyatakan satu layar selesai, jalankan daftar periksa di bagian 10 DESAIN.md, simpan screenshot 1920x1080 dan 1440x900 di `bukti/ss/dev/`, lalu tulis hasil pemeriksaannya di STATUS.md.
