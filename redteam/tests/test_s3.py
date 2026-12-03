"""S3 Phishing AiTM gagal: passkey terikat ke RP ID, browser menolak origin palsu."""
import gapura

S = "S3"


def test_s3_rpid_mismatch_rejected(soc, evidence):
    gapura.login("sari")  # make sure Sari has an enrolled passkey in the virtual authenticator
    ctx = gapura.browser().new_context()
    page = ctx.new_page()
    try:
        cdp, aid = gapura.virtual_authenticator(ctx, page, "sari")
        page.goto(f"https://phish.localhost/?rp={gapura.DOMAIN}")
        page.wait_for_selector("text=SIMULASI PHISHING", timeout=15000)  # SPA must finish loading first
        assert page.locator("text=SIMULASI PHISHING").first.is_visible()
        before = [c["signCount"] for c in cdp.send("WebAuthn.getCredentials", {"authenticatorId": aid})["credentials"]]
        page.click("[data-testid=phish-login]")
        page.wait_for_selector("[data-testid=phish-result]", timeout=20000)
        result = page.inner_text("[data-testid=phish-result]")
        detail = page.inner_text(".explain")
        assert "SecurityError" in result, detail
        after = [c["signCount"] for c in cdp.send("WebAuthn.getCredentials", {"authenticatorId": aid})["credentials"]]
        assert before == after, "authenticator menghasilkan asersi"
    finally:
        ctx.close()
    evidence("S3_phishing.txt", f"origin: https://phish.localhost, rpId diminta: {gapura.DOMAIN}\n{detail}\n"
             f"signCount passkey Sari sebelum {before}, sesudah {after}: tidak ada asersi yang dibuat")
    soc.call("POST", f"{gapura.KONSOL}/api/observe", S, json_body={
        "scenario": S, "decision": "deny", "severity": "info",
        "detail": f"browser menolak permintaan passkey dari https://phish.localhost untuk RP ID {gapura.DOMAIN}: {result.split(':')[-1].strip()}",
        "attack": {"mitre": "T1557", "mitre_name": "Adversary-in-the-Middle"}})
