#!/bin/sh
# Semua tes skenario dalam satu putaran pytest (urut S1..S11), JUnit ke bukti/tes/.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
STAMP=$(date +%Y%m%d_%H%M%S)
# S11: demo rantai pasok (cosign) dijalankan dari host karena butuh registry dan Docker; tesnya memeriksa jejak event.
PASANG_DRY=1 ./scripts/s11.sh >/dev/null 2>&1
TESTS=$(cd redteam && ls tests/test_s*.py | sort -V | tr '\n' ' ')
docker compose exec -T redteam python -m pytest $TESTS -q -p no:cacheprovider -o junit_suite_name="gapura-$STAMP" \
  --junitxml=/bukti/tes/semua_$STAMP.xml
