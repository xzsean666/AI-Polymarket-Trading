#!/usr/bin/env bash
set -euo pipefail

base_url="${1:-http://ssr:10000}"
query="${2:-OpenAI}"

curl --noproxy '*' -sS "$base_url/search" \
  -H 'Content-Type: application/json' \
  -d "{\"query\":\"$query\",\"sources\":[\"news\",\"reddit\"]}"
