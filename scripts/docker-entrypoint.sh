#!/usr/bin/env bash
set -euo pipefail

# If no SS node is configured, run without a proxy (e.g. local/dev, or a host
# that doesn't need one). LLM traffic never uses this proxy regardless (see
# crates/llm-core .no_proxy()); the internal search-API sidecar is excluded via
# [search_api].bypass_proxy. Only Polymarket CLOB/Gamma/Data API calls use it.
if [[ -n "${SS_SERVER:-}" && -n "${SS_SERVER_PORT:-}" && -n "${SS_PASSWORD:-}" ]]; then
  ss_method="${SS_METHOD:-aes-256-gcm}"
  ss_local_port="${SS_LOCAL_PORT:-1080}"
  ss_config=/tmp/sslocal.json

  jq -n \
    --arg server "$SS_SERVER" \
    --argjson server_port "$SS_SERVER_PORT" \
    --arg password "$SS_PASSWORD" \
    --arg method "$ss_method" \
    --argjson local_port "$ss_local_port" \
    '{
      server: $server,
      server_port: $server_port,
      password: $password,
      method: $method,
      local_address: "127.0.0.1",
      local_port: $local_port,
      mode: "tcp_only"
    }' > "$ss_config"

  sslocal -c "$ss_config" &

  for _ in $(seq 1 30); do
    # Plain connect-and-close probe (no bytes written) so sslocal doesn't log
    # a spurious "unsupported socks version" for a non-SOCKS readiness check.
    if timeout 1 bash -c "exec 3<>/dev/tcp/127.0.0.1/${ss_local_port} && exec 3<&- 3>&-" 2>/dev/null; then
      break
    fi
    sleep 0.5
  done

  proxy_url="socks5h://127.0.0.1:${ss_local_port}"
  export HTTP_PROXY="$proxy_url" HTTPS_PROXY="$proxy_url" ALL_PROXY="$proxy_url"
  export http_proxy="$proxy_url" https_proxy="$proxy_url" all_proxy="$proxy_url"
  export NO_PROXY="127.0.0.1,localhost"
  export no_proxy="127.0.0.1,localhost"
fi

exec "$@"
