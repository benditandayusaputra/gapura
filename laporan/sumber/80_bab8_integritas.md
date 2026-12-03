# BAB 8 Integritas Bukti

## 8.1 Cara manifest dibuat

`just bukti` diakhiri dengan pembuatan `bukti/MANIFEST.sha256`: satu baris `<sha256>  <path>` untuk setiap berkas di folder `bukti/`, diurutkan menurut nama. Tiga jenis berkas sengaja tidak dimasukkan: berkas manifest itu sendiri (`MANIFEST.sha256`, `MANIFEST.sig`), hasil verifikasi manifest (SS-31 dan lognya, karena dibuat setelah manifest ditandatangani), dan folder kerja `bukti/tmp/`.

Manifest ditandatangani dengan kunci privat ML-DSA-65 milik *audit ledger*. Kunci privat tidak pernah keluar dari volume Docker `ledger-data`; penandatanganan dijalankan container sementara yang memasang volume itu hanya-baca. Tanda tangan disimpan dalam Base64 di `bukti/MANIFEST.sig`. Kunci publik dalam format SubjectPublicKeyInfo PEM ada di `bukti/kunci/ledger_mldsa65.pub`.

## 8.2 Langkah verifikasi yang bisa diulang juri

Dengan repositori dan Docker tersedia:

```
just verifikasi-bukti
```

Perintah ini melakukan dua verifikasi independen:

1. `gapura-ledger verify-manifest` (Rust, aws-lc-rs) menghitung ulang SHA-256 setiap berkas yang tercantum dan memverifikasi tanda tangan ML-DSA-65 manifest.
2. `openssl pkeyutl -verify` dari OpenSSL 3.5 (Debian trixie) memverifikasi tanda tangan yang sama dengan kunci publik yang sama. OpenSSL adalah implementasi ML-DSA yang berbeda dari aws-lc-rs, sehingga hasil yang sama dari keduanya menunjukkan tanda tangan sesuai standar FIPS 204, bukan hanya cocok dengan pustaka pembuatnya.

Tanpa `just`, verifikasi dengan OpenSSL 3.5 atau yang lebih baru:

```
cd bukti
base64 -d MANIFEST.sig > MANIFEST.sig.bin
openssl pkeyutl -verify -pubin -inkey kunci/ledger_mldsa65.pub -rawin \
  -in MANIFEST.sha256 -sigfile MANIFEST.sig.bin
sha256sum -c MANIFEST.sha256
```

Perubahan satu bit pada berkas bukti mana pun membuat `sha256sum -c` gagal pada berkas tersebut; perubahan pada manifest membuat tanda tangan tidak valid.

![Gambar 8.1 Hasil just verifikasi-bukti: 234 berkas cocok, tanda tangan ML-DSA-65 valid menurut gapura-ledger dan OpenSSL 3.5](bukti/ss/SS-31_verifikasi_bukti.png){width=15.5cm}

Gambar 8.1 dirender dari keluaran asli `just verifikasi-bukti` setelah manifest terakhir ditandatangani. Kedua implementasi menyatakan tanda tangan valid, dan semua 234 berkas yang tercantum cocok dengan *hash*-nya.

Manifest pertama (199 berkas) ditandatangani setelah bukti lokal diambil. Setelah deploy daring, folder `bukti/vps/` ditambahkan dan manifest ditandatangani ulang dengan kunci yang sama; setelah tepi publik diperiksa, manifest ditandatangani ulang sekali lagi untuk hasil pemeriksaan itu, dua screenshot daring, dan konfigurasi Caddy yang diperbaiki (BAB 2.5). Ke-199 baris lama tetap identik di manifest terakhir; manifest pertama dan tanda tangannya tersimpan di riwayat Git repositori [2].
