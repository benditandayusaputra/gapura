"""S2 Login passkey dan akses sah."""
import gapura
from conftest import trace_events

S = "S2"


def test_s2_passkey_login_and_allow(soc, evidence):
    s = gapura.login("sari", scenario=S)
    c = s.claims
    assert c["cnf"]["jkt"] == s.key.jkt, "token tidak terikat ke kunci DPoP"
    assert "gapura-api" in c["aud"] and c["azp"] == "niaga-web"
    r = s.call("GET", f"{gapura.API}/orders", S)
    assert r.status_code == 200, r.text
    orders = r.json()["orders"]
    assert orders and all(o["customer"] == "sari" for o in orders)
    ev = trace_events(soc, r)
    assert ev["decision"] == "allow"
    assert ev["policy"] == ["customer-own-orders"]
    risk = ev["risk"]
    assert risk["r"] < 40 and {"identity", "device", "behavior", "threat"} <= set(risk)
    assert ev["actor"]["dpop_jkt"] == s.key.jkt
    lat = ev["latency_us"]
    for stage in ("jwt", "dpop", "risk", "cedar", "upstream", "total"):
        assert stage in lat, lat
    evidence("S2_decision.json", __import__("json").dumps(ev, indent=2, ensure_ascii=False))
