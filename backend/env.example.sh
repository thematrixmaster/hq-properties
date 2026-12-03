#!/bin/bash

export POSTGRES_USER=postgres
export POSTGRES_PASSWORD=changeme
export POSTGRES_DB_URL=0.0.0.0
export POSTGRES_DB=dbname
export DATABASE_URL="postgres://${POSTGRES_USER}:${POSTGRES_PASSWORD}@${POSTGRES_DB_URL}/${POSTGRES_DB}"

# We need to bind to 0.0.0.0 inside the container
# ROCKET_ENV production already forces this in the image normally
export ROCKET_ADDRESS=0.0.0.0
export ROCKET_DATABASES="{db={url="${DATABASE_URL}"}}"

# --- Email alerts for new inbox submissions (optional) ---
# Leave these unset and no mail is sent; forms keep working either way.
# Resend's free tier (3,000/month) works with the port 465 implicit TLS that
# notify.rs uses. SMTP_FROM is REQUIRED because SMTP_USER here is a login,
# not an address. Put the real API key in a Docker secret, never in this file.
# export SMTP_HOST=smtp.resend.com
# export SMTP_USER=resend
# export SMTP_PASSWORD=your-resend-api-key
# export SMTP_FROM=alerts@hqproperties.ca
# export NOTIFY_TO=you@example.com
# export ADMIN_URL=https://admin.hqproperties.ca
