"""Kumpulkan angka dari berkas bukti untuk menulis laporan (supaya angka di teks sama dengan log).
usage: python laporan/angka.py"""
import glob
import json
import os
import re
import xml.etree.ElementTree as ET

B = "bukti"


def j(p):
    return json.load(open(p, encoding="utf-8")) if os.path.exists(p) else None


out = {}
s8 = j(f"{B}/log/S8_timeline.json")
if s8:
    out["S8"] = {"total_s": s8["total_s"], "mttd_s": s8["mttd_s"], "steps": [(x["langkah"], x["offset_s"], x["waktu"]) for x in s8["steps"]]}
bench = j(f"{B}/bench/summary.json")
if bench:
    out["bench"] = {"agg": [{k: (round(v, 3) if isinstance(v, float) else v) for k, v in a.items()} for a in bench["agg"]],
                    "delta": bench["delta"], "handshake": bench["handshake"], "env": bench["env"], "generated_at": bench["generated_at"]}
tests = {}
for f in sorted(glob.glob(f"{B}/tes/*.xml")):
    r = ET.parse(f).getroot()
    suites = [r] if r.tag == "testsuite" else list(r)
    for s in suites:
        tests[os.path.basename(f)] = {k: s.get(k) for k in ("tests", "failures", "errors", "time", "timestamp")}
out["junit"] = tests
for f in sorted(glob.glob(f"{B}/tes/ulang_*.txt")) + sorted(glob.glob(f"{B}/tes/uji_ulang_*.log")):
    out.setdefault("ulang", {})[os.path.basename(f)] = open(f, encoding="utf-8").read()[-900:]
cap = j(f"{B}/ss/capture_log.json")
if cap:
    out["capture"] = cap
for f in ("S1_openssl.txt", "S1_tshark.txt", "S4_rls.txt", "S4_bola.txt", "S5_attempts.txt", "S6_bands.json", "S7_segmentasi.txt",
          "S9_quarantine.txt", "S10_ledger.txt", "S3_phishing.txt", "S11_cosign.txt"):
    p = f"{B}/log/{f}"
    if os.path.exists(p):
        out[f] = open(p, encoding="utf-8").read()[-1800:]
axe = j(f"{B}/tes/axe_core.json")
if axe:
    out["axe"] = [(a["screen"], a["serious_or_critical"], len(a["violations"])) for a in axe]
print(json.dumps(out, indent=1, ensure_ascii=False))
