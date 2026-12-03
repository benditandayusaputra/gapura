#!/bin/sh
# Copy the rotating SVID into a postgres-owned location (0600) and reload TLS every 10 minutes.
set -e
install_tls() {
  mkdir -p /var/lib/postgresql/tls
  cp /run/svid/postgres.crt /var/lib/postgresql/tls/server.crt
  cp /run/svid/postgres.key /var/lib/postgresql/tls/server.key
  cp /run/svid/ca.crt /var/lib/postgresql/tls/ca.crt
  chown -R postgres:postgres /var/lib/postgresql/tls
  chmod 600 /var/lib/postgresql/tls/server.key
}
install_tls
mkdir -p /var/log/postgresql && chown postgres:postgres /var/log/postgresql
( while sleep 600; do install_tls; su postgres -c "pg_ctl reload -D $PGDATA" >/dev/null 2>&1 || true; done ) &
exec docker-entrypoint.sh "$@"
