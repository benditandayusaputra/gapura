FROM postgres:18.7-trixie@sha256:64c8b0d31e4ab6ea665e8426ea406a94bf52de3c05b3a4a8bf713704eefa9328
RUN apt-get update && apt-get install -y --no-install-recommends postgresql-18-pgaudit && rm -rf /var/lib/apt/lists/*
COPY postgresql.conf /etc/postgresql/postgresql.conf
COPY pg_hba.conf /etc/postgresql/pg_hba.conf
COPY init/ /docker-entrypoint-initdb.d/
COPY gapura-entrypoint.sh /usr/local/bin/gapura-entrypoint.sh
ENTRYPOINT ["/usr/local/bin/gapura-entrypoint.sh"]
CMD ["postgres", "-c", "config_file=/etc/postgresql/postgresql.conf"]
