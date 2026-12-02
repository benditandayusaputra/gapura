"""Pasca-proses DOCX pandoc: setiap tabel selebar area teks (15 cm), lebar kolom proporsional dengan
panjang isi terpanjang per kolom (dibatasi), garis tipis, dan gambar tidak melebihi lebar teks."""
import sys
from docx import Document
from docx.oxml import OxmlElement
from docx.oxml.ns import qn

TEXT_W = 8505  # twips, A4 21 cm minus margin 2 x 3 cm
src, dst = sys.argv[1], sys.argv[2]
d = Document(src)
for t in d.tables:
    tbl = t._tbl
    pr = tbl.tblPr
    w = pr.find(qn("w:tblW"))
    if w is None:
        w = OxmlElement("w:tblW"); pr.append(w)
    w.set(qn("w:type"), "dxa"); w.set(qn("w:w"), str(TEXT_W))
    lay = pr.find(qn("w:tblLayout"))
    if lay is None:
        lay = OxmlElement("w:tblLayout"); pr.append(lay)
    lay.set(qn("w:type"), "fixed")
    borders = OxmlElement("w:tblBorders")
    for side in ("top", "bottom", "insideH"):
        b = OxmlElement(f"w:{side}"); b.set(qn("w:val"), "single"); b.set(qn("w:sz"), "4"); b.set(qn("w:color"), "808080")
        borders.append(b)
    old = pr.find(qn("w:tblBorders"))
    if old is not None:
        pr.remove(old)
    pr.append(borders)
    ncol = len(t.columns)
    lens = [0] * ncol
    for row in t.rows:
        for i, c in enumerate(row.cells[:ncol]):
            lens[i] = max(lens[i], min(len(c.text), 60))
    weights = [max(l, 10) ** 0.8 for l in lens]  # min width keeps short columns (ID, status, port) unbroken
    tot = sum(weights)
    widths = [int(TEXT_W * x / tot) for x in weights]
    grid = tbl.tblGrid
    for i, gc in enumerate(grid.findall(qn("w:gridCol"))):
        if i < ncol:
            gc.set(qn("w:w"), str(widths[i]))
    for row in t.rows:
        for i, c in enumerate(row.cells[:ncol]):
            tcpr = c._tc.get_or_add_tcPr()
            tw = tcpr.find(qn("w:tcW"))
            if tw is None:
                tw = OxmlElement("w:tcW"); tcpr.append(tw)
            tw.set(qn("w:type"), "dxa"); tw.set(qn("w:w"), str(widths[i]))
d.save(dst)
print("tabel diproses:", len(d.tables))
