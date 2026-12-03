"""Realm nusaniaga as code: configures a fresh Keycloak through the Admin REST API, then
writes deploy/keycloak/realm/nusaniaga.json (partial export + users) for --import-realm.

Run: python configure.py <keycloak-url> <admin-password> <out-json>
All users are fictitious. No credentials are created: every user enrols a passkey on first login.
"""
import json
import sys
import urllib.error
import urllib.request

BASE, ADMIN_PW, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
R = "nusaniaga"
TOKEN = None


def call(method, path, body=None, form=None, ok=(200, 201, 204, 409)):
    url = BASE + path
    headers = {}
    data = None
    if form is not None:
        data = "&".join(f"{k}={urllib.request.quote(v)}" for k, v in form.items()).encode()
        headers["content-type"] = "application/x-www-form-urlencoded"
    elif body is not None:
        data = json.dumps(body).encode()
        headers["content-type"] = "application/json"
    if TOKEN:
        headers["authorization"] = "Bearer " + TOKEN
    req = urllib.request.Request(url, data=data, method=method, headers=headers)
    try:
        with urllib.request.urlopen(req) as r:
            raw = r.read()
            loc = r.headers.get("location", "")
            return (json.loads(raw) if raw else None), loc
    except urllib.error.HTTPError as e:
        if e.code in ok:
            return None, ""
        raise SystemExit(f"{method} {path} -> {e.code}: {e.read().decode()[:400]}")


tok, _ = call("POST", "/realms/master/protocol/openid-connect/token",
              form={"grant_type": "password", "client_id": "admin-cli", "username": "admin", "password": ADMIN_PW})
TOKEN = tok["access_token"]

A = f"/admin/realms/{R}"
call("POST", "/admin/realms", {
    "realm": R, "enabled": True, "displayName": "Nusa Niaga Digital (demo fiktif)",
    "accessTokenLifespan": 300, "ssoSessionIdleTimeout": 28800, "ssoSessionMaxLifespan": 28800,
    "revokeRefreshToken": True, "refreshTokenMaxReuse": 0, "defaultSignatureAlgorithm": "ES256",
    "eventsEnabled": True, "eventsListeners": ["jboss-logging"], "adminEventsEnabled": True,
    "webAuthnPolicyPasswordlessRpEntityName": "Nusa Niaga",
    "webAuthnPolicyPasswordlessRpId": "gapura.localhost",
    "webAuthnPolicyPasswordlessUserVerificationRequirement": "required",
    "webAuthnPolicyPasswordlessRequireResidentKey": "Yes",
    "webAuthnPolicyPasswordlessSignatureAlgorithms": ["ES256", "RS256"],
    "webAuthnPolicyPasswordlessAttestationConveyancePreference": "none",
    "loginWithEmailAllowed": False, "registrationAllowed": False, "resetPasswordAllowed": False,
})

# Signing key: ECDSA P-256 (gateway pins ES256). Remove the RSA signing providers.
comps, _ = call("GET", f"{A}/components?type=org.keycloak.keys.KeyProvider")
for c in comps:
    if c["providerId"] in ("rsa-generated", "rsa-enc-generated"):
        call("DELETE", f"{A}/components/{c['id']}")
realm, _ = call("GET", A)
call("POST", f"{A}/components", {
    "name": "ecdsa-es256", "providerId": "ecdsa-generated", "providerType": "org.keycloak.keys.KeyProvider",
    "parentId": realm["id"], "config": {"priority": ["200"], "ecdsaEllipticCurveKey": ["P-256"], "active": ["true"], "enabled": ["true"]},
})

# Unmanaged attributes (region, department) are allowed for admins.
prof, _ = call("GET", f"{A}/users/profile")
prof["unmanagedAttributePolicy"] = "ADMIN_EDIT"
call("PUT", f"{A}/users/profile", prof)

ROLES = ["customer", "cs-agent", "hr-staff", "data-analyst", "approver", "soc-analyst"]
for role in ROLES:
    call("POST", f"{A}/roles", {"name": role, "description": f"Peran demo GAPURA: {role}"})

