#!/usr/bin/env bash
# Probe every model on a newapi-style gateway for whether it actually executes
# a forced web_search call, by asking each one for today's exact date N times
# and checking whether the response actually shows an executed search call —
# not just whether it *claims* to have searched. A model that skips the search
# usually still answers confidently with a wrong, inconsistent date, so the
# date column matters as much as the executed column.
#
# Usage:
#   ./check-gateway-websearch.sh '<newapi_channel_conn json>' [model[,model...]] [rounds]
#
# The connection arg is the same shape used elsewhere in this project:
#   {"_type":"newapi_channel_conn","key":"sk-...","url":"https://ai.yxkl.cloud"}
#
# model        The model to test. Comma-separate IDs to test more than one.
#              Omit it to discover all models from GET {url}/v1/models.
# rounds       Number of attempts per model; defaults to 3.
#
# The protocol is selected automatically for each model: Claude/Anthropic
# names use {url}/v1/messages and the Anthropic web-search tool; all other
# models use {url}/v1/responses and the OpenAI web-search tool. This makes the
# common invocation read naturally: connection, model, then number of tests.
set -uo pipefail

for bin in curl jq python3; do
  command -v "$bin" >/dev/null 2>&1 || { echo "error: '$bin' is required" >&2; exit 1; }
done

conn="${1:?usage: $0 '<newapi_channel_conn json>' [model[,model...]] [rounds]}"
models_csv="${2:-}"
rounds="${3:-3}"

