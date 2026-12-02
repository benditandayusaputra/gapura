"""axe-core 4.14.1 on every screen (DESAIN.md bagian 10 butir 3): zero serious/critical violations required.
usage: evidence\.venv\Scripts\python evidence\a11y.py"""
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from capture import App, KONSOL, NIAGA, ROOT  # noqa: E402
from playwright.sync_api import sync_playwright  # noqa: E402

AXE = (Path(__file__).parent / "axe.min.js").read_text(encoding="utf-8")
SCREENS = [("konsol", p) for p in ("/", "/juri", "/keputusan", "/insiden", "/kinerja", "/ledger", "/sinyal")]
SCREENS += [("niaga", p) for p in ("/pesanan", "/pesanan/ORD-2026-00107")]


def run(page):
    page.add_script_tag(content=AXE)
    return page.evaluate("axe.run(document, {runOnly: ['wcag2a','wcag2aa','wcag21aa','wcag22aa','best-practice']})")


out, bad = [], 0
with sync_playwright() as pw:
    app = App(pw)
    niaga = app.context(NIAGA, "sari")
    for host, path in SCREENS:
        pg = app.konsol["page"] if host == "konsol" else niaga["page"]
        pg.goto((KONSOL if host == "konsol" else NIAGA) + path)
        pg.wait_for_timeout(2500)
        r = run(pg)
        v = [{"id": x["id"], "impact": x["impact"], "nodes": len(x["nodes"]), "help": x["help"]} for x in r["violations"]]
        serious = [x for x in v if x["impact"] in ("serious", "critical")]
        bad += len(serious)
        out.append({"screen": f"{host}{path}", "violations": v, "serious_or_critical": len(serious), "passes": len(r["passes"])})
        print(f"{host}{path}: {len(serious)} serious/critical, {len(v)} total")
        for x in v:
            print("   ", x["impact"], x["id"], x["nodes"], x["help"])
    app.browser.close()
(ROOT / "bukti" / "tes" / "axe_core.json").write_text(json.dumps(out, indent=2, ensure_ascii=False))
print("HASIL:", "LULUS" if bad == 0 else f"GAGAL ({bad} pelanggaran serious/critical)")
sys.exit(1 if bad else 0)
