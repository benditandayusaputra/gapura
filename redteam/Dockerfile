# Penyerang + runner tes skenario (hanya di z1-internet: satu-satunya sasaran yang terjangkau adalah gateway).
FROM python:3.13.18-slim-trixie@sha256:168d3a5d10f2152f8e8d77b6843ac82c22a846cfefeef7afdf9aa630404e82a7
RUN apt-get update && apt-get install -y --no-install-recommends openssl curl netcat-openbsd libatomic1 \
    && rm -rf /var/lib/apt/lists/*
COPY requirements.txt /tmp/requirements.txt
RUN pip install --no-cache-dir -r /tmp/requirements.txt && playwright install --with-deps chromium && rm -rf /var/lib/apt/lists/*
WORKDIR /redteam
COPY . /redteam
ENV PYTHONUNBUFFERED=1 PYTHONDONTWRITEBYTECODE=1
CMD ["python", "agent.py"]
