#!/usr/bin/env bash
set -e

HAS_SECRET=false

for arg in "$@"; do
	case "$arg" in
	--has-secret)
		HAS_SECRET=true
		;;
	esac
done

if [ "$1" != "" ]; then
	SERVICE_NAME="$1"
fi

if [ "$SERVICE_NAME" = "" ]; then
	echo "SERVICE_NAME is not set (env or arg)"
	exit 1
fi

echo "Starting service: $SERVICE_NAME"

if [ "$HAS_SECRET" = true ]; then
	exec cargo watch \
		-w "services/${SERVICE_NAME}" \
		-x "run --bin ${SERVICE_NAME} serve -c /app/config/config.yaml -s /app/config/secret.yaml"
else
	exec cargo watch \
		-w "services/${SERVICE_NAME}" \
		-x "run --bin ${SERVICE_NAME} serve -c /app/config/config.yaml"
fi
