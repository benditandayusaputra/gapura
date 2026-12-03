#!/bin/sh
# Pipeline lokal S11: dorong image layanan ke registry lokal lalu tandatangani dengan cosign (kunci lokal,
# tanpa unggahan transparency log karena demo berjalan luring; dicatat di STATUS.md).
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
W="$(pwd -W 2>/dev/null || pwd)"
. ./.env
cosign() { docker run --rm --network container:gapura-registry-1 -e COSIGN_PASSWORD -v "$W/.secrets/cosign":/k -w /k gcr.io/projectsigstore/cosign:v3.1.6 "$@"; }
export COSIGN_PASSWORD
docker compose --profile tools up -d registry >/dev/null 2>&1
mkdir -p .secrets/cosign bukti/kunci
[ -f .secrets/cosign/cosign.key ] || cosign generate-key-pair
cp .secrets/cosign/cosign.pub bukti/kunci/cosign.pub
docker tag gapura/rust:dev localhost:5000/gapura/svc-order:1.0
docker push -q localhost:5000/gapura/svc-order:1.0 >/dev/null
DIGEST=$(docker inspect --format '{{index .RepoDigests 0}}' localhost:5000/gapura/svc-order:1.0 | sed 's/.*@//')
echo "image: localhost:5000/gapura/svc-order@$DIGEST"
cosign sign --yes --key cosign.key --use-signing-config=false --tlog-upload=false localhost:5000/gapura/svc-order@$DIGEST
echo "$DIGEST" > .secrets/cosign/svc-order.digest
