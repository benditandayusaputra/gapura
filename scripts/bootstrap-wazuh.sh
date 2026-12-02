#!/bin/sh
# Wazuh: TLS certificates (official generator) and internal users with bcrypt hashes from .env.
set -e
cd "$(dirname "$0")/.."
W="$(pwd -W 2>/dev/null || pwd)"
. ./.env
mkdir -p .secrets/wazuh-certs .secrets/wazuh
if [ ! -f .secrets/wazuh-certs/root-ca.pem ]; then
  MSYS_NO_PATHCONV=1 docker run --rm -e CERT_TOOL_VERSION=4.14 -v "$W/.secrets/wazuh-certs":/certificates/ \
    -v "$W/deploy/wazuh/certs.yml":/config/certs.yml wazuh/wazuh-certs-generator:0.0.5
fi
hash() {
  MSYS_NO_PATHCONV=1 docker run --rm -e P="$1" --entrypoint bash wazuh/wazuh-indexer:4.14.11 -c \
    'JAVA_HOME=/usr/share/wazuh-indexer/jdk bash /usr/share/wazuh-indexer/plugins/opensearch-security/tools/hash.sh -p "$P" 2>/dev/null | tail -1'
}
if [ ! -f .secrets/wazuh/internal_users.yml ]; then
  A=$(hash "$WAZUH_INDEXER_PASSWORD"); D=$(hash "$WAZUH_DASHBOARD_PASSWORD")
  sed -e "s|@ADMIN_HASH@|$A|" -e "s|@DASHBOARD_HASH@|$D|" deploy/wazuh/internal_users.yml.in > .secrets/wazuh/internal_users.yml
  echo "wazuh internal users created"
fi
