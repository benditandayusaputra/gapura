"""Render a real log/terminal output file to a 1920x1080 PNG (dark terminal, IBM Plex Mono).
usage: render_terminal.py <SS-id> <name> <title> <file> [<file> ...]"""
import html
import sys
import time
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
ss_id, name, title, *files = sys.argv[1:]
fonts = (ROOT / "web/static/fonts").as_uri()
blocks = []
for f in files:
    p = Path(f)
    text = p.read_text(encoding="utf-8", errors="replace").rstrip()
    lines = text.splitlines()
    if len(lines) > 60:
        lines = lines[:28] + [f"... ({len(lines) - 56} baris tidak ditampilkan, lihat berkas asli) ..."] + lines[-28:]
    blocks.append(f'<div class="file">{html.escape(str(p.relative_to(ROOT)) if p.is_absolute() else str(p))}</div><pre>{html.escape(chr(10).join(lines))}</pre>')
page_html = f"""<!doctype html><html><head><meta charset="utf-8"><style>
@font-face {{ font-family: Plex; src: url('{fonts}/IBMPlexMono-Regular.woff2'); }}
@font-face {{ font-family: Plex; src: url('{fonts}/IBMPlexMono-SemiBold.woff2'); font-weight: 600; }}
@font-face {{ font-family: PlexSans; src: url('{fonts}/IBMPlexSans-SemiBold.woff2'); font-weight: 600; }}
html,body {{ margin:0; background:#0F1112; color:#E6E3DC; }}
body {{ padding:32px 40px; font-family: Plex, monospace; }}
h1 {{ font-family: PlexSans, sans-serif; font-weight:600; font-size:22px; margin:0 0 6px; }}
.cap {{ color:#A3A8A3; font-size:15px; margin-bottom:18px; }}
.file {{ color:#79A8B8; font-size:15px; margin:14px 0 4px; }}
pre {{ margin:0; font-size:15px; line-height:21px; white-space:pre-wrap; word-break:break-all; border:1px solid #2B3236; padding:14px 16px; background:#161A1C; }}
</style></head><body><h1>{html.escape(title)}</h1>
<div class="cap">Dirender dari log asli pada {time.strftime('%d-%m-%Y %H:%M:%S')} WIB. GAPURA prototipe, lingkungan LOKAL.</div>
{''.join(blocks)}</body></html>"""
tmp = ROOT / "bukti" / "tmp"
tmp.mkdir(parents=True, exist_ok=True)
hp = tmp / f"{ss_id}.html"
hp.write_text(page_html, encoding="utf-8")
out = ROOT / "bukti" / "ss" / f"{ss_id}_{name}.png"
with sync_playwright() as pw:
    b = pw.chromium.launch(channel="chrome")
    pg = b.new_page(viewport={"width": 1920, "height": 1080})
    pg.goto(hp.as_uri())
    pg.wait_for_timeout(500)
    pg.screenshot(path=str(out), full_page=False)
    b.close()
print("saved", out.name)
