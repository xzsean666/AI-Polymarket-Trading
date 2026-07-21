#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
artifact_dir="${AI_POLYMARKET_PREBUILT_DIR:-deploy/prebuilt}"
shadowsocks_rust_version="${SHADOWSOCKS_RUST_VERSION:-v1.24.0}"
xray_core_version="${XRAY_CORE_VERSION:-v26.3.27}"

cd "$repo_root"

rm -rf \
  "$artifact_dir/bin" \
  "$artifact_dir/configs" \
  "$artifact_dir/prompts" \
  "$artifact_dir/BUILD_INFO"

mkdir -p "$artifact_dir/bin" "$artifact_dir/configs" "$artifact_dir/prompts"

cargo build --release --locked -p api-server

cp target/release/api-server "$artifact_dir/bin/api-server"
chmod 0755 "$artifact_dir/bin/api-server"

# sslocal (shadowsocks-rust) for the in-container SS proxy (scripts/docker-entrypoint.sh).
# Downloaded for the CURRENT machine's arch — matches api-server above, which is
# also built for the current machine. Requires github.com reachability; if this
# host can't reach it, download elsewhere and drop the binary at
# "$artifact_dir/bin/sslocal" before running this script.
case "$(uname -m)" in
  x86_64) ss_arch="x86_64-unknown-linux-gnu" ;;
  aarch64) ss_arch="aarch64-unknown-linux-gnu" ;;
  *)
    printf 'unsupported arch %s for sslocal download; skipping\n' "$(uname -m)" >&2
    ss_arch=""
    ;;
esac
if [[ -n "$ss_arch" ]]; then
  curl -fsSL -o /tmp/sslocal.tar.xz \
    "https://github.com/shadowsocks/shadowsocks-rust/releases/download/${shadowsocks_rust_version}/shadowsocks-${shadowsocks_rust_version}.${ss_arch}.tar.xz"
  tar -xJf /tmp/sslocal.tar.xz -C "$artifact_dir/bin" sslocal
  chmod 0755 "$artifact_dir/bin/sslocal"
  rm -f /tmp/sslocal.tar.xz
fi

# xray (Xray-core) for the in-container VLESS proxy backend (scripts/docker-entrypoint.sh,
# PROXY_TYPE=vless), an alternate to sslocal above. Downloaded for the CURRENT machine's
# arch, same as sslocal. Requires github.com reachability; if this host can't reach it,
# download elsewhere and drop the binary at "$artifact_dir/bin/xray" before running this
# script. Needs `unzip`, installed below if missing.
case "$(uname -m)" in
  x86_64) xray_arch="linux-64" ;;
  aarch64) xray_arch="linux-arm64-v8a" ;;
  *)
    printf 'unsupported arch %s for xray download; skipping\n' "$(uname -m)" >&2
    xray_arch=""
    ;;
esac
if [[ -n "$xray_arch" ]]; then
  if ! command -v unzip >/dev/null 2>&1; then
    apt-get update -qq && apt-get install -y --no-install-recommends unzip >/dev/null
  fi
  curl -fsSL -o /tmp/xray.zip \
    "https://github.com/XTLS/Xray-core/releases/download/${xray_core_version}/Xray-${xray_arch}.zip"
  unzip -p /tmp/xray.zip xray > "$artifact_dir/bin/xray"
  chmod 0755 "$artifact_dir/bin/xray"
  rm -f /tmp/xray.zip
fi

cp -R configs/. "$artifact_dir/configs/"
cp -R prompts/. "$artifact_dir/prompts/"

{
  printf 'app=ai-polymarket-trading\n'
  printf 'binary=api-server\n'
  printf 'built_at=%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    printf 'git_commit=%s\n' "$(git rev-parse HEAD)"
    printf 'git_dirty=%s\n' "$(if git diff --quiet && git diff --cached --quiet; then echo false; else echo true; fi)"
  fi
} > "$artifact_dir/BUILD_INFO"

printf 'prebuilt artifacts written to %s\n' "$artifact_dir"
