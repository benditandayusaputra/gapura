"""Test harness for GAPURA scenarios.

- Passkey login through Keycloak with a Chromium WebAuthn *virtual authenticator* (CDP).
  Credentials are kept per user in STATE_DIR/vauth so the same passkey is reused across runs.
- Tokens are requested with a DPoP proof made by a P-256 key held by this harness: it plays the
  role of the user's device key (in the real browser app the key is a non-extractable WebCrypto key).
- Every request carries `x-gapura-scenario` so events can be tied to the scenario in the report.

Only targets the local stack (*.$GAPURA_DOMAIN through the gateway on z1).
"""
from __future__ import annotations

import base64
import hashlib
import json
import os
import secrets
import ssl
import time
import urllib.parse
import uuid
from dataclasses import dataclass, field

import httpx
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import decode_dss_signature

GATEWAY_IP = os.environ.get("GATEWAY_IP", "172.30.1.10")
CA = os.environ.get("BROWSER_CA", "/run/pki/browser-ca.crt")
WEB_CERT = os.environ.get("WEB_CERT", "/run/pki/web.crt")
STATE = os.environ.get("STATE_DIR", "/state")
DOMAIN = os.environ.get("GAPURA_DOMAIN", "gapura.localhost")
AUTH = f"https://auth.{DOMAIN}"
API = f"https://api.{DOMAIN}"
KONSOL = f"https://konsol.{DOMAIN}"
NIAGA = f"https://niaga.{DOMAIN}"
REALM = f"{AUTH}/realms/nusaniaga"
TOKEN_URL = f"{REALM}/protocol/openid-connect/token"


def b64u(b: bytes) -> str:
    return base64.urlsafe_b64encode(b).rstrip(b"=").decode()


def b64u_dec(s: str) -> bytes:
    return base64.urlsafe_b64decode(s + "=" * (-len(s) % 4))


def jwt_claims(tok: str) -> dict:
    return json.loads(b64u_dec(tok.split(".")[1]))


def spki_hash() -> str:
    """SHA-256 of the web certificate's SPKI, for --ignore-certificate-errors-spki-list."""
    with open(WEB_CERT, "rb") as f:
        cert = x509.load_pem_x509_certificates(f.read())[0]
    spki = cert.public_key().public_bytes(serialization.Encoding.DER, serialization.PublicFormat.SubjectPublicKeyInfo)
    return base64.b64encode(hashlib.sha256(spki).digest()).decode()


class DpopKey:
    def __init__(self) -> None:
        self.key = ec.generate_private_key(ec.SECP256R1())

    @property
    def jwk(self) -> dict:
        n = self.key.public_key().public_numbers()
        return {"kty": "EC", "crv": "P-256", "x": b64u(n.x.to_bytes(32, "big")), "y": b64u(n.y.to_bytes(32, "big"))}

    @property
    def private_jwk(self) -> dict:
        d = self.key.private_numbers().private_value.to_bytes(32, "big")
        return {**self.jwk, "d": b64u(d)}

    @property
    def jkt(self) -> str:
        j = self.jwk
        canon = json.dumps({"crv": j["crv"], "kty": j["kty"], "x": j["x"], "y": j["y"]}, separators=(",", ":"))
        return b64u(hashlib.sha256(canon.encode()).digest())

    def proof(self, method: str, url: str, token: str | None = None, jti: str | None = None) -> str:
        u = urllib.parse.urlsplit(url)
        header = {"typ": "dpop+jwt", "alg": "ES256", "jwk": self.jwk}
        payload = {"jti": jti or str(uuid.uuid4()), "htm": method, "htu": f"{u.scheme}://{u.netloc}{u.path}", "iat": int(time.time())}
        if token:
            payload["ath"] = b64u(hashlib.sha256(token.encode()).digest())
        si = b64u(json.dumps(header, separators=(",", ":")).encode()) + "." + b64u(json.dumps(payload, separators=(",", ":")).encode())
        r, s = decode_dss_signature(self.key.sign(si.encode(), ec.ECDSA(hashes.SHA256())))
        return si + "." + b64u(r.to_bytes(32, "big") + s.to_bytes(32, "big"))


def http() -> httpx.Client:
    return httpx.Client(verify=ssl.create_default_context(cafile=CA), timeout=30.0, follow_redirects=False)


@dataclass
class Session:
    user: str
    key: DpopKey
    token: str
    refresh: str | None = None
    client: httpx.Client = field(default_factory=http)
    last_proof: str | None = None
    client_id: str = "niaga-web"

    @property
    def claims(self) -> dict:
        return jwt_claims(self.token)

    def refresh_token(self) -> None:
        """Refresh grant with a DPoP proof (the refreshed token stays bound to the same key)."""
        r = self.client.post(TOKEN_URL, headers={"dpop": self.key.proof("POST", TOKEN_URL)}, data={
            "grant_type": "refresh_token", "refresh_token": self.refresh, "client_id": self.client_id})
        r.raise_for_status()
        t = r.json()
        self.token, self.refresh = t["access_token"], t.get("refresh_token", self.refresh)

    def call(self, method: str, url: str, scenario: str | None = None, *, json_body=None, key: DpopKey | None = None,
             token: str | None = None, proof: str | None = None, with_proof: bool = True, scheme: str = "DPoP") -> httpx.Response:
        """Send an API request. Overrides let attack tests swap the key, token or proof."""
        tok = token or self.token
        headers = {"authorization": f"{scheme} {tok}"}
        if scenario:
            headers["x-gapura-scenario"] = scenario
        if with_proof:
            p = proof or (key or self.key).proof(method, url, tok)
            headers["dpop"] = p
            self.last_proof = p
        return self.client.request(method, url, headers=headers, json=json_body)


