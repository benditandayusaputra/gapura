# BAB 3 Pemetaan Prototipe ke Arsitektur

## 3.1 Status setiap komponen rancangan

| Komponen rancangan | Status di prototipe | Keterangan |
| --- | --- | --- |
| GAPURA Gateway (PEP utama, NIST SP 800-207 [4]) | dibangun nyata | Rust (axum, hyper, tokio, rustls dengan aws-lc-rs, cedar-policy), satu-satunya komponen yang menerima input dari Z1 |
| Policy Engine (Cedar [17]) | dibangun nyata | dievaluasi di dalam proses gateway, skema divalidasi mode *strict* |
| Trust algorithm (skor risiko 40/60/80) | dibangun nyata | empat sinyal dengan bobot proposal; sinyal perangkat dan ancaman berasal dari panel simulasi |
| TLS 1.3 X25519MLKEM768 [8], [9] | dibangun nyata | jalur publik, antarlayanan (mTLS), telemetri, dan PostgreSQL |
| IdP dengan *passkey* (WebAuthn [11]) | dibangun nyata | Keycloak 26.8.2, alur masuk hanya *passkey*, token 5 menit terikat DPoP |
| DPoP (RFC 9449 [12]) | dibangun nyata | kunci perangkat tidak dapat diekspor di browser, verifikasi lengkap di gateway |
| *Step-up* (RFC 9470 [13]) | dibangun nyata | tantangan `insufficient_user_authentication` dengan `acr_values` |
| CAEP *session-revoked* (OpenID SSF [15], SET [14]) | dibangun nyata | SET bertanda tangan ES256 dari SOAR ke gateway |
| Mikrosegmentasi dan identitas SPIFFE [16] | dibangun nyata (disederhanakan) | jaringan Docker internal per zona, SVID X.509 TTL 1 jam diterbitkan `pki-tool`, bukan SPIRE |
| PostgreSQL 18 dengan RLS [21] dan pgAudit | dibangun nyata | lapis kedua BOLA, enkripsi kolom sensitif |
| Vector, Wazuh, SOAR | dibangun nyata | Wazuh 4.14.11 *single-node*, aturan 100100 sampai 100150, *playbook* SOAR dalam Rust |
| *Audit ledger* ML-DSA-65 | dibangun nyata | rantai *hash* SQLite, tanda tangan ML-DSA-65 (FIPS 204 [7]) |
| MDM/EDR | disimulasikan | panel Sinyal berlabel "simulasi" |
| Umpan intelijen ancaman (MISP) | disimulasikan | daftar IOC lokal |
| Kafka 72 jam | digantikan | buffer disk Vector |
| HSM, OpenBao | di luar cakupan | kunci demo disimpan di `.secrets/` |
| Kubernetes, Istio, Talos Linux | di luar cakupan | diganti Docker Compose |
| NGFW, SD-WAN, IPsec cabang, ZTNA perangkat karyawan | di luar cakupan | |
| PAM penuh, Z6 Manajemen OOB, Z7 Pengguna, Z8 Terisolasi | di luar cakupan | ditampilkan putus-putus di Peta Ruang Kendali |
| Multi-AZ dan situs DR | di luar cakupan | |

Table: Tabel 3.1 Status komponen rancangan di prototipe

## 3.2 Perbedaan prototipe dengan rancangan produksi

| Aspek | Rancangan produksi | Prototipe | Alasan |
| --- | --- | --- | --- |
| Tanda tangan sertifikat TLS | PKI ganda ML-DSA-65 dan ECDSA | ECDSA P-256 | peta jalan produksi; ML-DSA-65 dipakai nyata di ledger dan manifest bukti |
| Buffer telemetri | Kafka 72 jam | buffer disk Vector | sumber daya laptop |
| Identitas beban kerja | SPIRE, rotasi otomatis | `pki-tool` menerbitkan ulang SVID setiap 20 menit (TTL 1 jam) | cukup untuk membuktikan mTLS dan penolakan SVID |
| TLS ke Vector | TLS 1.3 hibrida langsung | relay Rust kecil (`tls-relay`) di namespace jaringan Vector | server TLS Vector 0.63 berhenti di TLS 1.2 |
| Gateway ke Keycloak | TLS hibrida | HTTP di dalam zona Z5 | Keycloak 26 berjalan di JDK 21 yang belum mendukung grup ML-KEM |
| Gateway ke Wazuh dashboard | TLS hibrida | TLS dengan cadangan klasik | dashboard berbasis Node.js tanpa ML-KEM |
| Login otomatis untuk tes | *passkey* perangkat | *virtual authenticator* WebAuthn di Chrome (CDP) | tes tidak boleh butuh interaksi manusia |
| Pendaftaran *passkey* pertama | verifikasi identitas sebelum pendaftaran | pendaftaran pada login pertama | penyederhanaan demo |
| Kebijakan Cedar | Lampiran B proposal | perluasan: entitas Document dan Console, aksi tambahan, `customer-own-orders` dilonggarkan untuk pita baca-saja | SPEC_TEKNIS bagian 8 |

Table: Tabel 3.2 Perbedaan prototipe dan rancangan produksi
