# BAB 9 Keterbatasan

Daftar berikut adalah hal yang belum dibuktikan prototipe, atau dibuktikan dengan penyederhanaan. Setiap butir juga tercatat di `STATUS.md`.

1. **Satu laptop untuk semua komponen.** Gateway, layanan, basis data, SIEM, browser, dan k6 berbagi CPU dan RAM yang sama. Angka latensi absolut tidak mewakili produksi; yang bermakna adalah selisih antara profil baseline dan GAPURA yang diukur di kondisi sama.
2. **Sertifikat TLS masih ECDSA.** Pertukaran kunci sudah hibrida pascakuantum, tetapi autentikasi server dan SVID masih ECDSA P-256. PKI ganda ML-DSA-65 adalah peta jalan produksi.
3. **Tiga hop belum hibrida.** Gateway ke Keycloak (HTTP di dalam Z5, karena JDK 21 belum mendukung ML-KEM di TLS), gateway ke Wazuh dashboard (TLS klasik, Node.js tanpa ML-KEM), dan jalur Vector ke Wazuh manager (syslog TCP di dalam Z5). Jalur publik, antarlayanan, basis data, dan masuknya telemetri ke Vector sudah hibrida.
4. **Server TLS Vector.** Vector 0.63 hanya menawarkan TLS 1.2 sebagai server, sehingga ditambahkan relay Rust di namespace jaringannya. Di produksi, pengumpul telemetri harus mendukung TLS 1.3 hibrida langsung.
5. **Sinyal perangkat dan intelijen ancaman disimulasikan.** Postur MDM dan daftar IOC berasal dari panel Sinyal berlabel simulasi, bukan dari MDM/EDR atau umpan MISP sungguhan.
6. **Identitas beban kerja disederhanakan.** SVID diterbitkan `pki-tool` dari CA internal, bukan SPIRE dengan atestasi node dan beban kerja. Vector memakai SVID 24 jam karena tidak bisa memuat ulang sertifikat tanpa restart.
7. **Login otomatis memakai virtual authenticator.** Tes otomatis memakai *virtual authenticator* WebAuthn di Chrome. Kunci DPoP tes dipegang *harness*, bukan WebCrypto yang tidak dapat diekspor. Login dengan Windows Hello asli belum direkam di versi ini (butir 11).
8. **Pendaftaran passkey pertama tanpa verifikasi identitas.** Pengguna demo dibuat tanpa kredensial dan mendaftarkan *passkey* saat login pertama.
9. **Skor risiko adalah aturan awal.** Bobot dan aturan sinyal mengikuti proposal dan belum dikalibrasi dengan data UEBA nyata.
10. **Pemetaan ATT&CK diverifikasi terhadap basis data MITRE bawaan Wazuh 4.14.11** (data terakhir 2023, setara ATT&CK v13). Label taktik *Defense Impairment* mengikuti proposal; di basis data Wazuh teknik T1562.001 masih berada di taktik Defense Evasion.
11. **Bukti manual belum ada di versi laporan ini.** Screenshot yang harus diambil langsung oleh presenter, yaitu Docker Desktop atau Task Manager (SS-03), uji luring dengan Wi-Fi mati (SS-04), panel Security Chrome DevTools (SS-05), Wireshark (SS-07), dan dialog Windows Hello (SS-08), belum direkam. Klaim yang sama sudah dibuktikan otomatis: grup TLS lewat openssl, tshark, dan Chrome yang dikendalikan Playwright; login *passkey* lewat *virtual authenticator*. Uji luring dan login Windows Hello asli dijadwalkan pada sesi manual bersama presenter.
12. **Satu putaran tes gagal karena harness.** Putaran pertama tiga putaran gagal di S3 karena tes memeriksa pita halaman sebelum SPA selesai dimuat. Kondisi yang diuji tidak diubah; tes diberi penantian elemen dan tiga putaran diulang dengan hasil lulus semua. Log putaran yang gagal tetap disimpan di `bukti/tes/`.
13. **Tidak ada HSM, Kubernetes, Istio, NGFW, SD-WAN, PAM, dan situs DR.** Komponen ini ditampilkan sebagai "di luar cakupan prototipe".