# ------------------------------------------------------------------ browser login with a virtual authenticator

_PW = None
_BROWSER = None


def browser():
    global _PW, _BROWSER
    if _BROWSER is None:
        from playwright.sync_api import sync_playwright
        _PW = sync_playwright().start()
        _BROWSER = _PW.chromium.launch(args=[
            f"--host-resolver-rules=MAP *.{DOMAIN} {GATEWAY_IP},MAP phish.localhost {GATEWAY_IP}",
            f"--ignore-certificate-errors-spki-list={spki_hash()}",
        ])
    return _BROWSER


def _vauth_path(user: str) -> str:
    return os.path.join(STATE, "vauth", f"{user}.json")


def virtual_authenticator(ctx, page, user: str | None):
    cdp = ctx.new_cdp_session(page)
    cdp.send("WebAuthn.enable")
    aid = cdp.send("WebAuthn.addVirtualAuthenticator", {"options": {
        "protocol": "ctap2", "transport": "internal", "hasResidentKey": True,
        "hasUserVerification": True, "isUserVerified": True, "automaticPresenceSimulation": True}})["authenticatorId"]
    if user and os.path.exists(_vauth_path(user)):
        for cred in json.load(open(_vauth_path(user))):
            cdp.send("WebAuthn.addCredential", {"authenticatorId": aid, "credential": cred})
    return cdp, aid


def save_credentials(user: str, creds: list) -> None:
    """Merge by credential id keeping the highest signCount (Keycloak rejects counter regressions)."""
    if not creds:
        return
    path = _vauth_path(user)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    old = {c["credentialId"]: c for c in (json.load(open(path)) if os.path.exists(path) else [])}
    for c in creds:
        if c["credentialId"] not in old or c["signCount"] >= old[c["credentialId"]]["signCount"]:
            old[c["credentialId"]] = c
    json.dump(list(old.values()), open(path, "w"))


def login(user: str, client_id: str = "niaga-web", key: DpopKey | None = None, prompt_login: bool = False,
          scenario: str | None = None) -> Session:
    """Passkey login (virtual authenticator) + authorization code with PKCE + DPoP-bound token."""
    key = key or DpopKey()
    origin = NIAGA if client_id == "niaga-web" else KONSOL
    redirect = f"{origin}/callback"
    verifier = b64u(secrets.token_bytes(32))
    params = {"client_id": client_id, "redirect_uri": redirect, "response_type": "code", "scope": "openid",
              "code_challenge": b64u(hashlib.sha256(verifier.encode()).digest()), "code_challenge_method": "S256",
              "state": b64u(secrets.token_bytes(12)), "login_hint": user}
    if prompt_login:
        params["prompt"] = "login"
        params["max_age"] = "0"
    ctx = browser().new_context()
    page = ctx.new_page()
    cdp, aid = virtual_authenticator(ctx, page, user)
    captured: dict = {}

    def on_cb(route):
        captured["url"] = route.request.url
        route.fulfill(status=200, body="ok")

    page.route(f"{redirect}*", on_cb)
    page.goto(f"{REALM}/protocol/openid-connect/auth?{urllib.parse.urlencode(params)}")
    deadline = time.time() + 45
    try:
        while "url" not in captured:
            if page.url.startswith(redirect):
                captured["url"] = page.url
                break
            if time.time() > deadline:
                page.screenshot(path=os.path.join(STATE, f"login_fail_{user}.png"))
                raise RuntimeError(f"login {user} macet di {page.url}: {page.inner_text('body')[:300]}")
            for sel in ("#username",):
                if page.locator(sel).count() and page.locator(sel).is_visible() and not page.locator(sel).input_value():
                    page.fill(sel, user)
            for sel in ("#registerWebAuthn", "#authenticateWebAuthnButton", "#kc-login", "input[type=submit]", "button[type=submit]"):
                loc = page.locator(sel)
                if loc.count() and loc.first.is_visible() and loc.first.is_enabled():
                    try:
                        loc.first.click(timeout=2000)
                    except Exception:
                        pass
                    break
            page.wait_for_timeout(400)
    finally:
        # Keep the passkey even if the flow failed after registration.
        save_credentials(user, cdp.send("WebAuthn.getCredentials", {"authenticatorId": aid})["credentials"])
        ctx.close()
    code = urllib.parse.parse_qs(urllib.parse.urlsplit(captured["url"]).query)["code"][0]
    c = http()
    r = c.post(TOKEN_URL, headers={"dpop": key.proof("POST", TOKEN_URL)}, data={
        "grant_type": "authorization_code", "code": code, "redirect_uri": redirect, "client_id": client_id,
        "code_verifier": verifier})
    r.raise_for_status()
    t = r.json()
    return Session(user=user, key=key, token=t["access_token"], refresh=t.get("refresh_token"), client=c, client_id=client_id)


def konsol(user: str = "anggit") -> Session:
    return login(user, client_id="konsol-web")


def events(soc: Session, **q) -> list[dict]:
    r = soc.call("GET", f"{KONSOL}/api/events?{urllib.parse.urlencode(q)}")
    r.raise_for_status()
    return r.json()["events"]


def wait_events(soc: Session, pred, timeout: float = 60, **q) -> list[dict]:
    """Poll console-api until `pred(events)` holds; returns matching events."""
    end = time.time() + timeout
    while True:
        evs = events(soc, **q)
        hit = [e for e in evs if pred(e)]
        if hit or time.time() > end:
            return hit
        time.sleep(0.5)
