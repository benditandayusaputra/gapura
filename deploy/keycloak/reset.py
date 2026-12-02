"""Reset realm nusaniaga to the demo start state without deleting enrolled passkeys:
enable all demo users, clear the SOAR quarantine marker, log out every session."""
import json
import sys
import urllib.request

BASE, PW = sys.argv[1], sys.argv[2]


def call(method, path, body=None, form=None, token=None):
    data, headers = None, {}
    if form:
        data = "&".join(f"{k}={urllib.request.quote(v)}" for k, v in form.items()).encode()
        headers["content-type"] = "application/x-www-form-urlencoded"
    elif body is not None:
        data = json.dumps(body).encode()
        headers["content-type"] = "application/json"
    if token:
        headers["authorization"] = "Bearer " + token
    with urllib.request.urlopen(urllib.request.Request(BASE + path, data=data, method=method, headers=headers)) as r:
        raw = r.read()
        return json.loads(raw) if raw else None


t = call("POST", "/realms/master/protocol/openid-connect/token",
         form={"grant_type": "password", "client_id": "admin-cli", "username": "admin", "password": PW})["access_token"]
A = "/admin/realms/nusaniaga"
fixed = 0
for u in call("GET", f"{A}/users?max=100", token=t):
    if u["username"].startswith("service-account"):
        continue
    attrs = u.get("attributes") or {}
    if not u["enabled"] or "gapura_quarantine" in attrs:
        attrs.pop("gapura_quarantine", None)
        u["attributes"] = attrs
        u["enabled"] = True
        call("PUT", f"{A}/users/{u['id']}", u, token=t)
        fixed += 1
call("POST", f"{A}/logout-all", token=t)
print(f"keycloak: {fixed} akun dipulihkan, semua sesi di-logout (passkey tetap)")
