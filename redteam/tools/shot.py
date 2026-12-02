"""Dev screenshots through the real UI login (passkey via virtual authenticator).
usage: python tools/shot.py <konsol|niaga> <user> <WxH> <out_prefix> <path> [<path> ...]"""
import os
import sys
import time

sys.path.insert(0, "/redteam")
import gapura  # noqa: E402


def ui_login(page, user):
    page.click("text=Masuk dengan passkey")
    end = time.time() + 40
    while time.time() < end:
        if "auth.gapura.localhost" not in page.url and page.locator("text=Masuk dengan passkey").count() == 0:
            return
        if page.locator("#username").count() and page.locator("#username").is_visible():
            if not page.locator("#username").input_value():
                page.fill("#username", user)
            page.click("#kc-login")
        for sel in ("#authenticateWebAuthnButton", "#registerWebAuthn"):
            if page.locator(sel).count() and page.locator(sel).first.is_visible():
                page.locator(sel).first.click()
        page.wait_for_timeout(400)
    page.screenshot(path="/state/ui_login_fail.png")
    raise RuntimeError(f"ui login macet di {page.url}: {page.inner_text('body')[:400]}")


def main():
    app, user, size, prefix, *paths = sys.argv[1:]
    w, h = map(int, size.split("x"))
    origin = gapura.KONSOL if app == "konsol" else gapura.NIAGA
    ctx = gapura.browser().new_context(viewport={"width": w, "height": h}, locale="id-ID", timezone_id="Asia/Jakarta")
    page = ctx.new_page()
    page.on("console", lambda m: m.type == "error" and print("console:", m.text))
    cdp, aid = gapura.virtual_authenticator(ctx, page, user)
    page.goto(origin + "/")
    page.wait_for_timeout(800)
    try:
        ui_login(page, user)
    finally:
        save(cdp, aid, user)
    page.wait_for_timeout(1500)
    out = os.path.join(gapura.os.environ.get("BUKTI_DIR", "/bukti"), "ss", "dev")
    os.makedirs(out, exist_ok=True)
    for p in paths:
        page.goto(origin + p)
        page.wait_for_timeout(int(os.environ.get("WAIT_MS", "2500")))
        f = os.path.join(out, f"{prefix}{p.strip('/').replace('/', '_') or 'peta'}_{w}x{h}.png")
        page.screenshot(path=f)
        print("saved", f)


def save(cdp, aid, user):
    import json
    creds = cdp.send("WebAuthn.getCredentials", {"authenticatorId": aid})["credentials"]
    if creds:
        json.dump(creds, open(gapura._vauth_path(user), "w"))


if __name__ == "__main__":
    main()
