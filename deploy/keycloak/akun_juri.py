"""Create demo accounts for judges on a deployed stack: juri1..N (soc-analyst, Ruang Kendali) and
tamu1..N (customer, Nusa Niaga). No credentials: each person enrols a passkey on first login.
Run: python akun_juri.py <keycloak-url> <admin-password> [N]"""
import json
import sys
import urllib.error
import urllib.request

BASE, PW = sys.argv[1], sys.argv[2]
N = int(sys.argv[3]) if len(sys.argv) > 3 else 3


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
    try:
        with urllib.request.urlopen(urllib.request.Request(BASE + path, data=data, method=method, headers=headers)) as r:
            raw = r.read()
            return json.loads(raw) if raw else None
    except urllib.error.HTTPError as e:
        if e.code == 409:  # already exists: keep it (and its passkey)
            return None
        raise


t = call("POST", "/realms/master/protocol/openid-connect/token",
         form={"grant_type": "password", "client_id": "admin-cli", "username": "admin", "password": PW})["access_token"]
A = "/admin/realms/nusaniaga"
for prefix, role, dept in (("juri", "soc-analyst", "Juri (Ruang Kendali)"), ("tamu", "customer", "Pelanggan")):
    rep = call("GET", f"{A}/roles/{role}", token=t)
    for i in range(1, N + 1):
        u = f"{prefix}{i}"
        call("POST", f"{A}/users", {"username": u, "enabled": True, "firstName": prefix.capitalize(), "lastName": str(i),
                                    "email": f"{u}@nusaniaga.example", "emailVerified": True,
                                    "attributes": {"region": ["JKT"], "department": [dept]},
                                    "requiredActions": ["webauthn-register-passwordless"]}, token=t)
        uid = call("GET", f"{A}/users?exact=true&username={u}", token=t)[0]["id"]
        call("POST", f"{A}/users/{uid}/role-mappings/realm", [rep], token=t)
        print(f"{u}: {role}")
