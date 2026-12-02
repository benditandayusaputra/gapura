# Lampiran

## Lampiran A Cara mereproduksi

Prasyarat: Windows dengan Docker Desktop (backend WSL2, RAM WSL minimal 12 GB), Git, `just`, dan Python 3.10 atau lebih baru (hanya untuk screenshot). Toolchain Rust dan Node tidak dibutuhkan: semua build berjalan di container Debian trixie.

```
git clone <repositori prototipe>
cd 05_Prototipe
just bootstrap        # image Rust, CA internal, SVID, kunci, rahasia demo, sertifikat Wazuh
just up               # 17 container
just reset            # kondisi awal demo
just uji-ulang 3      # semua skenario, tiga putaran dari reset, JUnit ke bukti/tes/
just bench            # benchmark B1 (sekitar 40 menit)
just bukti            # lingkungan, screenshot, pcap, tes, manifest bertanda tangan
just verifikasi-bukti # verifikasi manifest dengan gapura-ledger dan OpenSSL 3.5
just laporan          # laporan DOCX dan PDF
```

Setiap perintah `just` punya padanan `docker compose` di `README.md`. Rahasia demo dibuat ulang oleh `just bootstrap` di `.secrets/` dan `.env`; tidak ada kredensial di repositori.

## Lampiran B Daftar berkas bukti

Daftar lengkap beserta *hash* SHA-256 setiap berkas ada di `bukti/MANIFEST.sha256` (@MANIFEST_N@ berkas, ditandatangani ML-DSA-65 di `bukti/MANIFEST.sig`). Ringkasan isinya:

| Folder | Isi |
| --- | --- |
| `bukti/ss/` | screenshot SS-01 sampai SS-31 dan screenshot Mode Juri per skenario (1920x1080) |
| `bukti/log/` | potongan log per skenario, `S8_timeline.json`, log event NDJSON, ringkasan pgAudit |
| `bukti/pcap/` | tangkapan handshake publik hibrida, klien klasik ditolak, hop internal |
| `bukti/bench/` | hasil mentah k6, statistik CPU dan RAM, metrik gateway, `summary.json` |
| `bukti/tes/` | JUnit XML setiap run skenario, ringkasan tiga putaran, hasil axe-core |
| `bukti/lingkungan/` | info perangkat, versi Docker dan WSL, daftar container, digest image, jaringan, port, commit Git |
| `bukti/kunci/` | kunci publik ML-DSA-65 ledger dan kunci publik cosign |

Table: Tabel B.1 Isi folder bukti
