"""Automated screenshots for the report (LAPORAN.md section 4), taken with the real Chrome on Windows.

The presenter's path is followed: log in to Ruang Kendali with a passkey (CDP virtual authenticator),
press "Jalankan" in Mode Juri, open the screens, and take 1920x1080 screenshots. Each step is
independent: a failure is logged in bukti/ss/capture_log.json and the run goes on.

usage: evidence\\.venv\\Scripts\\python evidence\\capture.py [SS-xx ...]
"""
from __future__ import annotations

import base64
import hashlib
import json
import os
import subprocess
import sys
import time
import traceback
from pathlib import Path

from cryptography import x509
from cryptography.hazmat.primitives import serialization
from playwright.sync_api import Page, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
SS = ROOT / "bukti" / "ss"
VAUTH = ROOT / ".secrets" / "redteam" / "vauth"
KONSOL = "https://konsol.gapura.localhost"
NIAGA = "https://niaga.gapura.localhost"
W, H = 1920, 1080
LOG: list[dict] = []
ONLY = set(sys.argv[1:])


def env(k: str) -> str:
    for line in (ROOT / ".env").read_text().splitlines():
        if line.startswith(k + "="):
            return line.split("=", 1)[1]
    raise KeyError(k)


def spki_hash() -> str:
    cert = x509.load_pem_x509_certificates((ROOT / ".secrets/pki/web.crt").read_bytes())[0]
    spki = cert.public_key().public_bytes(serialization.Encoding.DER, serialization.PublicFormat.SubjectPublicKeyInfo)
    return base64.b64encode(hashlib.sha256(spki).digest()).decode()


def save_creds(user: str, creds: list) -> None:
    path = VAUTH / f"{user}.json"
    old = {c["credentialId"]: c for c in (json.loads(path.read_text()) if path.exists() else [])}
    for c in creds:
        if c["credentialId"] not in old or c["signCount"] >= old[c["credentialId"]]["signCount"]:
            old[c["credentialId"]] = c
    VAUTH.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(list(old.values())))


def authenticator(ctx, page, user: str):
    cdp = ctx.new_cdp_session(page)
    cdp.send("WebAuthn.enable")
    aid = cdp.send("WebAuthn.addVirtualAuthenticator", {"options": {
        "protocol": "ctap2", "transport": "internal", "hasResidentKey": True, "hasUserVerification": True,
        "isUserVerified": True, "automaticPresenceSimulation": True}})["authenticatorId"]
    path = VAUTH / f"{user}.json"
    if path.exists():
        for c in json.loads(path.read_text()):
            cdp.send("WebAuthn.addCredential", {"authenticatorId": aid, "credential": c})
    return cdp, aid


def ui_login(page: Page, user: str, cdp, aid) -> None:
    page.click("text=Masuk dengan passkey")
    end = time.time() + 45
    try:
        while time.time() < end:
            if "auth.gapura.localhost" not in page.url and page.locator("text=Masuk dengan passkey").count() == 0:
                return
            u = page.locator("#username")
            if u.count() and u.is_visible():
                if not u.input_value():
                    u.fill(user)
                page.click("#kc-login")
            for sel in ("#authenticateWebAuthnButton", "#registerWebAuthn"):
                if page.locator(sel).count() and page.locator(sel).first.is_visible():
                    page.locator(sel).first.click()
            page.wait_for_timeout(400)
        raise RuntimeError(f"login {user} macet di {page.url}")
    finally:
        save_creds(user, cdp.send("WebAuthn.getCredentials", {"authenticatorId": aid})["credentials"])


def shot(page: Page, ss_id: str, name: str) -> None:
    SS.mkdir(parents=True, exist_ok=True)
    f = SS / f"{ss_id}_{name}.png"
    page.screenshot(path=str(f))
    LOG.append({"ss": ss_id, "file": f.name, "time": time.strftime("%Y-%m-%d %H:%M:%S"), "ok": True})
    print("  saved", f.name, flush=True)


def step(ss_id: str):
    """Decorator: run the step only if selected, record failures and continue."""
    def wrap(f):
        def run(*a):
            if ONLY and ss_id not in ONLY and not any(o in ss_id for o in ONLY):
                return None
            print(f"[{ss_id}] {f.__doc__ or f.__name__}", flush=True)
            try:
                return f(*a)
            except Exception as e:  # keep going, the log shows what is missing
                traceback.print_exc()
                LOG.append({"ss": ss_id, "ok": False, "error": str(e)[:400]})
        return run
    return wrap


