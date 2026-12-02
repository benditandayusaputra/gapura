"""Lembar kontak halaman PDF (6 halaman per gambar) untuk pemeriksaan visual."""
import glob, sys
from PIL import Image, ImageDraw
pages = sorted(glob.glob("laporan/build/halaman/h-*.png"))
per = 6
for i in range(0, len(pages), per):
    ims = [Image.open(p) for p in pages[i:i + per]]
    w, h = ims[0].size
    sheet = Image.new("RGB", (w * 3 + 40, h * 2 + 30), "white")
    for k, im in enumerate(ims):
        x, y = (k % 3) * (w + 20), (k // 3) * (h + 30)
        sheet.paste(im, (x, y))
        d = ImageDraw.Draw(sheet)
        d.rectangle([x, y, x + w - 1, y + h - 1], outline="black")
    sheet.save(f"laporan/build/kontak_{i // per + 1:02d}.png")
print(len(pages), "halaman")
