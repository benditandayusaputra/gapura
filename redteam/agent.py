"""redteam-agent: small HTTP endpoint on z1 that runs one scenario's tests for the runner in
console-api. POST /run/<ID> -> {"passed": bool, ...}. Only scenario IDs from the fixed list."""
import json
import os
import re
import subprocess
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

BUKTI = os.environ.get("BUKTI_DIR", "/bukti")
IDS = {f"S{i}" for i in range(1, 12)}


class H(BaseHTTPRequestHandler):
    def _send(self, code, obj):
        body = json.dumps(obj, ensure_ascii=False).encode()
        self.send_response(code)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        self._send(200, {"ok": True}) if self.path == "/healthz" else self._send(404, {})

    def do_POST(self):
        m = re.fullmatch(r"/run/(S\d+)", self.path)
        if not m or m.group(1) not in IDS:
            return self._send(404, {"error": "skenario tidak dikenal"})
        sid = m.group(1)
        test = f"tests/test_{sid.lower()}.py"
        if not os.path.exists(test):
            return self._send(200, {"passed": False, "error": f"{test} belum ada"})
        os.makedirs(f"{BUKTI}/tes", exist_ok=True)
        junit = f"{BUKTI}/tes/{sid}_{time.strftime('%Y%m%d_%H%M%S')}.xml"
        t0 = time.time()
        p = subprocess.run(["python", "-m", "pytest", test, "-q", "-p", "no:cacheprovider", f"--junitxml={junit}"],
                           capture_output=True, text=True, timeout=600)
        out = (p.stdout + p.stderr).strip().splitlines()
        self._send(200, {"passed": p.returncode == 0, "returncode": p.returncode, "duration_s": round(time.time() - t0, 2),
                         "summary": out[-1] if out else "", "junit": os.path.basename(junit), "output": out[-40:]})

    def log_message(self, *a):
        pass


if __name__ == "__main__":
    ThreadingHTTPServer(("0.0.0.0", 8099), H).serve_forever()
