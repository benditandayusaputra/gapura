"""S8 Honeytoken memicu respons otomatis (target < 60 detik sampai penolakan pertama)."""
import json
import time
from datetime import datetime

import gapura

S = "S8"
HONEYTOKEN = "DOC-HR-0099"


def ts(s):
    return datetime.fromisoformat(s).timestamp()


def test_s8_honeytoken_to_revocation_under_60s(soc, evidence):
    dimas = gapura.login("dimas")          # penyerang memegang token dan kunci DPoP dari laptop yang terinfeksi
    assert dimas.call("GET", f"{gapura.API}/documents", S).status_code == 200
    r = dimas.call("GET", f"{gapura.API}/documents/{HONEYTOKEN}", S)
    assert r.status_code == 200, "akses honeytoken harus diizinkan (jebakan)"
    trace = r.headers["x-gapura-trace"]
    denied = None
    t_end = time.time() + 75
    while time.time() < t_end:
        time.sleep(1)
        rr = dimas.call("GET", f"{gapura.API}/documents/DOC-HR-0001", S)
        if rr.status_code == 401:
            denied = rr
            break
    assert denied is not None, "penyerang tidak pernah ditolak"
    assert denied.json()["reason"] == "session_revoked"

    ev = lambda **q: gapura.events(soc, scenario=S, limit=2000, **q)
    access = [e for e in ev(trace=trace) if e.get("class") == "authorization"][0]
    detect = [e for e in ev(activity="honeytoken_access")][0]
    alert = gapura.wait_events(soc, lambda e: e["rule"]["id"] == "100100", timeout=30, scenario=S, activity="wazuh_alert")[0]
    steps = sorted(ev(activity="playbook_step"), key=lambda e: e["time"])
    revoked = [e for e in ev(activity="session_revoked")][0]
    # the deny event may still be in the telemetry pipeline when the 401 arrives: wait for it
    first_deny = gapura.wait_events(soc, lambda e: e.get("class") == "authorization", timeout=20,
                                    scenario=S, trace=denied.headers["x-gapura-trace"])[0]
    ledger = gapura.wait_events(soc, lambda e: e.get("ledger", {}).get("ref", {}).get("activity") in ("session_revoked", "playbook_completed"),
                                timeout=20, scenario=S, activity="append")
    t0 = ts(access["time"])
    timeline = [("Penyerang membuka honeytoken (gateway mengizinkan)", access["time"]),
                ("svc-hr mencatat akses honeytoken", detect["time"]),
                ("Wazuh menyalakan aturan 100100 (level 15)", alert["time"])]
    names = {"alert_received": "SOAR menerima alert", "caep_sent": "SOAR mengirim CAEP session-revoked",
             "keycloak_logout": "Keycloak me-logout semua sesi Dimas", "user_quarantined": "Akun Dimas dikarantina"}
    timeline += [(names.get(s["step"]["step"], s["step"]["step"]), s["step"]["time"]) for s in steps]
    timeline.append(("Gateway mencabut sesi (CAEP diterima)", revoked["time"]))
    if ledger:
        timeline.append((f"Langkah respons dicatat ke ledger (blok #{ledger[-1]['ledger']['seq']}, ML-DSA-65)", min(e["time"] for e in ledger)))
    timeline.append(("Permintaan penyerang berikutnya DITOLAK 401", first_deny["time"]))
    timeline.sort(key=lambda x: x[1])
    total = ts(first_deny["time"]) - t0
    out = {"scenario": S, "honeytoken": HONEYTOKEN, "total_s": round(total, 3), "target_s": 60,
           "mttd_s": round(ts(alert["time"]) - t0, 3),
           "steps": [{"langkah": n, "waktu": t, "offset_s": round(ts(t) - t0, 3)} for n, t in timeline]}
    evidence("S8_timeline_runs.json", json.dumps(out, ensure_ascii=False))
    with open(f"{gapura.os.environ.get('BUKTI_DIR', '/bukti')}/log/S8_timeline.json", "w", encoding="utf-8") as f:
        json.dump(out, f, indent=2, ensure_ascii=False)
    assert total < 60, f"respons {total:.1f} detik (target < 60)"
    assert all(s["step"]["ok"] for s in steps), steps
