# GAPURA prototipe. Padanan docker compose tiap perintah ada di README.md.
set shell := ["sh", "-cu"]
set windows-shell := ["sh", "-cu"]
export MSYS_NO_PATHCONV := "1"

default:
    @just --list

# buat CA, SVID, rahasia, kunci, sertifikat Wazuh, image Rust
bootstrap:
    ./scripts/bootstrap.sh

# nyalakan seluruh stack
up:
    GIT_COMMIT=$(git rev-parse --short HEAD) docker compose up -d
    ./scripts/wait-healthy.sh

# matikan stack (volume tetap)
down:
    docker compose down

# up + cek kesehatan + buka Ruang Kendali
demo: up
    ./scripts/wait-healthy.sh
    cmd //c start https://konsol.gapura.localhost/ || true

# kembali ke kondisi awal demo (target < 2 menit)
reset:
    ./scripts/reset.sh

# build ulang binary Rust dan image runtime
build:
    ./scripts/build-rust.sh

# tes unit Rust (kebijakan Cedar, skor risiko, ledger, vektor ACVP ML-DSA-65)
tes-rust:
    ./scripts/cargo.sh test --release --workspace

# jalankan tes satu skenario (S1..S11), JUnit ke bukti/tes/
uji ID:
    docker compose exec -T redteam python -m pytest tests/test_{{lowercase(ID)}}.py -q -p no:cacheprovider --junitxml=/bukti/tes/{{ID}}_$(date +%Y%m%d_%H%M%S).xml

# jalankan semua tes skenario
uji-semua:
    ./scripts/uji-semua.sh

# ulangi semua skenario N kali, masing-masing dari just reset
uji-ulang N="3":
    ./scripts/uji-ulang.sh {{N}}

# benchmark B1 lengkap
bench:
    ./scripts/bench.sh

# rekam sesi event ke recordings/
rekam LABEL:
    ./scripts/konsol.sh POST /api/recordings '{"action":"start","label":"{{LABEL}}"}'

# hentikan rekaman
rekam-stop:
    ./scripts/konsol.sh POST /api/recordings '{"action":"stop"}'

# putar ulang rekaman
putar FILE:
    ./scripts/konsol.sh POST /api/replay '{"file":"{{FILE}}"}'

# demo perusakan ledger (S10): ubah satu keputusan deny menjadi allow langsung di SQLite
rusak-ledger:
    docker compose exec -T ledger gapura-ledger tamper /data/ledger.db

# pengambilan bukti otomatis lengkap
bukti:
    ./scripts/bukti.sh

# bangun laporan DOCX dan PDF
laporan:
    ./scripts/laporan.sh

# verifikasi manifest bukti dan tanda tangan ML-DSA-65
verifikasi-bukti:
    ./scripts/verifikasi-bukti.sh

# verifikasi cosign lalu ganti container layanan (S11)
pasang IMAGE:
    ./scripts/pasang.sh {{IMAGE}}

# cari hex mentah dan kelas warna bawaan Tailwind di web/src
lint-desain:
    ./scripts/lint-desain.sh

# cari kata terlarang dan em dash di UI, dokumen, laporan
lint-teks:
    ./scripts/lint-teks.sh
