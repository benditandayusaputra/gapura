#!/bin/sh
# Bukti S1 dari pcap: handshake publik hibrida, klien klasik ditolak, hop internal gateway ke svc-order.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
OUT=bukti/log/S1_tshark.txt
F="-T fields -E separator=, -e frame.time -e ip.src -e ip.dst -e tls.handshake.type -e tls.handshake.length -e tls.handshake.extensions_key_share_group -e tls.handshake.extensions_key_share_key_exchange_length"
./scripts/handshake.sh S1_publik_hibrida X25519MLKEM768 >/dev/null
./scripts/handshake.sh S1_klien_klasik_ditolak X25519 >/dev/null
# hop internal: tangkap di z3 port 8443 sambil Sari membuka Pesanan saya
docker compose --profile tools run -d --rm --name gapura-pcap-internal --entrypoint tshark pcap \
  -i any -f "tcp port 8443 and net 172.30.3.0/24" -a duration:15 -w /pcap/S1_hop_internal.pcapng >/dev/null 2>&1
sleep 4
docker compose exec -T redteam python -c "
import gapura; s = gapura.login('sari'); print(s.call('GET', gapura.API + '/orders', 'S1').status_code)" >/dev/null
sleep 13
{
  echo "Grup 4588 = 0x11EC = X25519MLKEM768, 29 = X25519. Kolom: waktu, sumber, tujuan, tipe (1 ClientHello, 2 ServerHello), panjang handshake, grup key_share, panjang key_share"
  for f in S1_publik_hibrida S1_klien_klasik_ditolak S1_hop_internal; do
    echo; echo "## $f.pcapng"
    docker compose --profile tools run --rm --entrypoint tshark pcap -r /pcap/$f.pcapng -Y "tls.handshake.type==1 || tls.handshake.type==2 || tls.alert_message" \
      $F -e tls.alert_message.desc 2>/dev/null
  done
  echo; echo "## rincian key_share ClientHello hibrida (tshark -V)"
  docker compose --profile tools run --rm --entrypoint sh pcap -c "tshark -r /pcap/S1_publik_hibrida.pcapng -Y 'tls.handshake.type==1' -V 2>/dev/null | grep -A6 'Extension: key_share' | head -8"
} > $OUT
cat $OUT | head -30
