#!/bin/sh
# Bootstrap: build images, create CA + SVIDs + keys, demo secrets. Idempotent.
set -e
cd "$(dirname "$0")/.."
W="$(pwd -W 2>/dev/null || pwd)"
mkdir -p .secrets
./scripts/build-rust.sh
MSYS_NO_PATHCONV=1 docker run --rm -u root -e GAPURA_DOMAIN="${GAPURA_DOMAIN:-gapura.localhost}" -v "$W/.secrets":/secrets gapura/rust:dev pki-tool init /secrets

rnd() { head -c 32 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c "${1:-28}"; }
if [ ! -f .env ]; then
  cat > .env <<EOT
# Rahasia demo, dibuat otomatis oleh just bootstrap. Jangan di-commit.
POSTGRES_PASSWORD=$(rnd)
SVC_ORDER_DB_PASSWORD=$(rnd)
SVC_CUSTOMER_DB_PASSWORD=$(rnd)
SVC_HR_DB_PASSWORD=$(rnd)
COL_KEY=$(rnd 40)
KC_ADMIN_PASSWORD=$(rnd)
SOAR_CLIENT_SECRET=$(rnd 40)
WAZUH_INDEXER_PASSWORD=$(rnd 20)A1.
WAZUH_DASHBOARD_PASSWORD=$(rnd 20)B2.
WAZUH_API_PASSWORD=$(rnd 20)C3.
COSIGN_PASSWORD=$(rnd)
GIT_COMMIT=dev
EOT
  echo "created .env with demo secrets"
fi
[ -x scripts/bootstrap-wazuh.sh ] && ./scripts/bootstrap-wazuh.sh || true
echo "bootstrap selesai"
