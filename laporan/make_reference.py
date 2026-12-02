"""Build laporan/reference.docx from pandoc's default: A4, margin 3 cm, Times New Roman 11 pt,
spasi 1,15, keterangan gambar/tabel, nomor halaman di kaki."""
import subprocess
from docx import Document
from docx.enum.text import WD_ALIGN_PARAGRAPH
from docx.oxml import OxmlElement
from docx.oxml.ns import qn
from docx.shared import Cm, Pt, RGBColor

subprocess.run(["sh", "-c", "pandoc -o /tmp/default.docx --print-default-data-file reference.docx"], check=True)
d = Document("/tmp/default.docx")
for s in d.sections:
    s.page_height, s.page_width = Cm(29.7), Cm(21.0)
    for m in ("left_margin", "right_margin", "top_margin", "bottom_margin"):
        setattr(s, m, Cm(3))
    p = s.footer.paragraphs[0] if s.footer.paragraphs else s.footer.add_paragraph()
    p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    run = p.add_run()
    for tag, text in (("begin", None), (None, "PAGE"), ("end", None)):
        if tag:
            el = OxmlElement("w:fldChar")
            el.set(qn("w:fldCharType"), tag)
        else:
            el = OxmlElement("w:instrText")
            el.set(qn("xml:space"), "preserve")
            el.text = text
        run._r.append(el)


NAMES = {st.name.lower(): st for st in d.styles}


def font(style, size=11, bold=None, italic=None, color=None, before=None, after=None, align=None):
    if style.lower() not in NAMES:
        print("skip style", style)
        return
    st = NAMES[style.lower()]
    st.font.name = "Times New Roman"
    rpr = st.element.get_or_add_rPr()
    rf = rpr.find(qn("w:rFonts"))
    if rf is None:
        rf = OxmlElement("w:rFonts")
    for a in ("w:ascii", "w:hAnsi", "w:cs", "w:eastAsia"):
        rf.set(qn(a), "Times New Roman")
    for a in ("w:asciiTheme", "w:hAnsiTheme", "w:cstheme", "w:eastAsiaTheme"):
        if rf.get(qn(a)) is not None:
            del rf.attrib[qn(a)]
    rpr.append(rf)
    st.font.size = Pt(size)
    if bold is not None:
        st.font.bold = bold
    if italic is not None:
        st.font.italic = italic
    st.font.color.rgb = RGBColor(0, 0, 0) if color is None else color
    pf = st.paragraph_format
    pf.line_spacing = 1.15
    if before is not None:
        pf.space_before = Pt(before)
    if after is not None:
        pf.space_after = Pt(after)
    if align is not None:
        pf.alignment = align


for name in ("Normal", "Body Text", "First Paragraph", "Block Text"):
    font(name, 11, after=6)
font("Compact", 9.5, after=0)
font("Body Text", 11, after=6, align=WD_ALIGN_PARAGRAPH.JUSTIFY)
font("First Paragraph", 11, after=6, align=WD_ALIGN_PARAGRAPH.JUSTIFY)
font("Title", 16, bold=True, after=12, align=WD_ALIGN_PARAGRAPH.CENTER)
font("Subtitle", 13, bold=False, after=12, align=WD_ALIGN_PARAGRAPH.CENTER)
font("Heading 1", 14, bold=True, before=18, after=10, align=WD_ALIGN_PARAGRAPH.LEFT)
font("Heading 2", 12, bold=True, before=12, after=6)
font("Heading 3", 11, bold=True, italic=False, before=10, after=4)
for cap in ("Caption", "Image Caption", "Table Caption"):
    font(cap, 10, italic=False, after=10, align=WD_ALIGN_PARAGRAPH.CENTER)
for code in ("Source Code", "Verbatim Char"):
    if code.lower() in NAMES:
        st = NAMES[code.lower()]
        st.font.name = "Courier New"
        st.font.size = Pt(8.5)
NAMES["heading 1"].paragraph_format.page_break_before = True
d.save("/work/laporan/reference.docx")
print("reference.docx ok")
