#!/usr/bin/env python3
# Integrasi Wazuh -> SOAR GAPURA. Dipanggil integratord: <alert_file> <api_key> <hook_url>.
import json
import sys
import urllib.request

alert_file, hook_url = sys.argv[1], sys.argv[3]
with open(alert_file, encoding="utf-8") as f:
    alert = json.load(f)
req = urllib.request.Request(hook_url, data=json.dumps(alert).encode(), method="POST",
                             headers={"content-type": "application/json"})
with urllib.request.urlopen(req, timeout=10) as r:
    r.read()
