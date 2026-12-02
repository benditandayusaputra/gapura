#!/bin/sh
# Tangkap handshake ke api.gapura.localhost dengan grup tertentu: handshake.sh <nama> <grup openssl>
# Menghasilkan bukti/pcap/<nama>.pcapng dan baris ringkasan ukuran ClientHello/ServerHello.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
NAME=$1; GROUP=$2
mkdir -p bukti/pcap
docker compose --profile tools run -d --rm --name gapura-pcap-$NAME --entrypoint tshark pcap \
  -i eth2 -f "tcp port 443 and host 172.30.1.66" -a duration:12 -w /pcap/$NAME.pcapng >/dev/null 2>&1
sleep 4
docker compose exec -T redteam sh -c "echo Q | openssl s_client -connect api.gapura.localhost:443 -servername api.gapura.localhost -groups $GROUP -CAfile /run/pki/browser-ca.crt -brief" >/dev/null 2>&1
sleep 10
docker compose --profile tools run --rm --entrypoint tshark pcap -r /pcap/$NAME.pcapng -Y "tls.handshake.type==1 || tls.handshake.type==2" \
  -T fields -E separator=, -e tls.handshake.type -e tls.handshake.length -e tls.handshake.extensions_key_share_group -e tls.handshake.extensions_key_share_key_exchange_length 2>/dev/null
