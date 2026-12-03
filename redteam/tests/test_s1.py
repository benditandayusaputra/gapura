"""S1 Kanal hibrida pascakuantum."""
import subprocess
import time

import gapura
from conftest import trace_events

S = "S1"


def s_client(host: str, group: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["openssl", "s_client", "-connect", f"{host}:443", "-servername", host, "-groups", group,
         "-CAfile", gapura.CA, "-brief"],
        input="Q\n", capture_output=True, text=True, timeout=20)


def test_s1_hybrid_only_on_api(soc, evidence):
    start = time.strftime("%Y-%m-%dT%H:%M:%S")
    ver = subprocess.run(["openssl", "version"], capture_output=True, text=True).stdout.strip()
    hy = s_client(f"api.{gapura.DOMAIN}", "X25519MLKEM768")
    out_hy = hy.stdout + hy.stderr
    assert "Negotiated TLS1.3 group: X25519MLKEM768" in out_hy, out_hy
    assert "Verification: OK" in out_hy, out_hy
    cl = s_client(f"api.{gapura.DOMAIN}", "X25519")
    out_cl = cl.stdout + cl.stderr
    assert cl.returncode != 0 and "handshake failure" in out_cl, out_cl
    fb = s_client(f"niaga.{gapura.DOMAIN}", "X25519")
    out_fb = fb.stdout + fb.stderr
    assert "Protocol version: TLSv1.3" in out_fb, out_fb
    evidence("S1_openssl.txt",
             f"$ {ver}\n$ openssl s_client -connect api.{gapura.DOMAIN}:443 -groups X25519MLKEM768 -brief\n{out_hy}\n"
             f"$ openssl s_client -connect api.{gapura.DOMAIN}:443 -groups X25519 -brief\n{out_cl}\n"
             f"$ openssl s_client -connect niaga.{gapura.DOMAIN}:443 -groups X25519 -brief\n{out_fb}")
    # Gateway recorded both outcomes.
    failed = gapura.wait_events(soc, lambda e: e.get("activity") == "handshake_failed"
                                and (e.get("resource") or {}).get("id") == f"api.{gapura.DOMAIN}"
                                and e.get("time", "") >= start, timeout=15, **{"class": "tls"})
    assert failed, "event handshake_failed tidak tercatat"
    fallback = gapura.wait_events(soc, lambda e: (e.get("tls") or {}).get("group") == "X25519"
                                  and (e.get("resource") or {}).get("id") == f"niaga.{gapura.DOMAIN}"
                                  and e.get("severity") == "medium" and e.get("time", "") >= start, timeout=15, **{"class": "tls"})
    assert fallback, "event peringatan cadangan klasik tidak tercatat"


def test_s1_internal_hop_hybrid(soc):
    s = gapura.login("sari")
    r = s.call("GET", f"{gapura.API}/orders", S)
    assert r.status_code == 200
    assert r.headers["x-gapura-tls-group"] == "X25519MLKEM768"
    ev = trace_events(soc, r)
    assert ev["tls"]["group"] == "X25519MLKEM768"
    hops = gapura.wait_events(soc, lambda e: e.get("activity") == "internal_hop" and e.get("source") == "svc-order",
                              timeout=15, scenario=S)
    assert hops and all(h["tls"]["group"] == "X25519MLKEM768" for h in hops), hops[:1]
    assert hops[0]["tls"]["version"] == "TLSv1.3"
