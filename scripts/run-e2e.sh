#!/usr/bin/env bash
set -euo pipefail

mode="${1:-mock}"

cargo test -p app-orchestrator --test e2e_workflow
cargo test -p api-server --test http_e2e

if [[ "$mode" == "live" ]]; then
  test -f .env.test
  cargo test -p llm-core --test live_openai -- --ignored --nocapture
  cargo test -p app-orchestrator --test live_e2e -- --ignored --nocapture
fi
