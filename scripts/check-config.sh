#!/usr/bin/env bash
set -euo pipefail

config_path="${1:-configs/local.example.toml}"

cargo run -p api-server -- --config "$config_path" &
server_pid="$!"

cleanup() {
  kill "$server_pid" >/dev/null 2>&1 || true
}
trap cleanup EXIT

sleep 2
curl -sS http://127.0.0.1:8080/health
