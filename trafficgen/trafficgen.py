"""Generator trafik persona. Setiap persona masuk dengan passkey (virtual authenticator) dan kunci
DPoP sendiri, sehingga trafik melewati semua kontrol GAPURA. Laju bawaan 5 permintaan per detik,
mulai dalam keadaan dijeda. Kendali: POST /control {"rate": n, "paused": bool}, GET /status."""
import json
import random
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

sys.path.insert(0, "/redteam")
import gapura  # noqa: E402

API = gapura.API
STATE = {"rate": 5.0, "paused": True, "sent": 0, "errors": 0, "by_status": {}, "personas": {}}
LOCK = threading.Lock()
rnd = random.Random(7)  # deterministic persona schedule (business traffic, not display data)

OWN = {"sari": [f"ORD-2026-{n:05d}" for n in range(101, 107)], "budi": [f"ORD-2026-{n:05d}" for n in range(107, 113)]}
PRODUCTS = [("Kopi arabika Gayo 500 g", 145000), ("Teh hijau celup 100 kantong", 48000), ("Setrika uap", 289000)]


def persona_requests(user):
    if user in ("sari", "budi"):
        if rnd.random() < 0.1:
            p = rnd.choice(PRODUCTS)
            return "POST", f"{API}/orders", {"items": [{"product": p[0], "qty": 1, "price": p[1]}]}
        return "GET", rnd.choice([f"{API}/orders", f"{API}/orders/{rnd.choice(OWN[user])}"]), None
    if user == "rina":
        return "GET", rnd.choice([f"{API}/customers?region=YOG&limit=20", f"{API}/customers/CUS-{rnd.choice([1, 5, 9, 13]):05d}"]), None
    if user == "dimas":
        return "GET", rnd.choice([f"{API}/documents", f"{API}/documents/DOC-HR-000{rnd.randint(1, 8)}"]), None
    return "GET", f"{API}/customers?region={rnd.choice(['JKT', 'YOG', 'SBY', 'MKS'])}&limit=10", None


SESSIONS = {}


def session(user):
    s = SESSIONS.get(user)
    if s and gapura.jwt_claims(s.token)["exp"] - time.time() > 30:
        return s
    try:
        if s and s.refresh:
            s.refresh_token()
            return s
    except Exception:
        pass
    s = gapura.login(user)
    SESSIONS[user] = s
    return s


def loop():
    users = ["sari", "budi", "rina", "dimas", "tono"]
    while True:
        with LOCK:
            paused, rate = STATE["paused"], max(0.2, STATE["rate"])
        if paused:
            time.sleep(0.5)
            continue
        user = rnd.choice(users)
        try:
            m, url, body = persona_requests(user)
            r = session(user).call(m, url, None, json_body=body)
            code = str(r.status_code)
            if r.status_code == 401:
                SESSIONS.pop(user, None)
        except Exception as e:  # persona might be quarantined or revoked: keep going
            code = "error"
            SESSIONS.pop(user, None)
            print("trafficgen:", user, e, flush=True)
        with LOCK:
            STATE["sent"] += 1
            STATE["by_status"][code] = STATE["by_status"].get(code, 0) + 1
            STATE["personas"][user] = STATE["personas"].get(user, 0) + 1
        time.sleep(1.0 / rate)


class H(BaseHTTPRequestHandler):
    def _send(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.end_headers()
        self.wfile.write(b)

    def do_GET(self):
        with LOCK:
            self._send({"ok": True} if self.path == "/healthz" else dict(STATE))

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("content-length", 0))) or b"{}")
        with LOCK:
            if "rate" in body:
                STATE["rate"] = float(max(0.2, min(50, float(body["rate"]))))
            if "paused" in body:
                STATE["paused"] = bool(body["paused"])
            self._send(dict(STATE))

    def log_message(self, *a):
        pass


if __name__ == "__main__":
    threading.Thread(target=loop, daemon=True).start()
    ThreadingHTTPServer(("0.0.0.0", 8098), H).serve_forever()
