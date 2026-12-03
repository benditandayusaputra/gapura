# GAPURA Prototipe: Paket Spesifikasi

Folder ini berisi spesifikasi lengkap untuk membangun prototipe dan simulasi GAPURA yang berjalan di laptop, beserta laporan bukti yang siap dikumpulkan. Pembangunan dikerjakan Claude Code (Opus 5.5, effort xHigh) fase demi fase. Folder ini sekaligus menjadi repo Git prototipe.

## Tautan cepat

| Apa | Di mana |
| --- | --- |
| Laporan uji (PDF dan DOCX) | [laporan/Laporan_Uji_Prototipe_GAPURA.pdf](laporan/Laporan_Uji_Prototipe_GAPURA.pdf) |
| Bukti bertanda tangan ML-DSA-65 | [bukti/](bukti/), verifikasi dengan `just verifikasi-bukti` (BAB 8 laporan) |
| Demo daring: Ruang Kendali | <https://konsol.gapura.benditandayusaputra.io> (akun `juri1` sampai `juri3`, daftarkan *passkey* saat masuk pertama) |
| Demo daring: Nusa Niaga | <https://niaga.gapura.benditandayusaputra.io> (akun `tamu1` sampai `tamu3`) |
| Cara deploy di VPS | [deploy/vps/README.md](deploy/vps/README.md) |

## Isi paket

| Berkas | Isi |
| --- | --- |
| CLAUDE.md | Aturan kerja untuk Claude Code (dibaca otomatis saat sesi dimulai) |
| docs/KONTEKS_GAPURA.md | Ringkasan arsitektur proposal yang wajib diikuti prototipe |
| docs/PRD.md | Apa yang dibangun, untuk siapa, kebutuhan, dan kriteria sukses |
| docs/PLAN.md | Fase, tugas, gerbang lulus, jadwal, risiko, dan rencana cadangan |
| docs/SPEC_TEKNIS.md | Topologi container, jaringan, port, kontrak API, skema event, kebijakan, skor risiko |
| docs/SKENARIO.md | 11 skenario uji dan 1 benchmark: langkah, hasil yang diharapkan, narasi juri, bukti |
| docs/DESAIN.md | Sistem desain Ruang Kendali dan aplikasi Nusa Niaga, termasuk larangan AI slop |
| docs/LAPORAN.md | Struktur laporan uji, daftar screenshot wajib, keterangan, dan cara merekam bukti |
| docs/PROMPTS.md | Prompt siap tempel untuk setiap fase |
| design/tokens.css | Token warna, tipografi, jarak, dan radius (sumber tunggal untuk UI) |

## Persiapan laptop (sekali saja)

1. Docker Desktop dengan backend WSL2. Alokasikan RAM WSL minimal 12 GB (Claude Code akan meminta izin sebelum mengubah `.wslconfig`).
2. Git, Node.js 22 LTS, `just` (`winget install Casey.Just`), dan mkcert (`winget install FiloSottile.mkcert`).
3. Chrome atau Edge versi terbaru. Keduanya sudah memakai X25519MLKEM768 secara bawaan.
4. Wireshark versi terbaru untuk bukti handshake (opsional, tetapi membuat laporan lebih kuat).
5. Windows Hello aktif (PIN atau sidik jari) untuk login *passkey*.
6. Claude Code terpasang.

Toolchain Rust tidak perlu dipasang di Windows. Semua kompilasi Rust berjalan di dalam container.

## Cara mulai

1. Buka terminal di folder ini.
2. Jalankan `claude`, lalu pilih model Opus 5.5 dengan effort xHigh lewat menu `/model`.
3. Tempel prompt Fase 0 dari `docs/PROMPTS.md`.
4. Lanjut ke fase berikutnya hanya setelah gerbang fase sebelumnya lulus. Progres tercatat di `STATUS.md`.
5. Setelah Fase 4, laporan ada di `laporan/` (DOCX dan PDF) dan seluruh bukti di `bukti/`.

Kalau sesi Claude Code terputus atau konteksnya penuh, pakai prompt "Melanjutkan pekerjaan" di `docs/PROMPTS.md`.

## Jadwal

| Tanggal | Kegiatan |
| --- | --- |
| 3 Desember | Fase 0 (fondasi dan uji risiko), mulai Fase 1 |
| 4 Desember | Batas kirim proposal. Fase 1 selesai, mulai Fase 2 |
| 5 Desember | Pengumuman finalis. Fase 2 selesai, mulai Fase 3 |
| 6 Desember | Fase 3 selesai, Fase 4 (bukti dan laporan), Fase 5 (gladi) |
| 7 Desember | Final daring |

Proposal tetap prioritas pertama. Prototipe tidak boleh mengganggu pengiriman proposal tanggal 4 Desember.

## Menjalankan prototipe

Prasyarat tambahan yang dipakai saat pembangunan: Docker Desktop (WSL2), `just`, dan Python 3.10+ di Windows hanya untuk pengambilan screenshot (`evidence/.venv`, dibuat otomatis oleh langkah di bawah). Toolchain Rust dan Node tidak perlu dipasang: build berjalan di container Debian trixie.

```
just bootstrap      # sekali: image Rust, CA internal, SVID, kunci, rahasia demo, sertifikat Wazuh
just up             # nyalakan 17 container, tunggu sehat
just reset          # kembali ke kondisi awal demo (sekitar 10 detik)
just uji-semua      # semua tes skenario (JUnit ke bukti/tes)
just uji-ulang 3    # tiga putaran, masing-masing dari reset
```

Ruang Kendali: `https://konsol.gapura.localhost` (peran soc-analyst, pengguna `anggit`). Aplikasi demo: `https://niaga.gapura.localhost`. Wazuh: `https://wazuh.gapura.localhost`. Semua lewat GAPURA Gateway di `127.0.0.1:443`. Browser perlu mempercayai `.secrets/pki/browser-ca.crt` (lihat STATUS.md keputusan K1).

### Padanan docker compose

| Perintah just | Padanan |
| --- | --- |
| `just bootstrap` | `sh scripts/bootstrap.sh` (build image Rust di container, `pki-tool init`, buat `.env`, `scripts/bootstrap-wazuh.sh`) |
| `just up` / `just down` | `docker compose up -d` / `docker compose down` |
| `just reset` | `sh scripts/reset.sh` (endpoint reset gateway, SOAR, ledger; `deploy/postgres/reset.sql`; `deploy/keycloak/reset.py`; restart console-api) |
| `just uji S4` | `docker compose exec redteam python -m pytest tests/test_s4.py` |
| `just uji-semua` | `sh scripts/uji-semua.sh` |
| `just bench` | `sh scripts/bench.sh` (k6 di `docker compose --profile tools run bench`) |
| `just rekam <label>` / `just putar <berkas>` | `POST /api/recordings`, `POST /api/replay` lewat `scripts/konsol.sh` |
| `just rusak-ledger` | `docker compose exec ledger gapura-ledger tamper /data/ledger.db` |
| `just bukti` | `sh scripts/bukti.sh` |
| `just laporan` | `sh scripts/laporan.sh` (container `gapura/reporter:trixie`) |
| `just verifikasi-bukti` | `sh scripts/verifikasi-bukti.sh` |
| `just pasang <image>` | `sh scripts/pasang.sh <image>` (cosign verify, lalu `SVC_ORDER_IMAGE=... docker compose up -d svc-order`) |
| `just lint-desain` / `just lint-teks` | `sh scripts/lint-desain.sh` / `sh scripts/lint-teks.sh` |
