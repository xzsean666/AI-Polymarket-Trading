#!/usr/bin/env bash
set -euo pipefail

# If no proxy backend is configured, run without a proxy (e.g. local/dev, or a
# host that doesn't need one). LLM traffic never uses this proxy regardless
# (see crates/llm-core .no_proxy()); the internal search-API sidecar is
# excluded via [search_api].bypass_proxy. Only Polymarket CLOB/Gamma/Data API
# calls use it.
#
# PROXY_TYPE selects the backend:
#   ss (default)  - Shadowsocks via sslocal, configured with SS_*
#   vless         - Xray-core VLESS (REALITY), configured with VLESS_*
# Only one backend runs at a time; switching is a single env var + redeploy,
# so a backup node's config can sit in .env unused until needed.

wait_for_local_port() {
  local port="$1"
  for _ in $(seq 1 30); do
    # Plain connect-and-close probe (no bytes written) so the proxy client
    # doesn't log a spurious protocol error for a non-protocol readiness check.
    if timeout 1 bash -c "exec 3<>/dev/tcp/127.0.0.1/${port} && exec 3<&- 3>&-" 2>/dev/null; then
      return 0
    fi
    sleep 0.5
  done
}

export_proxy_env() {
  local local_port="$1"
  local proxy_url="socks5h://127.0.0.1:${local_port}"
  export HTTP_PROXY="$proxy_url" HTTPS_PROXY="$proxy_url" ALL_PROXY="$proxy_url"
  export http_proxy="$proxy_url" https_proxy="$proxy_url" all_proxy="$proxy_url"
  export NO_PROXY="127.0.0.1,localhost"
  export no_proxy="127.0.0.1,localhost"
}

proxy_type="${PROXY_TYPE:-ss}"

if [[ "$proxy_type" == "vless" ]]; then
  : "${VLESS_SERVER:?PROXY_TYPE=vless requires VLESS_SERVER}"
  : "${VLESS_PORT:?PROXY_TYPE=vless requires VLESS_PORT}"
  : "${VLESS_UUID:?PROXY_TYPE=vless requires VLESS_UUID}"

  vless_flow="${VLESS_FLOW:-xtls-rprx-vision}"
  vless_network="${VLESS_NETWORK:-tcp}"
  vless_security="${VLESS_SECURITY:-reality}"
  vless_fp="${VLESS_FP:-chrome}"
  vless_local_port="${VLESS_LOCAL_PORT:-1080}"
  vless_config=/tmp/xray.json

  jq -n \
    --arg server "$VLESS_SERVER" \
    --argjson server_port "$VLESS_PORT" \
    --arg uuid "$VLESS_UUID" \
    --arg flow "$vless_flow" \
    --arg network "$vless_network" \
    --arg security "$vless_security" \
    --arg sni "${VLESS_SNI:-}" \
    --arg fp "$vless_fp" \
    --arg pbk "${VLESS_PBK:-}" \
    --arg sid "${VLESS_SID:-}" \
    --argjson local_port "$vless_local_port" \
    '{
      log: {loglevel: "warning"},
      inbounds: [{
        listen: "127.0.0.1",
        port: $local_port,
        protocol: "socks",
        settings: {auth: "noauth", udp: false}
      }],
      outbounds: [{
        protocol: "vless",
        settings: {
          vnext: [{
            address: $server,
            port: $server_port,
            users: [{id: $uuid, encryption: "none", flow: $flow}]
          }]
        },
        streamSettings: {
          network: $network,
          security: $security,
          realitySettings: {
            serverName: $sni,
            fingerprint: $fp,
            publicKey: $pbk,
            shortId: $sid,
            spiderX: ""
          }
        }
      }]
    }' > "$vless_config"

  xray run -c "$vless_config" &

  wait_for_local_port "$vless_local_port"
  export_proxy_env "$vless_local_port"
elif [[ -n "${SS_SERVER:-}" && -n "${SS_SERVER_PORT:-}" && -n "${SS_PASSWORD:-}" ]]; then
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

  wait_for_local_port "$ss_local_port"
  export_proxy_env "$ss_local_port"
fi

exec "$@"
