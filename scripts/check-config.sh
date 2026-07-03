#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/.." && pwd)"
config_path="${1:-configs/local.example.toml}"
if [[ "$config_path" != /* ]]; then
  config_path="$repo_root/$config_path"
fi

cd "$repo_root"

env_file="${AI_POLYMARKET_ENV_FILE:-}"
if [[ -z "$env_file" && -f "$repo_root/.env.production" && "$(basename "$config_path")" == production* ]]; then
  env_file="$repo_root/.env.production"
fi
if [[ -n "$env_file" ]]; then
  if [[ "$env_file" != /* ]]; then
    env_file="$repo_root/$env_file"
  fi
  if [[ ! -f "$env_file" ]]; then
    echo "configured env file $env_file does not exist" >&2
    exit 1
  fi
  set -a
  # shellcheck disable=SC1090
  source "$env_file"
  set +a
  echo "loaded env file $env_file"
fi

health_url="${AI_POLYMARKET_HEALTH_URL:-http://127.0.0.1:${AI_POLYMARKET_HTTP_PORT:-8080}/health}"
max_attempts="${AI_POLYMARKET_HEALTH_ATTEMPTS:-90}"

if curl -fsS "$health_url" >/dev/null 2>&1; then
  echo "health URL $health_url is already responding before startup; refusing to treat an existing service as this config check" >&2
  exit 1
fi

cargo run -p api-server -- --config "$config_path" &
server_pid="$!"

cleanup() {
  kill "$server_pid" >/dev/null 2>&1 || true
}
trap cleanup EXIT

for ((attempt = 1; attempt <= max_attempts; attempt++)); do
  if ! kill -0 "$server_pid" >/dev/null 2>&1; then
    echo "api-server exited before health check passed" >&2
    wait "$server_pid"
    exit $?
  fi

  if response="$(curl -fsS "$health_url" 2>/dev/null)"; then
    if ! kill -0 "$server_pid" >/dev/null 2>&1; then
      echo "health URL responded but api-server process already exited" >&2
      wait "$server_pid"
      exit $?
    fi
    printf '%s\n' "$response"
    exit 0
  fi

  sleep 1
done

echo "api-server did not become healthy at $health_url after $max_attempts attempts" >&2
exit 1
