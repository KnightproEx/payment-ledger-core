#!/usr/bin/env bash
set -e

createdb -U "$POSTGRES_USER" auth_db
createdb -U "$POSTGRES_USER" user_db
createdb -U "$POSTGRES_USER" payment_db
createdb -U "$POSTGRES_USER" wallet_db
createdb -U "$POSTGRES_USER" transaction_db
createdb -U "$POSTGRES_USER" ledger_db
createdb -U "$POSTGRES_USER" audit_db
