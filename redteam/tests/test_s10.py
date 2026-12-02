"""S10 Ledger dirusak."""
import gapura

S = "S10"


def test_s10_ledger_tamper_detected(soc, evidence):
    # Make sure there is at least one deny decision in the chain.
    s = gapura.login("budi")
    assert s.call("GET", f"{gapura.API}/orders/ORD-2026-00101", S).status_code == 403
    gapura.wait_events(soc, lambda e: e.get("activity") == "append", timeout=20, scenario=S)
    before = soc.call("GET", f"{gapura.KONSOL}/api/ledger/verify", S).json()
    assert before["ok"] is True and before["blocks"] > 0, before
    assert before["alg"] == "ML-DSA-65"
    t = soc.call("POST", f"{gapura.KONSOL}/api/sim/ledger/tamper", S).json()
    seq = t["tampered"]
    after = soc.call("GET", f"{gapura.KONSOL}/api/ledger/verify", S).json()
    assert after["ok"] is False and after["first_bad"] == seq, after
    alert = gapura.wait_events(soc, lambda e: e.get("activity") == "wazuh_alert" and e["rule"]["id"] == "100150", timeout=30)
    assert alert, "aturan Wazuh 100150 tidak menyala"
    evidence("S10_ledger.txt", f"sebelum: {before}\nblok dirusak: #{seq}\nsesudah: {after}\nWazuh 100150: {alert[0]['time']}")
