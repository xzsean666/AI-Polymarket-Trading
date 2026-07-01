# Build And Usage Instructions

This repository now contains a Rust MVP for an AI Polymarket trading agent.
The implemented path supports research and dry-run workflows. Live Polymarket
order submission is intentionally guarded and returns a rejected response until
a signed CLOB adapter is implemented.

## Current State

Implemented:

- Rust workspace with crates under `crates/`.
- API server under `apps/api-server`.
- Shared typed domain contracts.
- Prompt manager.
- Heuristic local LLM provider.
- OpenAI Responses API adapter behind the LLM trait.
- Search Intelligence API client.
- Polymarket Gamma public-search market finder.
- Reasoning engine.
- Risk engine with conservative exposure, daily-loss, stop-loss, no
  bidirectional-position, and no averaging-down gates.
- Guarded trade engine with dry-run support.
- File-based append-only audit writer.
- Example configs under `configs/`.
- Prompt templates under `prompts/`.

Not implemented:

- Signed Polymarket CLOB live order submission.
- Account position reader.
- Automatic stop-loss sell/reduce orders.
- API authentication.
- Persistent database backend.
- Backtesting engine.

## Prerequisites

Expected local tools:

- Rust stable toolchain.
- Cargo.
- `rustfmt`.
- `clippy`.
- `curl`.
- `jq` for manual JSON inspection.

Expected external services for full workflow:

- Search Intelligence API.
- Polymarket Gamma public API.
- Optional LLM provider API.

Current Search Intelligence API from local docs:

```text
Base URL: http://ssr:10000
Health:   GET /health
Search:   POST /search
```

From the workstation, bypass local proxy when testing SSR host ports:

```bash
curl --noproxy '*' http://ssr:10000/health
```

## Verify

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

## E2E Tests

Default E2E tests use mocked Search API and Polymarket responses. They do not
need secrets or external network:

```bash
cargo test -p app-orchestrator --test e2e_workflow
cargo test -p api-server --test http_e2e
scripts/run-e2e.sh
```

Live E2E tests are ignored by default and require `.env.test`:

```bash
cargo test -p llm-core --test live_openai -- --ignored --nocapture
cargo test -p app-orchestrator --test live_e2e -- --ignored --nocapture
scripts/run-e2e.sh live
```

`.env.test` is intentionally ignored by git. Use `.env.test.example` as the
field reference.

Minimum `.env.test` for live AI tests:

```bash
OPENAI_API_KEY=
OPENAI_BASE_URL=http://joe-ubuntu:8317/v1/responses
```

Optional overrides include `OPENAI_MODEL`, Search API URL, Gamma API URL, and
E2E market-selection bounds. Codex CLI variables such as `CODEX_HOME` or
`CODEX_MODEL_PROVIDER` are not used by this Rust project.

The full live dry-run picks one real market from the current Polymarket top 100
active markets, preferring a YES price between `AI_POLYMARKET_E2E_MIN_YES_PRICE`
and `AI_POLYMARKET_E2E_MAX_YES_PRICE`. It can try up to
`AI_POLYMARKET_E2E_MARKET_ATTEMPTS` candidates so public-search volatility does
not fail the test on the first candidate. It prints the selected market ID,
question, YES/NO token IDs, AI action, chosen token ID when applicable, risk
reason, portfolio position count, and audit path.

## Run API Server

Default local config:

```bash
cargo run -p api-server -- --config configs/local.example.toml
```

Default bind address:

```text
http://127.0.0.1:8080
```

Health check:

```bash
curl -sS http://127.0.0.1:8080/health | jq
```

Create a dry-run:

```bash
curl -sS http://127.0.0.1:8080/runs \
  -H 'Content-Type: application/json' \
  -d '{
    "question": "Will OpenAI release GPT-6 before 2027?",
    "execution_mode": "dry_run",
    "max_order_amount": 5,
    "search_sources": ["news", "reddit"],
    "portfolio_snapshot": {
      "positions": [],
      "total_exposure": 0,
      "daily_realized_pnl": 0,
      "updated_at": null
    }
  }' | jq
```

