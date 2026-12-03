"""Screenshot halaman daring dengan Chrome asli (sertifikat publik, tanpa CA demo).
usage: python evidence/vps_shot.py <out_dir>"""
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

OUT = Path(sys.argv[1])
OUT.mkdir(parents=True, exist_ok=True)
D = "gapura.benditandayusaputra.io"
with sync_playwright() as p:
    b = p.chromium.launch(channel="chrome")
    pg = b.new_page(viewport={"width": 1920, "height": 1080})
    for name, url in (("SS-32_konsol_daring", f"https://konsol.{D}/"), ("SS-33_niaga_daring", f"https://niaga.{D}/")):
        pg.goto(url, wait_until="networkidle")
        pg.wait_for_selector("text=Masuk dengan passkey", timeout=20000)
        pg.screenshot(path=str(OUT / f"{name}.png"))
        print(name, url, "ok")
    b.close()
