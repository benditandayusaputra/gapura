"""S7 Gerak lateral dan segmentasi."""
import socket

import gapura

S = "S7"
TARGETS = [("postgres", 5432), ("svc-hr", 8443), ("keycloak", 8080), ("172.30.4.10", 5432), ("172.30.3.13", 8443), ("172.30.5.20", 8080)]


def probe(host, port):
    try:
        with socket.create_connection((host, port), timeout=3):
            return "TERHUBUNG"
    except socket.gaierror:
        return "nama tidak terselesaikan"
    except (TimeoutError, socket.timeout):
        return "timeout (tidak ada rute)"
    except OSError as e:
        return f"gagal: {e.strerror or e}"


def test_s7_z1_cannot_reach_internal(soc, evidence):
    results = {f"{h}:{p}": probe(h, p) for h, p in TARGETS}
    lines = [f"{k:22} {v}" for k, v in results.items()]
    evidence("S7_segmentasi.txt", "Dari container penyerang (z1-internet, 172.30.1.66):\n" + "\n".join(lines))
    soc.call("POST", f"{gapura.KONSOL}/api/observe", S, json_body={
        "scenario": S, "severity": "info", "decision": "deny",
        "detail": "penyerang di Z1 mencoba menjangkau layanan internal: " + "; ".join(lines),
        "probes": results, "attack": {"mitre": "T1021", "tactic": "TA0008 Lateral Movement"}})
    assert all(v != "TERHUBUNG" for v in results.values()), results
    gw = probe(f"api.{gapura.DOMAIN}", 443)
    assert gw == "TERHUBUNG", "gateway harus satu-satunya yang terjangkau"


def test_s7_mtls_peer_rejected(soc):
    r = soc.call("POST", f"{gapura.KONSOL}/api/sim/svc-order/lateral", S).json()
    assert r["succeeded"] is False, r
    rej = gapura.wait_events(soc, lambda e: e.get("activity") == "mtls_peer_rejected" and e.get("source") == "svc-hr"
                             and "svc-order" in str(e.get("actor", {}).get("spiffe")), timeout=20)
    assert rej, "svc-hr tidak mencatat penolakan mTLS"
