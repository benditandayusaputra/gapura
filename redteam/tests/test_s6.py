"""S6 Risiko adaptif: pita 40/60/80 dengan sinyal yang berubah (sinyal berlabel simulasi)."""
import json
import os

import gapura
from conftest import trace_events

S = "S6"
ATTACKER_IP = os.environ.get("REDTEAM_IP", "172.30.1.66")
ORIGINAL_IOC = ["198.51.100.23", "203.0.113.45"]


def signals(soc, body):
    r = soc.call("POST", f"{gapura.KONSOL}/api/signals", S, json_body=body)
    assert r.status_code == 200, r.text
    return r.json()


def test_s6_bands_40_60_80(soc, evidence):
    log = []

    def step(label, resp, expect_status, expect_decision=None):
        ev = trace_events(soc, resp)
        risk = ev["risk"]
        log.append({"langkah": label, "http": resp.status_code, "keputusan": ev["decision"], "R": risk["r"],
                    "I": risk["identity"], "P": risk["device"], "B": risk["behavior"], "A": risk["threat"],
                    "kebijakan": ev.get("policy"), "waktu": ev["time"]})
        assert resp.status_code == expect_status, (label, resp.status_code, resp.text)
        if expect_decision:
            assert ev["decision"] == expect_decision, (label, ev["decision"], risk)
        return ev

    try:
        maya = gapura.login("maya")
        apv = maya.call("POST", f"{gapura.API}/approvals", S, json_body={"requester": "tono", "region": "ALL"})
        assert apv.status_code == 201, apv.text
        approval = apv.json()["id"]
        export = {"approval_id": approval, "region": "ALL"}

        k1 = gapura.DpopKey()
        tono = gapura.login("tono", key=k1)
        ev = step("1 ekspor dari perangkat terkelola", tono.call("POST", f"{gapura.API}/customers/export", S, json_body=export), 200, "allow")
        assert ev["risk"]["r"] < 40

        signals(soc, {"posture": {"tono": "unmanaged"}})                       # 2 MDM: tidak terkelola
        signals(soc, {"ioc": ORIGINAL_IOC + [ATTACKER_IP]})                    # 3 IOC (simulasi MISP)
        r = tono.call("POST", f"{gapura.API}/customers/export", S, json_body=export)
        ev = step("3 IP masuk daftar IOC, ekspor", r, 401, "step_up")
        assert 40 <= ev["risk"]["r"] < 60, ev["risk"]
        assert 'insufficient_user_authentication' in r.headers["www-authenticate"]
        assert 'acr_values="gapura:passkey-stepup"' in r.headers["www-authenticate"]

        tono = gapura.login("tono", key=k1, prompt_login=True)                 # 4 step-up passkey
        ev = step("4 setelah step-up passkey, ekspor", tono.call("POST", f"{gapura.API}/customers/export", S, json_body=export), 200, "allow")
        assert 40 <= ev["risk"]["r"] < 60

        k3 = gapura.DpopKey()                                                  # 5 kunci DPoP baru + enumerasi
        tono = gapura.login("tono", key=k3)
        for i in range(110):
            tono.call("GET", f"{gapura.API}/customers/CUS-{(i % 498) + 1:05d}", S)
        ev = step("5 kunci baru dan enumerasi, ekspor", tono.call("POST", f"{gapura.API}/customers/export", S, json_body=export), 403, "read_only")
        assert 60 <= ev["risk"]["r"] < 80, ev["risk"]
        step("5 baca data pelanggan", tono.call("GET", f"{gapura.API}/customers/CUS-00042", S), 200, "allow")

        attacker = gapura.DpopKey()                                            # 6 token Tono dicoba dari kunci lain
        for _ in range(2):
            assert tono.call("GET", f"{gapura.API}/customers/CUS-00042", S, key=attacker).status_code == 401
        ev = step("6 setelah token dicoba kunci lain, baca", tono.call("GET", f"{gapura.API}/customers/CUS-00042", S), 403, "deny")
        assert ev["risk"]["r"] >= 80 and "deny-high-risk" in ev["policy"], ev["risk"]
        revoked = gapura.wait_events(soc, lambda e: e.get("activity") == "session_revoked"
                                     and 'tono' in str(e.get("actor", {}).get("principal")), timeout=60, scenario=S)
        assert revoked, "CAEP untuk Tono tidak tercatat"
        r = tono.call("GET", f"{gapura.API}/customers/CUS-00042", S)
        assert r.status_code == 401 and r.json()["reason"] == "session_revoked"
        log.append({"langkah": "6 sesi dicabut lewat CAEP", "http": 401, "keputusan": "session_revoked", "waktu": revoked[0]["time"]})
    finally:
        signals(soc, {"posture": {"tono": "managed_compliant"}, "ioc": ORIGINAL_IOC})
        evidence("S6_bands.json", json.dumps(log, indent=2, ensure_ascii=False))
