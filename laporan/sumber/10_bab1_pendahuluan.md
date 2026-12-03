# BAB 1 Pendahuluan

## 1.1 Tujuan pengujian

Proposal GAPURA [1] menjanjikan arsitektur Zero Trust [4], [5] dengan kriptografi hibrida pascakuantum [6], [9] di seluruh kanal, jalur data kritis *memory-safe* dengan Rust, dan siklus deteksi serta respons tertutup lewat CAEP. Banyak angka di proposal masih berupa estimasi rancangan yang "akan divalidasi dengan uji beban k6". Pengujian ini membangun potongan nyata dari arsitektur tersebut, menjalankannya di satu laptop, menyerangnya dengan skenario dari proposal, lalu merekam hasilnya sebagai bukti yang bisa diperiksa ulang.

Laporan ini menjawab tiga pertanyaan:

1. Apa yang diuji: komponen mana dari rancangan yang dibangun nyata, mana yang disimulasikan, dan mana yang di luar cakupan.
2. Apa hasilnya: setiap skenario dengan hasil yang diharapkan, hasil yang terjadi, stempel waktu, dan status lulus atau gagal.
3. Bagaimana memastikan hasil itu asli: manifest SHA-256 seluruh berkas bukti yang ditandatangani ML-DSA-65, beserta langkah verifikasi yang bisa diulang juri.

## 1.2 Cakupan

Prototipe mencakup GAPURA Gateway (Policy Enforcement Point) dengan TLS 1.3 [8] hibrida X25519MLKEM768 [9], DPoP [12], Cedar [17], dan mesin skor risiko; Keycloak dengan *passkey* [11]; tiga layanan bisnis Rust (Order, Customer, HR) dengan mTLS hibrida antarlayanan; PostgreSQL 18 dengan TLS hibrida dan Row-Level Security; telemetri Vector, SIEM Wazuh *single-node*, SOAR mini, dan *audit ledger* bertanda tangan ML-DSA-65 [7]; Ruang Kendali GAPURA; aplikasi demo Nusa Niaga; skrip penyerang, generator trafik, dan benchmark.

Organisasi yang dipakai adalah organisasi fiktif studi kasus proposal, PT Nusa Niaga Digital. Semua nama, data pelanggan, pesanan, dan dokumen SDM adalah data dummy.

## 1.3 Rujukan ke proposal

| Rujukan proposal | Dipakai di laporan ini |
| --- | --- |
| Tabel 5.4 Indikator keberhasilan (P1 sampai P8) | kolom "klaim proposal" di Ringkasan Eksekutif dan setiap subbab BAB 5 |
| Tabel 5.5 Skenario serangan | skenario S1 sampai S11 (BAB 5) |
| Tabel 3.2 Anggaran latensi | benchmark B1 (BAB 6) |
| Lampiran B Kebijakan Cedar | kebijakan prototipe di `policies/` (perluasan, BAB 3) |
| Lampiran D Rencana prototipe | seluruh prototipe ini memenuhi lalu memperluas rencana tersebut |

Table: Tabel 1.1 Rujukan proposal yang divalidasi

## 1.4 Repositori, demo daring, dan rujukan

| Artefak | Alamat | Isi |
| --- | --- | --- |
| Repositori publik [2] | <https://github.com/benditandayusaputra/gapura> | kode sumber, kebijakan Cedar, aturan Wazuh, skrip uji, folder `bukti/` bertanda tangan, dan laporan ini |
| Ruang Kendali daring [3] | <https://konsol.gapura.benditandayusaputra.io> | konsol SOC; akun `juri1` sampai `juri3`, *passkey* didaftarkan di perangkat juri saat masuk pertama |
| Nusa Niaga daring [3] | <https://niaga.gapura.benditandayusaputra.io> | aplikasi demo pelanggan; akun `tamu1` sampai `tamu3` |
| Cara deploy | `deploy/vps/README.md` di repositori | langkah memasang stack yang sama di server dengan domain publik (BAB 2.5) |

Table: Tabel 1.2 Artefak yang dapat diperiksa juri

Bukti di BAB 5 sampai BAB 8 diambil di laptop (lingkungan lokal, BAB 2.1 sampai 2.4). Deploy daring memakai kode yang sama dan diuji ulang di server (BAB 2.5). Angka dalam kurung siku, misalnya [12], adalah nomor rujukan di Daftar Pustaka.
