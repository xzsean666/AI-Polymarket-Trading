#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
artifact_dir="${AI_POLYMARKET_PREBUILT_DIR:-deploy/prebuilt}"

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