class App:
    def __init__(self, pw):
        self.browser = pw.chromium.launch(channel="chrome", headless=os.environ.get("HEADED") != "1",
                                          args=[f"--ignore-certificate-errors-spki-list={spki_hash()}"])
        self.konsol = self.context(KONSOL, "anggit")

    def context(self, origin: str, user: str | None):
        ctx = self.browser.new_context(viewport={"width": W, "height": H}, locale="id-ID", timezone_id="Asia/Jakarta")
        page = ctx.new_page()
        cdp = aid = None
        if user:
            cdp, aid = authenticator(ctx, page, user)
            page.goto(origin + "/")
            page.wait_for_timeout(800)
            ui_login(page, user, cdp, aid)
            page.wait_for_timeout(1500)
        return {"ctx": ctx, "page": page, "cdp": cdp, "aid": aid, "user": user}

    def api(self, method: str, path: str, body=None):
        return self.konsol["page"].evaluate("([m, p, b]) => window.gapuraApi(m, p, b)", [method, path, body])

    def go(self, path: str, wait: int = 2500) -> Page:
        p = self.konsol["page"]
        p.goto(KONSOL + path)
        p.wait_for_timeout(wait)
        return p

    def run_scenario(self, sid: str, timeout: int = 240) -> dict:
        """Press Jalankan in Mode Juri and wait for the result."""
        p = self.go("/juri", 1500)
        p.locator(".list li button", has=p.locator(".id", has_text=sid)).filter(has_text=sid).first.click()
        p.wait_for_timeout(500)
        p.click("button.primary:has-text('Jalankan')")
        end = time.time() + timeout
        while time.time() < end:
            st = self.api("GET", f"/api/scenarios/{sid}/status")
            if st.get("status") in ("passed", "failed"):
                p.wait_for_timeout(6000)  # late events (ledger, Wazuh) and the page poll
                LOG.append({"scenario": sid, "status": st["status"], "duration_ms": st.get("duration_ms"),
                            "summary": (st.get("result") or {}).get("summary")})
                return st
            time.sleep(2)
        raise TimeoutError(f"{sid} tidak selesai dalam {timeout} detik")


def traffic(app: App, on: bool):
    app.api("POST", "/api/signals", {"traffic": {"paused": not on, "rate": 5}})


