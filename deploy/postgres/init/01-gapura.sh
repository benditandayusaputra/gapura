#!/bin/sh
# Skema, peran, RLS, pgAudit, dan data dummy PT Nusa Niaga Digital (semua fiktif).
set -e
psql -v ON_ERROR_STOP=1 -U postgres -d postgres \
  -v pw_order="$SVC_ORDER_DB_PASSWORD" -v pw_customer="$SVC_CUSTOMER_DB_PASSWORD" -v pw_hr="$SVC_HR_DB_PASSWORD" \
  -v colkey="$COL_KEY" -f /docker-entrypoint-initdb.d/schema.sql.in
