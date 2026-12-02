"""S9 Agen telemetri dimatikan (Defense Impairment)."""
import gapura

S = "S9"


def test_s9_heartbeat_loss_quarantine(soc, evidence):
    try:
        r = soc.call("POST", f"{gapura.KONSOL}/api/sim/svc-hr/pause", S)
        assert r.status_code == 200, r.text
        missing = gapura.wait_events(soc, lambda e: e.get("activity") == "heartbeat_missing"
                                     and e.get("resource", {}).get("id") == "svc-hr", timeout=45)
        assert missing, "watchdog tidak mendeteksi heartbeat hilang"
        assert missing[0]["heartbeat"]["silent_s"] > 15
        alert = gapura.wait_events(soc, lambda e: e.get("activity") == "wazuh_alert" and e["rule"]["id"] == "100140", timeout=30)
        assert alert, "aturan Wazuh 100140 tidak menyala"
        q = gapura.wait_events(soc, lambda e: e.get("activity") == "service_quarantined"
                               and e.get("resource", {}).get("id") == "svc-hr", timeout=30)
        assert q, "svc-hr tidak dikarantina"
        rr = soc.call("GET", f"{gapura.API}/documents", S)
        assert rr.status_code == 503 and rr.json()["error"] == "quarantined", rr.text
        evidence("S9_quarantine.txt", f"heartbeat hilang: {missing[0]['time']} ({missing[0]['detail']})\n"
                 f"Wazuh 100140: {alert[0]['time']}\nkarantina: {q[0]['time']}\nGET /documents -> {rr.status_code} {rr.json()['message']}")
    finally:
        soc.call("POST", f"{gapura.KONSOL}/api/sim/svc-hr/resume", S)
        soc.call("POST", f"{gapura.KONSOL}/api/quarantine/release", S, json_body={"service": "svc-hr"})