if [[ $# -gt 3 ]]; then
  echo "error: usage: $0 '<newapi_channel_conn json>' [model[,model...]] [rounds]" >&2
  exit 1
fi

if ! [[ "$rounds" =~ ^[1-9][0-9]*$ ]]; then
  echo "error: rounds must be a positive integer (got '$rounds')" >&2
  exit 1
fi

key=$(jq -r '.key // empty' <<<"$conn")
url=$(jq -r '.url // empty' <<<"$conn")

if [[ -z "$key" || -z "$url" ]]; then
  echo "error: could not parse .key/.url from connection JSON" >&2
  exit 1
fi

base_url="${url%/}"
models_url="${base_url}/v1/models"

# Resolve the API shape from the model name. Most newapi gateways expose
# Claude models under their normal family names; include common Claude product
# names for gateways that omit the literal "claude" prefix.
resolve_family() {
  local model="$1"
  if [[ "$model" =~ [Cc][Ll][Aa][Uu][Dd][Ee]|[Aa][Nn][Tt][Hh][Rr][Oo][Pp][Ii][Cc]|[Ss][Oo][Nn][Nn][Ee][Tt]|[Oo][Pp][Uu][Ss]|[Hh][Aa][Ii][Kk][Uu] ]]; then
    echo "claude"
  else
    echo "openai"
  fi
}

declare -a models
if [[ -n "$models_csv" ]]; then
  IFS=',' read -r -a models <<<"$models_csv"
else
  echo "discovering models from ${models_url} ..." >&2
  models_json=$(curl -sS "$models_url" -H "Authorization: Bearer $key")
  mapfile -t models < <(jq -r '.data[]?.id // empty' <<<"$models_json")
  if [[ ${#models[@]} -eq 0 ]]; then
    echo "error: no models discovered; raw /v1/models response was:" >&2
    echo "$models_json" >&2
    echo "pass model ids explicitly instead: $0 '<conn>' model-a,model-b $rounds" >&2
    exit 1
  fi
fi

today_utc=$(date -u +%F)
echo "protocol detection: automatic" >&2
echo "today (UTC, host clock): $today_utc" >&2
echo "testing ${#models[@]} model(s), $rounds round(s) each: ${models[*]}" >&2

results_file=$(mktemp)
trap 'rm -f "$results_file"' EXIT

question='What is todays exact calendar date? Search the web to confirm the current date, then reply with exactly this JSON and nothing else: {"date": "YYYY-MM-DD"}'

for model in "${models[@]}"; do
  model_family=$(resolve_family "$model")
  if [[ "$model_family" == "openai" ]]; then
    endpoint="${base_url}/v1/responses"
  else
    endpoint="${base_url}/v1/messages"
  fi
  for ((i = 1; i <= rounds; i++)); do
    if [[ "$model_family" == "openai" ]]; then
      payload=$(jq -n --arg model "$model" --arg q "$question" \
        '{model: $model, input: $q, tools: [{type: "web_search"}], tool_choice: "required"}')
      response_with_status=$(curl -sS -X POST "$endpoint" \
        --max-time 60 \
        -w $'\n%{http_code}' \
        -H "Authorization: Bearer $key" \
        -H "Content-Type: application/json" \
        -d "$payload")
      curl_exit=$?
      norm_filter='
        {
          model: $model,
          round: $round,
          error: (.error.message // null),
          num_requests: (.tool_usage.web_search.num_requests // null),
          has_call: (((.output // []) | map(.type) | index("web_search_call")) != null),
          text: ([(.output // [])[] | select(.type == "message") | .content[]?.text] | join(""))
        }'
    else
      payload=$(jq -n --arg model "$model" --arg q "$question" \
        '{model: $model, max_tokens: 1024,
          messages: [{role: "user", content: $q}],
          tools: [{type: "web_search_20250305", name: "web_search"}],
          tool_choice: {type: "tool", name: "web_search"}}')
      response_with_status=$(curl -sS -X POST "$endpoint" \
        --max-time 60 \
        -w $'\n%{http_code}' \
        -H "x-api-key: $key" \
        -H "anthropic-version: 2023-06-01" \
        -H "Content-Type: application/json" \
        -d "$payload")
      curl_exit=$?
      norm_filter='
        {
          model: $model,
          round: $round,
          error: (.error.message // null),
          num_requests: (.usage.server_tool_use.web_search_requests // null),
          has_call: (((.content // []) | map(.type) | index("server_tool_use")) != null),
          text: ([(.content // [])[] | select(.type == "text") | .text] | join(""))
        }'
    fi
    http_status="${response_with_status##*$'\n'}"
    resp="${response_with_status%$'\n'*}"
    response_excerpt=${resp//$'\n'/ }
    response_excerpt=${response_excerpt:0:180}
    if ((curl_exit != 0)); then
      resp=$(jq -cn --arg message "curl failed (exit $curl_exit), HTTP $http_status: $response_excerpt" '{error: {message: $message}}')
    elif ! jq -e . >/dev/null 2>&1 <<<"$resp"; then
      resp=$(jq -cn --arg message "HTTP $http_status: $response_excerpt" '{error: {message: $message}}')
    fi
    jq -c --arg model "$model" --argjson round "$i" "$norm_filter" <<<"$resp" >>"$results_file" 2>/dev/null \
      || echo "{\"model\":\"$model\",\"round\":$i,\"error\":\"unparseable response\",\"num_requests\":null,\"has_call\":false,\"text\":\"\"}" >>"$results_file"
    sleep 1
  done
done

python3 - "$results_file" "$today_utc" <<'PYEOF'
import json
import sys
from collections import OrderedDict

results_path, today = sys.argv[1], sys.argv[2]

rows = OrderedDict()
with open(results_path) as f:
    for line in f:
        line = line.strip()
        if not line:
            continue
        d = json.loads(line)
        rows.setdefault(d["model"], []).append(d)


def extract_date(text):
    text = (text or "").strip()
    if not text:
        return None
    try:
        value = json.loads(text).get("date")
        if value:
            return str(value)
    except Exception:
        pass
    # Non-JSON output (e.g. a Codex-backend model emitting a raw tool call
    # instead of answering) can contain newlines, which would break the
    # single-line table row — collapse whitespace before truncating.
    return " ".join(text.split())[:30]


def extract_error(errors):
    if not errors:
        return "(无)"
    unique = list(OrderedDict.fromkeys(errors))
    value = " / ".join(unique)
    return " ".join(value.split())[:100]


def display_width(s):
    w = 0
    for ch in s:
        o = ord(ch)
        wide = (
            0x1100 <= o <= 0x115F
            or 0x2E80 <= o <= 0xA4CF
            or 0xAC00 <= o <= 0xD7A3
            or 0xF900 <= o <= 0xFAFF
            or 0xFF00 <= o <= 0xFF60
            or 0xFFE0 <= o <= 0xFFE6
            or 0x20000 <= o <= 0x3FFFD
        )
        w += 2 if wide else 1
    return w


def pad(s, width):
    return s + " " * max(0, width - display_width(s))


table = []
for model, entries in rows.items():
    total = len(entries)
    executed = sum(1 for e in entries if e["num_requests"] == 1 or e["has_call"])
    errors = [e["error"] for e in entries if e["error"]]
    dates = [extract_date(e["text"]) or "(empty)" for e in entries if not e["error"]]

    if errors and len(errors) == total:
        search_col = f"⚠ 全部报错({total}次)"
    elif executed == total and total > 0:
        search_col = f"✅ {executed}/{total} 都执行了，num_requests=1"
    else:
        suffix = f"，另有{len(errors)}次报错" if errors else ""
        search_col = f"❌ {executed}/{total} 执行{suffix}"

    if not dates:
        date_col = "(无有效响应)"
    else:
        unique = sorted(set(dates))
        all_correct = all(d == today for d in dates)
        if all_correct:
            date_col = f"{len(dates)}/{len(dates)} 全部正确：{today}"
        elif len(unique) == 1:
            date_col = f"{len(dates)}/{len(dates)} 一致但错误：{unique[0]}"
        else:
            date_col = f"{sum(1 for d in dates if d == today)}/{len(dates)} 正确，互不一致：" + "/".join(dates)

    table.append((model, search_col, date_col, extract_error(errors)))

headers = ["模型", "web_search 执行", f"返回的日期（今天是 {today}）", "错误摘要"]
widths = [
    max([display_width(h)] + [display_width(r[i]) for r in table])
    for i, h in enumerate(headers)
]


def hline(left, mid, right):
    return left + mid.join("─" * (w + 2) for w in widths) + right


def row(cells):
    return "│ " + " │ ".join(pad(c, w) for c, w in zip(cells, widths)) + " │"


print(hline("┌", "┬", "┐"))
print(row(headers))
print(hline("├", "┼", "┤"))
for idx, r in enumerate(table):
    print(row(r))
    if idx != len(table) - 1:
        print(hline("├", "┼", "┤"))
print(hline("└", "┴", "┘"))
PYEOF
