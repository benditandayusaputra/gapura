"""S4 BOLA: membaca order orang lain."""
import gapura
from conftest import trace_events

S = "S4"
BUDI = "ORD-2026-00107"          # milik Budi
OTHERS = ["ORD-2026-00108", "ORD-2026-00113", "ORD-2026-00120"]  # milik Budi dan pelanggan lain
OWN = "ORD-2026-00101"           # milik Sari


def test_s4_bola_denied_by_cedar(soc, evidence):
    s = gapura.login("sari")
    assert s.call("GET", f"{gapura.API}/orders/{OWN}", S).status_code == 200
    lines = []
    for oid in [BUDI] + OTHERS:
        r = s.call("GET", f"{gapura.API}/orders/{oid}", S)
        assert r.status_code == 403, (oid, r.status_code, r.text)
        assert r.json()["message"] == "Anda tidak punya akses ke pesanan ini."
        ev = trace_events(soc, r)
        assert ev["decision"] == "deny"
        assert ev["policy"] == ["customer-own-orders (tidak cocok)"]
        assert ev["resource"]["owner"] != 'Customer::"sari"'
        lines.append(f"{oid} owner={ev['resource']['owner']} -> 403 {ev['policy'][0]} R={ev['risk']['r']} B={ev['risk']['behavior']}")
    evidence("S4_bola.txt", "\n".join(lines))


def test_s4_rls_second_layer(soc, evidence):
    other = soc.call("POST", f"{gapura.KONSOL}/api/sim/svc-order/rls-probe", S,
                     json_body={"principal": "sari", "order_id": BUDI, "scenario": S}).json()
    own = soc.call("POST", f"{gapura.KONSOL}/api/sim/svc-order/rls-probe", S,
                   json_body={"principal": "sari", "order_id": OWN, "scenario": S}).json()
    assert other["rows"] == 0, other
    assert own["rows"] == 1, own
    assert other["db_role"] == "svc_order"
    evidence("S4_rls.txt", f"peran basis data: {other['db_role']}\n{other['sql']}\n"
             f"app.principal_id=sari, order {BUDI} (milik Budi): {other['rows']} baris\n"
             f"app.principal_id=sari, order {OWN} (milik Sari): {own['rows']} baris")


def test_s4_enumeration_alert(soc):
    alerts = gapura.wait_events(soc, lambda e: e.get("activity") == "wazuh_alert" and e["rule"]["id"] == "100120",
                                timeout=60, scenario=S)
    assert alerts, "aturan Wazuh 100120 tidak menyala"
    assert int(alerts[0]["rule"]["level"]) == 8