# Client scope: audience gapura-api + region/department claims in the access token.
call("POST", f"{A}/client-scopes", {"name": "gapura", "protocol": "openid-connect",
                                      "attributes": {"include.in.token.scope": "false", "display.on.consent.screen": "false"}})
scopes, _ = call("GET", f"{A}/client-scopes")
sid = next(s["id"] for s in scopes if s["name"] == "gapura")
call("POST", f"{A}/client-scopes/{sid}/protocol-mappers/models", {
    "name": "audience-gapura-api", "protocol": "openid-connect", "protocolMapper": "oidc-audience-mapper",
    "config": {"included.custom.audience": "gapura-api", "access.token.claim": "true", "id.token.claim": "false"}})
for attr in ("region", "department"):
    call("POST", f"{A}/client-scopes/{sid}/protocol-mappers/models", {
        "name": attr, "protocol": "openid-connect", "protocolMapper": "oidc-usermodel-attribute-mapper",
        "config": {"user.attribute": attr, "claim.name": attr, "jsonType.label": "String",
                   "access.token.claim": "true", "id.token.claim": "true", "userinfo.token.claim": "true"}})

for cid, host in (("niaga-web", "niaga"), ("konsol-web", "konsol")):
    origin = f"https://{host}.gapura.localhost"
    call("POST", f"{A}/clients", {
        "clientId": cid, "name": f"{host} (SPA)", "publicClient": True, "standardFlowEnabled": True,
        "directAccessGrantsEnabled": False, "implicitFlowEnabled": False,
        "redirectUris": [f"{origin}/*"], "webOrigins": [origin],
        "attributes": {"pkce.code.challenge.method": "S256", "dpop.bound.access.tokens": "true",
                       "post.logout.redirect.uris": f"{origin}/*", "use.refresh.tokens": "true"},
        "defaultClientScopes": ["profile", "roles", "web-origins", "basic", "gapura"],
        "optionalClientScopes": []})

call("POST", f"{A}/clients", {
    "clientId": "soar", "name": "SOAR mini (Admin API)", "publicClient": False, "secret": "${SOAR_CLIENT_SECRET}",
    "serviceAccountsEnabled": True, "standardFlowEnabled": False, "directAccessGrantsEnabled": False,
    # Keycloak 26.8: Admin REST API requires the kc-admin-api audience.
    "defaultClientScopes": ["basic", "service_account", "roles", "kc-admin-api"]})
clients, _ = call("GET", f"{A}/clients?clientId=soar")
sa, _ = call("GET", f"{A}/clients/{clients[0]['id']}/service-account-user")
rm, _ = call("GET", f"{A}/clients?clientId=realm-management")
rm_roles, _ = call("GET", f"{A}/clients/{rm[0]['id']}/roles")
want = [r for r in rm_roles if r["name"] in ("manage-users", "view-users")]
call("POST", f"{A}/users/{sa['id']}/role-mappings/clients/{rm[0]['id']}", want)

# Browser flow: cookie OR (username form + passkey). No password authenticator anywhere.
# A user who already enrolled a passkey must use it (conditional-user-configured); a user without
# one finishes the username step and is sent straight to the passkey registration required action.
call("POST", f"{A}/authentication/flows", {"alias": "gapura-passkey", "providerId": "basic-flow", "topLevel": True,
                                            "builtIn": False, "description": "Masuk hanya dengan passkey"})
call("POST", f"{A}/authentication/flows/gapura-passkey/executions/execution", {"provider": "auth-cookie"})
call("POST", f"{A}/authentication/flows/gapura-passkey/executions/flow",
     {"alias": "gapura-passkey-forms", "type": "basic-flow", "description": "username lalu passkey"})
call("POST", f"{A}/authentication/flows/gapura-passkey-forms/executions/execution", {"provider": "auth-username-form"})
call("POST", f"{A}/authentication/flows/gapura-passkey-forms/executions/flow",
     {"alias": "gapura-passkey-cond", "type": "basic-flow", "description": "passkey bila sudah terdaftar"})