Audit output is written under `data/audit/` by default. The API response includes
the concrete `audit_path`.

## Risk Controls

The default risk configuration is intentionally conservative:

- `max_single_order_amount = 5.0`
- `max_market_exposure = 15.0`
- `max_total_exposure = 50.0`
- `max_open_markets = 10`
- `max_daily_loss = 10.0`
- `max_unrealized_loss_per_market = 5.0`
- `stop_loss_fraction = 0.15`
- `allow_averaging_down = false`

The risk engine rejects orders when a same-market opposite-side position already
exists, when an existing same-side position is losing and averaging down is
disabled, or when a position has crossed the configured stop-loss threshold.
When `max_open_markets` is reached, new-market entries are rejected, but the
agent may still process markets already present in the portfolio snapshot.
Current dry-run workflows pass an empty portfolio snapshot because the account
position reader is not implemented yet. The snapshot is still included in API
responses and audit records so the live account reader can be wired into the
same interface later.

Market discovery uses `polymarket.market_limit = 100` by default for MVP. If a
candidate market is already present in the request `portfolio_snapshot`, that
held market is selected before otherwise similar new-market candidates.

## Run Modes

### `research_only`

- Generates search queries.
- Calls Search API.
- Analyzes evidence.
- Finds market candidates.
- Writes audit record.
- Does not create or submit orders.

### `dry_run`

- Default mode.
- Runs the full workflow through risk checks.
- Creates a simulated local order only when risk allows it.
- Writes audit record.
- Does not submit exchange orders.

### `live_trade`

- Requires `risk.allow_live_trading = true`.
- Still does not submit exchange orders in the current code.
- The guarded trade engine returns a rejected response saying a signed CLOB
  adapter is required.

This is intentional. Authenticated Polymarket trading should be implemented as
a separate, reviewed adapter with official CLOB signing behavior.

## Configuration

Example configs:

```text
configs/local.example.toml
configs/production.example.toml
```

Required sections:

- `application`
- `llm`
- `search_api`
- `polymarket`
- `risk`
- `audit`
- `prompts`

Secrets must not be committed. For OpenAI usage, set the environment variable
named by `llm.api_key_env`, currently `OPENAI_API_KEY`.

`search_api.bypass_proxy = true` is the default because the current SSR Search
API is reached directly with the same behavior as `curl --noproxy '*'`.

## LLM Provider

Default local mode uses:

```toml
[llm]
provider = "heuristic"
```

This provider is deterministic and conservative. It is useful for dry-run
plumbing tests but should not be treated as a real trading model.

OpenAI mode:

```toml
[llm]
provider = "openai"
model = "gpt-4.1-mini"
api_key_env = "OPENAI_API_KEY"
base_url = "https://api.openai.com/v1/responses"
```

The OpenAI adapter expects JSON output that matches the shared Rust types. For
live E2E, `.env.test` can override the endpoint with `OPENAI_BASE_URL` and the
model with `OPENAI_MODEL`.

## Helper Scripts

Search API smoke test:

```bash
scripts/smoke-search-api.sh http://ssr:10000 OpenAI | jq
```

Local API health helper:

```bash
scripts/check-config.sh configs/local.example.toml
```

## Development Workflow

1. Read `Agent.md`.
2. Read `docs/ARCHITECTURE.md`.
3. Read `docs/SPEC.md`.
4. Read `docs/EXTERNAL_DOCS.md`.
5. Keep business logic in the relevant crate.
6. Keep external APIs behind traits.
7. Add tests for every risk rule and adapter parser.
8. Keep live trading disabled until the signed CLOB adapter is reviewed.

## Git Workflow

After each major step:

```bash
git add .
git commit -m "feat: <describe current step>"
```

Do not push unless the user explicitly asks.
