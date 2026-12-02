"""Olah hasil mentah benchmark menjadi bukti/bench/summary.json (dibaca layar Kinerja dan laporan)."""
import glob
import gzip
import json
import os
import re
import statistics
import subprocess
import sys
from collections import defaultdict
from datetime import datetime, timezone, timedelta

OUT = sys.argv[1] if len(sys.argv) > 1 else "bukti/bench"
RAW = os.path.join(OUT, "raw")
WIB = timezone(timedelta(hours=7))
cfg = json.load(open(os.path.join(RAW, "config.json")))


def secs(s):
    return int(s.rstrip("s"))


def pct(xs, q):
    xs = sorted(xs)
    if not xs:
        return None
    k = (len(xs) - 1) * q
    f = int(k)
    return xs[f] + (xs[min(f + 1, len(xs) - 1)] - xs[f]) * (k - f)


def points(path):
    """measure-phase request durations from k6 JSON output, with per-second buckets."""
    durs, per_sec, t0, fails, n = [], defaultdict(list), None, 0, 0
    with gzip.open(path, "rt") as f:
        for line in f:
            if '"Point"' not in line:
                continue
            p = json.loads(line)
            tags = p["data"].get("tags", {})
            if tags.get("phase") != "measure":
                continue
            if p["metric"] == "http_req_duration":
                ts = re.sub(r"\.(\d+)", lambda m: "." + (m.group(1) + "000000")[:6], p["data"]["time"]).replace("Z", "+00:00")
                t = datetime.fromisoformat(ts).timestamp()
                t0 = t if t0 is None else min(t0, t)
                durs.append((t, p["data"]["value"]))
            elif p["metric"] == "http_req_failed":
                n += 1
                fails += p["data"]["value"]
    for t, v in durs:
        per_sec[int(t - t0)].append(v)
    return [v for _, v in durs], per_sec, (100.0 * fails / n if n else 0.0)


def stats(path):
    cpu, mem = [], []
    for line in open(path, encoding="utf-8", errors="ignore"):
        m = re.match(r"([\d.]+)%\s+([\d.]+)(MiB|GiB|KiB)", line.strip())
        if m:
            cpu.append(float(m.group(1)))
            mem.append(float(m.group(2)) * {"MiB": 1.048576, "GiB": 1073.741824, "KiB": 0.001024}[m.group(3)])
    # first lines belong to warm-up; use the rest
    skip = secs(cfg["warmup"])
    return (statistics.mean(cpu[skip:]) if len(cpu) > skip else None, max(mem) if mem else None)


runs, series = [], []
for summ in sorted(glob.glob(os.path.join(RAW, "*_summary.json"))):
    tag = os.path.basename(summ).replace("_summary.json", "")
    profile, conn, rep = tag.split("_")
    durs, per_sec, err = points(os.path.join(RAW, f"{tag}_points.json.gz"))
    cpu, mem = stats(os.path.join(RAW, f"{tag}_stats.txt"))
    measure_s = secs(cfg["duration"])
    runs.append({"profile": profile, "conn": conn, "rep": int(rep), "requests": len(durs),
                 "p50_ms": pct(durs, 0.50), "p95_ms": pct(durs, 0.95), "p99_ms": pct(durs, 0.99),
                 "avg_ms": statistics.mean(durs) if durs else None, "rps": len(durs) / measure_s,
                 "errors_pct": err, "cpu_pct": cpu, "mem_mb": mem})
    if rep == "1":
        series.append({"profile": profile, "conn": conn,
                       "points": [{"t": t, "p95_ms": pct(v, 0.95)} for t, v in sorted(per_sec.items()) if t < measure_s]})

agg = []
for profile in ("baseline", "gapura"):
    for conn in ("reuse", "new"):
        rs = [r for r in runs if r["profile"] == profile and r["conn"] == conn]
        if not rs:
            continue
        med = lambda k: statistics.median([r[k] for r in rs if r[k] is not None]) if any(r[k] is not None for r in rs) else None
        agg.append({"profile": profile, "conn": conn, "reps": len(rs), **{k: med(k) for k in
                    ("p50_ms", "p95_ms", "p99_ms", "rps", "errors_pct", "cpu_pct", "mem_mb")},
                    "p95_each_ms": [r["p95_ms"] for r in sorted(rs, key=lambda r: r["rep"])]})

