#!/bin/sh
# Builds and runs the e2e suite with Docker or Podman, then removes the stack.
# Set COMPOSE to override the command, e.g. COMPOSE=podman-compose.
set -eu

if [ -z "${COMPOSE:-}" ]; then
    if command -v docker >/dev/null 2>&1; then
        COMPOSE="docker compose"
    else
        COMPOSE="podman compose"
    fi
fi

file="$(dirname "$0")/docker-compose.yml"

cleanup() {
    $COMPOSE -f "$file" down
}
trap cleanup EXIT
trap 'exit 130' INT TERM

$COMPOSE -f "$file" build
$COMPOSE -f "$file" run --rm e2e