def main():
    with sync_playwright() as pw:
        app = App(pw)
        p = app.konsol["page"]

        @step("SS-09")
        def niaga_orders():
            """Nusa Niaga, Pesanan saya (Sari)"""
            n = app.context(NIAGA, "sari")
            n["page"].goto(NIAGA + "/pesanan")
            n["page"].wait_for_timeout(2500)
            shot(n["page"], "SS-09", "niaga_pesanan_saya")
            n["page"].goto(NIAGA + "/pesanan/ORD-2026-00107")
            n["page"].wait_for_timeout(2500)
            shot(n["page"], "SS-12", "niaga_akses_ditolak")
            n["ctx"].close()

        @step("SS-11")
        def phishing():
            """Halaman phishing tiruan (S3)"""
            c = app.browser.new_context(viewport={"width": W, "height": H}, locale="id-ID", timezone_id="Asia/Jakarta")
            pg = c.new_page()
            cdp, aid = authenticator(c, pg, "sari")
            pg.goto("https://phish.localhost/")
            pg.wait_for_timeout(1500)
            pg.click("[data-testid=phish-login]")
            pg.wait_for_selector("[data-testid=phish-result]", timeout=20000)
            pg.wait_for_timeout(800)
            shot(pg, "SS-11", "phishing_securityerror")
            c.close()

        @step("SS-16")
        def stepup_flow():
            """Step-up Tono di Nusa Niaga dengan sinyal simulasi (SS-16, SS-17)"""
            maya = app.context(NIAGA, "maya")
            maya["page"].goto(NIAGA + "/karyawan/ekspor")
            maya["page"].wait_for_timeout(2000)
            maya["page"].click("text=Setujui ekspor seluruh region")
            maya["page"].wait_for_timeout(1500)
            maya["ctx"].close()
            tono = app.context(NIAGA, "tono")
            t = tono["page"]
            t.goto(NIAGA + "/karyawan/ekspor")
            t.wait_for_timeout(2000)
            t.locator("button:has-text('Ekspor data pelanggan')").first.click()      # managed device: allowed
            t.wait_for_timeout(2000)
            ips = [e["actor"]["ip"] for e in app.api("GET", "/api/events?principal=tono&limit=5")["events"] if e.get("actor", {}).get("ip")]
            ioc = app.api("GET", "/api/signals")["gateway"]["ioc"]
            app.api("POST", "/api/signals", {"posture": {"tono": "unmanaged"}, "ioc": sorted(set(ioc + ips[:1]))})
            t.locator("button:has-text('Ekspor data pelanggan')").first.click()      # now R 40-59
            t.wait_for_selector("text=Konfirmasi dengan passkey", timeout=10000)
            t.wait_for_timeout(800)
            shot(t, "SS-17", "niaga_stepup")
            app.go("/sinyal", 3500)
            shot(p, "SS-16", "sinyal_pita_stepup")
            app.api("POST", "/api/signals", {"posture": {"tono": "managed_compliant"}, "ioc": ioc})
            tono["ctx"].close()
            app.api("POST", "/api/reset")

        @step("SS-01")
        def peta_traffic():
            """Peta saat trafik berjalan"""
            traffic(app, True)
            time.sleep(25)
            app.go("/", 4000)
            p.wait_for_function("document.querySelectorAll('svg circle').length >= 2", timeout=30000)
            shot(p, "SS-01", "peta_trafik")
            traffic(app, False)
            time.sleep(6)

        runs = {}

        @step("SS-S1")
        def s1():
            """Mode Juri S1"""
            runs["S1"] = app.run_scenario("S1")
            shot(p, "SS-S1", "juri_S1")

        @step("SS-10")
        def s2():
            """Mode Juri S2 dan Keputusan Akses S2"""
            runs["S2"] = app.run_scenario("S2")
            shot(p, "SS-S2", "juri_S2")
            app.go("/keputusan", 2500)
            p.select_option("select >> nth=1", "S2")
            p.wait_for_timeout(800)
            p.locator("tr.row").first.click()
            p.wait_for_timeout(1200)
            shot(p, "SS-10", "keputusan_S2_rinci")

        @step("SS-S3")
        def s3():
            """Mode Juri S3"""
            runs["S3"] = app.run_scenario("S3")
            shot(p, "SS-S3", "juri_S3")

        @step("SS-13")
        def s4():
            """Mode Juri S4"""
            runs["S4"] = app.run_scenario("S4")
            shot(p, "SS-13", "juri_S4")

        @step("SS-14")
        def s5():
            """Mode Juri S5 dan Wazuh 100110"""
            runs["S5"] = app.run_scenario("S5")
            shot(p, "SS-14", "juri_S5")
            wazuh(app, "100110", "SS-15", "wazuh_100110")

        @step("SS-18")
        def s6():
            """Mode Juri S6, pita baca-saja dan R >= 80"""
            runs["S6"] = app.run_scenario("S6")
            shot(p, "SS-19", "juri_S6_ditolak_caep")
            app.go("/keputusan", 2500)
            p.select_option("select >> nth=1", "S6")
            p.fill("input[placeholder='mis. sari']", "tono")
            p.wait_for_timeout(1000)
            shot(p, "SS-18", "keputusan_S6_baca_saja")

        @step("SS-20")
        def s7():
            """Mode Juri S7"""
            runs["S7"] = app.run_scenario("S7")
            shot(p, "SS-20", "juri_S7")

        @step("SS-21")
        def s8():
            """Mode Juri S8, Insiden, Wazuh 100100, Keycloak"""
            runs["S8"] = app.run_scenario("S8")
            shot(p, "SS-21", "juri_S8_timeline")
            app.go("/insiden", 3500)
            shot(p, "SS-22", "insiden_S8")
            wazuh(app, "100100", "SS-23", "wazuh_100100")
            keycloak_sessions(app, "dimas")

        @step("SS-25")
        def s9():
            """Peta dengan svc-hr dikarantina, lalu Mode Juri S9"""
            app.api("POST", "/api/sim/svc-hr/pause", {})
            end = time.time() + 60
            while time.time() < end:
                ev = app.api("GET", "/api/events?activity=service_quarantined&limit=5")["events"]
                if ev:
                    break
                time.sleep(2)
            app.go("/", 5000)
            shot(p, "SS-25", "peta_svc_hr_dikarantina")
            app.api("POST", "/api/sim/svc-hr/resume", {})
            app.api("POST", "/api/quarantine/release", {"service": "svc-hr"})
            time.sleep(25)  # let the watchdog see the heartbeat again and the SOAR dedupe window pass
            app.api("POST", "/api/reset")
            runs["S9"] = app.run_scenario("S9")
            shot(p, "SS-S9", "juri_S9")

        @step("SS-26")
        def s10():
            """Ledger valid, Mode Juri S10, ledger setelah dirusak"""
            app.go("/ledger", 2000)
            p.click("text=Verifikasi ledger")
            p.wait_for_timeout(2500)
            shot(p, "SS-26", "ledger_valid")
            runs["S10"] = app.run_scenario("S10")
            shot(p, "SS-S10", "juri_S10")
            app.go("/ledger", 2000)
            p.click("text=Verifikasi ledger")
            p.wait_for_timeout(2500)
            shot(p, "SS-27", "ledger_dirusak")

        @step("SS-29")
        def kinerja():
            """Layar Kinerja"""
            app.go("/kinerja", 3000)
            shot(p, "SS-29", "kinerja")

        for f in (niaga_orders, phishing, stepup_flow, peta_traffic, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, kinerja):
            f()
        app.browser.close()
    (SS / "capture_log.json").write_text(json.dumps(LOG, indent=2, ensure_ascii=False))
    print(json.dumps([l for l in LOG if not l.get("ok", True) or "scenario" in l], indent=1, ensure_ascii=False))


