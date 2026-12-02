# Pembangun laporan: pandoc (Markdown ke DOCX), LibreOffice (perbarui daftar isi, DOCX ke PDF), poppler (PDF ke PNG).
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
RUN sed -i 's/Components: main/Components: main contrib/' /etc/apt/sources.list.d/debian.sources \
 && apt-get update \
 && echo "ttf-mscorefonts-installer msttcorefonts/accepted-mscorefonts-eula select true" | debconf-set-selections \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      pandoc libreoffice-writer-nogui python3-uno python3-docx poppler-utils librsvg2-bin \
      ttf-mscorefonts-installer fonts-liberation fontconfig ca-certificates \
 && fc-cache -f && rm -rf /var/lib/apt/lists/*
WORKDIR /work
