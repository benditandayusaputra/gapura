# BAB 1 Pendahuluan

## 1.1 Tujuan pengujian

Proposal GAPURA menjanjikan arsitektur Zero Trust dengan kriptografi hibrida pascakuantum di seluruh kanal, jalur data kritis *memory-safe* dengan Rust, dan siklus deteksi serta respons tertutup lewat CAEP. Banyak angka di proposal masih berupa estimasi rancangan yang "akan divalidasi dengan uji beban k6". Pengujian ini membangun potongan nyata dari arsitektur tersebut, menjalankannya di satu laptop, menyerangnya dengan skenario dari proposal, lalu merekam hasilnya sebagai bukti yang bisa diperiksa ulang.

Laporan ini menjawab tiga pertanyaan:

1. Apa yang diuji: komponen mana dari rancangan yang dibangun nyata, mana yang disimulasikan, dan mana yang di luar cakupan.
2. Apa hasilnya: setiap skenario dengan hasil yang diharapkan, hasil yang terjadi, stempel waktu, dan status lulus atau gagal.
3. Bagaimana memastikan hasil itu asli: manifest SHA-256 seluruh berkas bukti yang ditandatangani ML-DSA-65, beserta langkah verifikasi yang bisa diulang juri.

## 1.2 Cakupan

Prototipe mencakup GAPURA Gateway (Policy Enforcement Point) dengan TLS 1.3 hibrida X25519MLKEM768, DPoP, Cedar, dan mesin skor risiko; Keycloak dengan *passkey*; tiga layanan bisnis Rust (Order, Customer, HR) dengan mTLS hibrida antarlayanan; PostgreSQL 18 dengan TLS hibrida dan Row-Level Security; telemetri Vector, SIEM Wazuh *single-node*, SOAR mini, dan *audit ledger* bertanda tangan ML-DSA-65; Ruang Kendali GAPURA; aplikasi demo Nusa Niaga; skrip penyerang, generator trafik, dan benchmark.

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
