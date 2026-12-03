# BAB 7 Bukti Kriptografi

## 7.1 Grup TLS dari tiga sumber

Klaim P7 proposal (100% kanal hibrida pascakuantum, grup X25519MLKEM768 [9]) diperiksa dari tiga sumber yang tidak saling bergantung:

| Sumber | Apa yang diperiksa | Hasil | Bukti |
| --- | --- | --- | --- |
| Gateway sendiri | grup yang dinegosiasikan setiap koneksi, dibaca dari rustls dan dicatat di setiap event | X25519MLKEM768 untuk semua koneksi ke `api`; X25519 hanya muncul sebagai cadangan di host browser dan selalu memicu event peringatan | event `tls`, kolom Grup TLS di Keputusan Akses (SS-10) |
| `openssl s_client` (OpenSSL 3.5.9, Debian trixie) | klien hibrida dan klien klasik ke `api.gapura.localhost` | hibrida: `Negotiated TLS1.3 group: X25519MLKEM768`; klasik: *alert handshake failure* (40) | SS-06, `bukti/log/S1_openssl.txt` |
| tshark 4.4.19 (pcap di namespace jaringan gateway) | `key_share` pada ClientHello dan ServerHello | grup 4588 (0x11EC, X25519MLKEM768) dengan panjang *key share* 1.216 byte (klien) dan 1.120 byte (server) | SS-07b (Gambar 5.2), `bukti/pcap/`, `bukti/log/S1_tshark.txt` |
| Chrome 158 di Windows | koneksi browser asli ke `api.gapura.localhost` saat Nusa Niaga dipakai | X25519MLKEM768, ditampilkan panel Info keamanan koneksi dari header gateway; `api` tidak menawarkan grup lain, jadi koneksi Chrome yang berhasil pasti hibrida | SS-09 (Gambar 5.3) |

Table: Tabel 7.1 Bukti grup pertukaran kunci dari beberapa sumber

## 7.2 Jalur internal

| Jalur | Grup | Cara pembuktian |
| --- | --- | --- |
| Gateway ke svc-order, svc-customer, svc-hr (mTLS) | X25519MLKEM768 | event `internal_hop` dari setiap layanan; pcap `S1_hop_internal.pcapng` |
| Layanan ke PostgreSQL 18 | X25519MLKEM768 | `ssl_groups = 'X25519MLKEM768'`; `openssl s_client -starttls postgres -groups X25519` ditolak *alert* 40 |
| Layanan ke Vector (telemetri) | X25519MLKEM768 | relay TLS di depan Vector hanya menerima grup hibrida |
| Vector ke console-api, ledger, SOAR | X25519MLKEM768 | server tujuan (rustls) hanya menawarkan grup hibrida, jadi setiap pengiriman yang berhasil pasti hibrida |
| Gateway ke Keycloak, Vector ke Wazuh | tanpa TLS di dalam Z5 | keterbatasan (BAB 9) |

Table: Tabel 7.2 Grup TLS pada jalur internal

## 7.3 ML-DSA-65 pada ledger dan manifest

*Audit ledger* menandatangani setiap blok dengan ML-DSA-65 (FIPS 204 [7]) lewat aws-lc-rs 1.19.0 [25]. Ukuran kunci publik 1.952 byte dan tanda tangan 3.309 byte, sesuai parameter ML-DSA-65. Kesesuaian implementasi diuji tiga cara (tes otomatis `cargo test -p ledger`):

1. Crate `fips204` (implementasi Rust murni yang independen) lulus 15 vektor resmi NIST ACVP [10] sigVer ML-DSA-65 (antarmuka eksternal, *pure*).
2. aws-lc-rs lulus vektor ACVP yang dapat dinyatakan lewat API-nya (konteks kosong).
3. Tanda tangan aws-lc-rs diterima `fips204` dan sebaliknya; tanda tangan yang diubah satu bit ditolak keduanya.

Kunci yang sama menandatangani manifest bukti (BAB 8), dan tanda tangan manifest diverifikasi ulang dengan OpenSSL 3.5, implementasi ketiga.
