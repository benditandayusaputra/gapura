#!/bin/sh
# just laporan: laporan/sumber/*.md -> DOCX (pandoc + reference.docx) -> daftar isi diperbarui -> PDF (LibreOffice),
# lalu setiap halaman PDF dirender ke PNG di laporan/build/halaman untuk diperiksa.
cd "$(dirname "$0")/.."
export MSYS_NO_PATHCONV=1
W="$(pwd -W 2>/dev/null || pwd)"
docker run --rm -v "$W":/work -w /work gapura/reporter:trixie sh -c '
  set -e
  mkdir -p laporan/build/halaman && rm -f laporan/build/halaman/*.png
  python3 laporan/make_reference.py
  rsvg-convert -h 300 laporan/glyph.svg > laporan/build/glyph.png
  pandoc laporan/sumber/*.md --from markdown+pipe_tables+implicit_figures+link_attributes --resource-path=.:laporan:bukti \
    --reference-doc=laporan/reference.docx -M lang=id-ID \
    -o laporan/build/pandoc0.docx
  python3 laporan/postdocx.py laporan/build/pandoc0.docx laporan/build/pandoc.docx
  soffice --headless --norestore --accept="socket,host=localhost,port=2002;urp;" >/dev/null 2>&1 &
  python3 laporan/convert.py /work/laporan/build/pandoc.docx /work/laporan/Laporan_Uji_Prototipe_GAPURA.docx /work/laporan/Laporan_Uji_Prototipe_GAPURA.pdf
  kill %1 2>/dev/null || true
  pdftoppm -r 60 -png laporan/Laporan_Uji_Prototipe_GAPURA.pdf laporan/build/halaman/h
  echo "halaman: $(ls laporan/build/halaman | wc -l)"'
