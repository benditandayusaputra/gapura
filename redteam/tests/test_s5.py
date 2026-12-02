"""S5 Token dicuri dan dipakai ulang."""
import gapura

S = "S5"
OWN = "ORD-2026-00101"


def test_s5_token_theft(soc, evidence):
    sari = gapura.login("sari")                         # K1: kunci perangkat Sari
    url = f"{gapura.API}/orders/{OWN}"
    ok = sari.call("GET", url, S)
    assert ok.status_code == 200
    stolen_proof = sari.last_proof                      # permintaan Sari yang tersadap
    stolen = sari.token                                 # malware hanya bisa mencuri token, bukan K1
    attacker = gapura.DpopKey()                         # K2
    c = gapura.http()

    r3 = c.get(url, headers={"authorization": f"DPoP {stolen}", "dpop": attacker.proof("GET", url, stolen), "x-gapura-scenario": S})
    r4 = c.get(url, headers={"authorization": f"Bearer {stolen}", "x-gapura-scenario": S})
    r5 = c.get(url, headers={"authorization": f"DPoP {stolen}", "dpop": stolen_proof, "x-gapura-scenario": S})
    got = [(r.status_code, r.json().get("reason")) for r in (r3, r4, r5)]
    assert got == [(401, "dpop_key_mismatch"), (401, "dpop_missing"), (401, "dpop_replay")], got
    evidence("S5_attempts.txt", "\n".join(f"{n}: HTTP {code} {reason}" for n, (code, reason) in
                                          zip(["kunci DPoP penyerang (K2)", "tanpa bukti DPoP", "replay bukti Sari"], got)))

    # Detection and response: Wazuh 100110 -> SOAR dpop-replay -> CAEP -> gateway revokes Sari's sessions.
    revoked = gapura.wait_events(soc, lambda e: e.get("activity") == "session_revoked"
                                 and 'sari' in str(e.get("actor", {}).get("principal")), timeout=60, scenario=S)
    assert revoked, "CAEP session-revoked untuk Sari tidak tercatat"
    again = sari.call("GET", url, S)
    assert again.status_code == 401 and again.json()["reason"] == "session_revoked", again.text
    alerts = gapura.wait_events(soc, lambda e: e.get("activity") == "wazuh_alert" and e["rule"]["id"] == "100110",
                                timeout=30, scenario=S)
    assert alerts, "aturan Wazuh 100110 tidak menyala"