call("POST", f"{A}/authentication/flows/gapura-passkey-cond/executions/execution", {"provider": "conditional-user-configured"})
call("POST", f"{A}/authentication/flows/gapura-passkey-cond/executions/execution", {"provider": "webauthn-authenticator-passwordless"})
execs, _ = call("GET", f"{A}/authentication/flows/gapura-passkey/executions")
for e in execs:
    if e["level"] == 0:
        e["requirement"] = "ALTERNATIVE"
    elif e.get("displayName", "").lower().startswith("gapura-passkey-cond") or e.get("authenticationFlow") and e["level"] == 1:
        e["requirement"] = "CONDITIONAL"
    else:
        e["requirement"] = "REQUIRED"
    call("PUT", f"{A}/authentication/flows/gapura-passkey/executions", e)
realm, _ = call("GET", A)
realm["browserFlow"] = "gapura-passkey"
call("PUT", A, realm)
ra, _ = call("GET", f"{A}/authentication/required-actions/webauthn-register-passwordless")
ra["enabled"] = True
call("PUT", f"{A}/authentication/required-actions/webauthn-register-passwordless", ra)

USERS = [
    ("sari", "Sari", "Wulandari", "customer", "JKT", "Pelanggan"),
    ("budi", "Budi", "Santoso", "customer", "SBY", "Pelanggan"),
    ("rina", "Rina", "Lestari", "cs-agent", "YOG", "Layanan Pelanggan"),
    ("dimas", "Dimas", "Pratama", "hr-staff", "JKT", "SDM"),
    ("tono", "Tono", "Hartanto", "data-analyst", "JKT", "Analitik Data"),
    ("maya", "Maya", "Kusuma", "approver", "JKT", "Manajemen Risiko"),
    ("anggit", "Anggit", "Prasetyo", "soc-analyst", "JKT", "Keamanan Informasi"),
]

# Export: realm config (secrets masked by Keycloak) plus users without credentials.
export, _ = call("POST", f"{A}/partial-export?exportClients=true&exportGroupsAndRoles=true")
export["components"]["org.keycloak.keys.KeyProvider"] = [
    {"name": "ecdsa-es256", "providerId": "ecdsa-generated", "subComponents": {},
     "config": {"priority": ["200"], "ecdsaEllipticCurveKey": ["P-256"], "active": ["true"], "enabled": ["true"]}},
    {"name": "hmac-generated", "providerId": "hmac-generated", "subComponents": {},
     "config": {"priority": ["100"], "algorithm": ["HS512"]}},
    {"name": "aes-generated", "providerId": "aes-generated", "subComponents": {}, "config": {"priority": ["100"]}},
]
for c in export["clients"]:
    if c["clientId"] == "soar":
        c["secret"] = "${SOAR_CLIENT_SECRET}"
export["users"] = [
    {"username": u, "enabled": True, "firstName": f, "lastName": l, "email": f"{u}@nusaniaga.example",
     "emailVerified": True, "attributes": {"region": [reg], "department": [dept]}, "realmRoles": [role, "default-roles-nusaniaga"],
     "requiredActions": ["webauthn-register-passwordless"]}
    for (u, f, l, role, reg, dept) in USERS
]
export["users"].append({"username": "service-account-soar", "enabled": True, "serviceAccountClientId": "soar",
                        "realmRoles": ["default-roles-nusaniaga"],
                        "clientRoles": {"realm-management": ["manage-users", "view-users"]}})
# The browser-facing domain becomes a Keycloak import placeholder (GAPURA_DOMAIN, default local demo).
with open(OUT, "w", encoding="utf-8") as f:
    f.write(json.dumps(export, indent=2, ensure_ascii=False).replace("gapura.localhost", "${GAPURA_DOMAIN:gapura.localhost}"))
for e in execs:
    print("  flow:", "  " * e["level"], e.get("displayName"), e["requirement"])
print(f"realm exported to {OUT}: {len(export['users'])} users, browserFlow={export.get('browserFlow')}")