def wazuh(app: App, rule: str, ss_id: str, name: str):
    """Wazuh dashboard: Discover filtered on the rule id."""
    c = app.browser.new_context(viewport={"width": W, "height": H}, locale="id-ID", timezone_id="Asia/Jakarta")
    pg = c.new_page()
    try:
        pg.goto("https://wazuh.gapura.localhost/", timeout=60000)
        pg.wait_for_selector("input[data-test-subj='user-name']", timeout=60000)
        pg.fill("input[data-test-subj='user-name']", "admin")
        pg.fill("input[data-test-subj='password']", env("WAZUH_INDEXER_PASSWORD"))
        pg.click("button[data-test-subj='submit']")
        pg.wait_for_timeout(8000)
        q = (f"/app/data-explorer/discover#?_a=(discover:(columns:!(rule.id,rule.level,rule.description,data.scenario),isDirty:!f,sort:!()),"
             f"metadata:(indexPattern:'wazuh-alerts-*',view:discover))&_g=(filters:!(),refreshInterval:(pause:!t,value:0),"
             f"time:(from:now-3h,to:now))&_q=(filters:!(),query:(language:kuery,query:'rule.id:{rule}'))")
        pg.goto("https://wazuh.gapura.localhost" + q, timeout=60000)
        pg.wait_for_timeout(9000)
        shot(pg, ss_id, name)
    finally:
        c.close()


def keycloak_sessions(app: App, user: str):
    """Keycloak admin console: the user has no active session after the playbook."""
    c = app.browser.new_context(viewport={"width": W, "height": H}, locale="id-ID", timezone_id="Asia/Jakarta")
    pg = c.new_page()
    try:
        pg.goto("https://auth.gapura.localhost/admin/master/console/", timeout=60000)
        pg.wait_for_selector("#username", timeout=30000)
        pg.fill("#username", "admin")
        pg.fill("#password", env("KC_ADMIN_PASSWORD"))
        pg.click("#kc-login")
        pg.wait_for_timeout(5000)
        pg.goto("https://auth.gapura.localhost/admin/master/console/#/nusaniaga/users", timeout=60000)
        pg.reload()
        pg.wait_for_timeout(5000)
        pg.fill("input[placeholder='Search user']", user)
        pg.keyboard.press("Enter")
        pg.wait_for_timeout(2500)
        pg.click(f"a:text-is('{user}')")
        pg.wait_for_timeout(3000)
        pg.click("a.pf-v5-c-tabs__link:has-text('Sessions')")
        pg.wait_for_timeout(3000)
        shot(pg, "SS-24", "keycloak_sesi_dimas")
    finally:
        c.close()


if __name__ == "__main__":
    main()