delta = []
for conn in ("reuse", "new"):
    b = next((a for a in agg if a["profile"] == "baseline" and a["conn"] == conn), None)
    g = next((a for a in agg if a["profile"] == "gapura" and a["conn"] == conn), None)
    if b and g:
        d = g["p95_ms"] - b["p95_ms"]
        delta.append({"conn": conn, "p95_delta_ms": d, "target_ms": 10, "met": d <= 10})


def hs(path):
    rows = [l.strip().split(",") for l in open(path) if l.strip()]
    ch = next((int(r[1]) for r in rows if r[0] == "1"), None)
    sh = next((int(r[1]) for r in rows if r[0] == "2"), None)
    return {"client_hello": ch, "server_hello": sh, "key_share_client": next((int(r[3]) for r in rows if r[0] == "1"), None),
            "key_share_server": next((int(r[3]) for r in rows if r[0] == "2"), None)}


handshake = None
hb, hg = os.path.join(RAW, "handshake_baseline.csv"), os.path.join(RAW, "handshake_gapura.csv")
if os.path.exists(hb) and os.path.exists(hg):
    b, g = hs(hb), hs(hg)
    handshake = {"baseline": b, "gapura": g, "delta_client": g["client_hello"] - b["client_hello"],
                 "delta_server": g["server_hello"] - b["server_hello"],
                 "delta_bytes": g["client_hello"] + g["server_hello"] - b["client_hello"] - b["server_hello"],
                 "proposal_bytes": 2272, "unit": "panjang pesan handshake TLS (byte), tshark"}

stages = None
gm = os.path.join(OUT, "gateway_metrics.txt")
if os.path.exists(gm):
    acc = {}
    for line in open(gm):
        m = re.match(r'gapura_stage_(us_sum|count)\{stage="(\w+)"\} (\d+)', line)
        if m:
            acc.setdefault(m.group(2), {})[m.group(1)] = int(m.group(3))
    stages = {k: round(v["us_sum"] / v["count"] / 1000, 3) for k, v in acc.items() if v.get("count")}
    stages["controls"] = round(sum(stages.get(k, 0) for k in ("jwt", "dpop", "pip", "risk", "cedar")), 3)
    stages["requests"] = acc.get("total", {}).get("count")

try:
    cpu = subprocess.run(["powershell", "-NoProfile", "-Command", "(Get-CimInstance Win32_Processor).Name"], capture_output=True, text=True).stdout.strip()
    ram = subprocess.run(["powershell", "-NoProfile", "-Command", "[math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory/1GB,1)"], capture_output=True, text=True).stdout.strip()
    containers = len(subprocess.run(["docker", "compose", "ps", "-q"], capture_output=True, text=True).stdout.split())
except Exception:
    cpu, ram, containers = "-", "-", 0

out = {"generated_at": datetime.now(WIB).isoformat(timespec="seconds"), "tool": "k6 1.8.3 (Go crypto/tls, bukti DPoP ES256 per permintaan lewat WebCrypto)",
       "config": {"rate": cfg["rate"], "warmup_s": secs(cfg["warmup"]), "duration_s": secs(cfg["duration"]), "repeats": cfg["repeats"],
                  "target": cfg["target"]},
       "env": {"cpu": cpu, "ram": f"{ram} GB".replace(".", ","), "containers": containers},
       "runs": runs, "agg": agg, "delta": delta, "series": series, "handshake": handshake, "gateway_stages_ms": stages}
json.dump(out, open(os.path.join(OUT, "summary.json"), "w"), indent=2, ensure_ascii=False)
print(json.dumps({"agg": agg, "delta": delta, "handshake": handshake}, indent=1, ensure_ascii=False))
