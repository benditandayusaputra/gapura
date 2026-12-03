#!/bin/sh
# Panggil API Ruang Kendali sebagai Anggit (soc-analyst) lewat gateway: konsol.sh METHOD PATH [JSON]
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
docker compose exec -T redteam python -c "
import gapura, json, sys
s = gapura.konsol('anggit')
body = json.loads(sys.argv[3]) if len(sys.argv) > 3 and sys.argv[3] else None
r = s.call(sys.argv[1], gapura.KONSOL + sys.argv[2], json_body=body)
print(r.status_code, r.text)
" "$1" "$2" "${3:-}"
