#!/usr/bin/env bash
set -euo pipefail

config_path="${1:-configs/local.example.toml}"
health_url="${AI_POLYMARKET_HEALTH_URL:-http://127.0.0.1:8080/health}"
max_attempts="${AI_POLYMARKET_HEALTH_ATTEMPTS:-30}"

cargo run -p api-server -- --config "$config_path" &
server_pid="$!"

cleanup() {
  kill "$server_pid" >/dev/null 2>&1 || true
}
trap cleanup EXIT

for ((attempt = 1; attempt <= max_attempts; attempt++)); do
  if response="$(curl -fsS "$health_url" 2>/dev/null)"; then
    printf '%s\n' "$response"
    exit 0
  fi

  if ! kill -0 "$server_pid" >/dev/null 2>&1; then
    echo "api-server exited before health check passed" >&2
    wait "$server_pid"
    exit $?
  fi

  sleep 1
done

echo "api-server did not become healthy at $health_url after $max_attempts attempts" >&2
exit 1
