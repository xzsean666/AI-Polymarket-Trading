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
- Polymarket Data API read-only account snapshot client.
- Reasoning engine.
- Risk engine with conservative exposure, daily-loss, stop-loss, no
  bidirectional-position, and no averaging-down gates.
- Guarded trade engine with dry-run support.
- Optional API-key authentication for all non-health HTTP endpoints.
- File-based append-only audit writer.
- Account-level AI trading record and PnL trend JSONL store.
- Example configs under `configs/`.
- Prompt templates under `prompts/`.

Not implemented:

- Signed Polymarket CLOB live order submission.
- Signed Polymarket account/order reader.
- Automatic stop-loss sell/reduce orders.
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
the concrete `audit_path` and `trading_record_path`.

If this HTTP service is exposed outside a private network, protect it with a
reverse proxy, firewall, or by setting `[application] api_key_env` to an
environment variable name. This is service-level HTTP access control only; it is
not a Polymarket trading credential.

## Account Records, PnL Trend, And Loss Learning

The system now maintains per-account and cross-account append-only JSONL files:

- `data/trading-records/<account>/ai-trades.jsonl`
- `data/trading-records/<account>/pnl-trend.jsonl`
- `data/trading-records/<account>/position-outcomes.jsonl`
- `data/trading-records/accounts.jsonl`

`ai-trades.jsonl` records every AI run for the configured account: question,
selected market, decision, risk result, portfolio snapshot, order request,
order response, linked audit file, and a compact `decision_trace`.

The complete LLM processing is preserved in the linked `audit_path` under
`data/audit/`: rendered prompts, raw LLM outputs, search evidence, market
candidates, selected market, risk result, and order data. `ai-trades.jsonl`
keeps the compact fields needed for scanning and joins:

- prompt names and versions
- LLM output count
- search keywords and queries
- evidence count and source counts
- oldest/newest evidence timestamps
- `timeline_summary`, `source_quality`, and `confidence_cap_reason` when the
  LLM returned them

`pnl-trend.jsonl` records account-level PnL snapshots sampled from Polymarket
Data API positions/trades/value:

- total position value
- initial position value
- unrealized cash PnL
- realized PnL
- total PnL
- total bought
- open position count
- recent trade count and notional

The PnL trend is a local sampling series. It is appended whenever account sync
runs, not a claim that Polymarket exposes a complete historical equity curve.

`position-outcomes.jsonl` records every position observed during account sync,
including:

- condition ID, token ID, side, title, slug
- size, average price, current price, current value
- realized PnL, cash/unrealized PnL, total PnL, percent PnL
- whether the position is currently losing
- a machine-readable `loss_reason`
- matched AI entry attribution when an accepted AI order exists
- learning notes pointing back to the relevant audit file

Only accepted AI entry orders are used for AI attribution. Dry-run records,
manual positions, external positions, or pre-logging positions are marked as
unattributed instead of pretending the AI caused them.

`accounts.jsonl` is the cross-account activity log. It records which account
was active when an AI run, PnL sample, or position outcome sample was recorded
and points to the per-account JSONL file. If `POLYMARKET_USER_ADDRESS` or
`POLYMARKET_FUNDER` changes, a new account directory is used automatically and
the switch is visible in
`accounts.jsonl`.

Read-only account endpoints:

```bash
curl -sS http://127.0.0.1:8080/account/snapshot | jq
curl -sS 'http://127.0.0.1:8080/account/pnl-trend?limit=500' | jq
curl -sS 'http://127.0.0.1:8080/account/position-outcomes?limit=500' | jq
curl -sS 'http://127.0.0.1:8080/trading-records?limit=500' | jq
curl -sS 'http://127.0.0.1:8080/accounts/log?limit=500' | jq
```

## Risk Controls

The default risk configuration is intentionally conservative:

- `max_single_order_amount = 1.0`
- `max_market_exposure = 2.0`
- `max_total_exposure = 4.5`
- `max_open_markets = 3`
- `max_daily_loss = 1.0`
- `max_unrealized_loss_per_market = 0.75`
- `stop_loss_fraction = 0.15`
- `allow_averaging_down = false`
- `min_held_side_probability = 0.52`
- `min_held_position_edge = 0.03`
- `max_probability_deterioration = 0.08`
- `max_market_time_to_close_seconds = 432000` (5 days)
- `near_close_window_seconds = 86400` (24 hours)
- `min_near_close_probability_edge = 0.15`
- `max_near_close_side_price = 0.90`
- `min_evidence_items = 5`
- `min_evidence_sources = 2`

The risk engine rejects orders when a same-market opposite-side position already
exists, when an existing same-side position is losing and averaging down is
disabled, or when a position has crossed the configured stop-loss threshold.
When `max_open_markets` is reached, new-market entries are rejected, but the
agent may still process markets already present in the portfolio snapshot.

For Polymarket binary markets, same-market checks use both Gamma `market_id` and
`condition_id`. This matters because Data API positions are condition-level
while Gamma market discovery has its own market ID. Holding YES and opening NO,
or holding NO and opening YES, is rejected as `opposing_position_exists`.

New buys are also bounded by market close timing and evidence coverage. By
default, a market must close within 5 days, and markets in the final 24 hours
need at least 15 percentage points of probability edge while rejecting side
prices at or above 90%. The workflow counts deduplicated search/media evidence
that is related to the selected market and requires at least 5 items from at
least 2 source categories before risk can allow a buy.

The conservative held-position probability stop is layered:

- `min_held_side_probability`: absolute floor. Default examples use `0.52`: if
  the AI confidently estimates a held YES position below 52% YES probability, or
  a held NO position below 52% NO probability, risk returns
  `position_probability_stop_loss`.
- `min_held_position_edge`: cost floor. Default examples use `0.03`: a held
  token must still have at least 3 percentage points of estimated probability
  edge over its average entry price. If YES was bought at `0.60` and the current
  confident AI YES estimate is `0.55`, risk stops even though `0.55` is above
  the absolute `0.52` floor.
- `max_probability_deterioration`: thesis-deterioration floor. Default examples
  use `0.08`: if the accepted AI entry record says the held side probability was
  `0.70` and a later confident estimate is `0.61`, the 9 point deterioration
  returns `position_probability_stop_loss`.

Accepted live AI order records can enrich later portfolio snapshots with the
entry held-side probability and entry edge. Dry-run records are intentionally
not treated as real entry signals for account PnL/risk. Current code records a
probability stop as an exit/stop-loss signal and still does not submit a real
sell/reduce order until a signed CLOB exit adapter is implemented and reviewed.
When account sync is disabled or no account address is configured, dry-run
workflows use the request portfolio snapshot or an empty snapshot. The snapshot
is still included in API responses and audit records.

When `[account] sync_positions_on_run = true` and a Polymarket address is
configured, the workflow loads the account snapshot from Polymarket Data API
before risk evaluation and uses that server-side snapshot instead of trusting a
client-supplied portfolio snapshot.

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
- `observability`

Secrets must not be committed. For OpenAI usage, set the environment variable
named by `llm.api_key_env`, currently `OPENAI_API_KEY`.

Production environment variables:

```text
.env.production.example
```

The API server reads process environment variables; it does not automatically
load `.env.production` from disk. Inject the file with your process manager,
Docker `env_file`, systemd `EnvironmentFile`, or a shell wrapper such as:

```bash
set -a
. ./.env.production
set +a
cargo run -p api-server
```

Minimum production environment:

```bash
AI_POLYMARKET_CONFIG=configs/production.example.toml
OPENAI_API_KEY=
OPENAI_BASE_URL=http://joe-ubuntu:8317/v1/responses
AI_POLYMARKET_SEARCH_API_BASE_URL=http://ssr:10000
AI_POLYMARKET_DEBUG=false
POLYMARKET_USER_ADDRESS=
POLYMARKET_PK=
POLYMARKET_FUNDER=
AI_POLYMARKET_DATA_API_BASE_URL=https://data-api.polymarket.com
AI_POLYMARKET_SYNC_ACCOUNT_ON_RUN=true
AI_POLYMARKET_TRADING_RECORDS_DIR=data/trading-records
AI_POLYMARKET_MIN_HELD_SIDE_PROBABILITY=0.52
AI_POLYMARKET_MIN_HELD_POSITION_EDGE=0.03
AI_POLYMARKET_MAX_PROBABILITY_DETERIORATION=0.08
```

The current runtime requires `OPENAI_API_KEY` when the selected config uses
`[llm] provider = "openai"`. `AI_POLYMARKET_CONFIG` is required only when you
want the process environment to select the production TOML instead of passing
`--config configs/production.example.toml` on the command line.

`OPENAI_BASE_URL` overrides `llm.base_url` from TOML. Use it when routing through
the local AI proxy. `AI_POLYMARKET_SEARCH_API_BASE_URL` overrides
`search_api.base_url` from TOML. In the SSR deployment this should usually be
`http://ssr:10000`.

For Polymarket credentials, keep the production `.env` minimal and match the
`polymarket-live-trader` convention:

- `POLYMARKET_USER_ADDRESS`: account address used for read-only Data API account
  snapshots.
- `POLYMARKET_PK`: signer EOA private key.
- `POLYMARKET_FUNDER`: Polymarket deposit/proxy address for proxy/safe wallet
  flows. If `POLYMARKET_USER_ADDRESS` is not set, this is used as the read-only
  account key.

Do not put real Polymarket addresses in TOML. The example configs intentionally
omit account addresses; runtime addresses come from `.env.production`,
Docker `env_file`, systemd `EnvironmentFile`, or the process environment.

`POLYMARKET_PK` stays environment-only. It is not written into audit records,
account logs, AI trading records, or PnL trend files.

Do not add `POLYMARKET_API_KEY`, `POLYMARKET_API_SECRET`, or
`POLYMARKET_PASSPHRASE` unless a later adapter explicitly requires them.

Optional environment overrides:

- `OPENAI_MODEL` or `AI_POLYMARKET_LLM_MODEL`.
- `AI_POLYMARKET_LLM_BASE_URL` as an alias for `OPENAI_BASE_URL`.
- `AI_POLYMARKET_GAMMA_BASE_URL` when overriding Polymarket Gamma.
- `AI_POLYMARKET_DEBUG=true` to enable detailed workflow diagnostics.

`search_api.bypass_proxy = true` is the default because the current SSR Search
API is reached directly with the same behavior as `curl --noproxy '*'`.

## Debug Logging

Debug mode can be enabled in TOML:

```toml
[observability]
debug_mode = true
```

or at runtime:

```bash
AI_POLYMARKET_DEBUG=true cargo run -p api-server -- --config configs/production.example.toml
```

When debug mode is enabled and `RUST_LOG` is not set, the API server enables
debug logs for the project crates while keeping dependency logs at `info`.
`RUST_LOG` still takes precedence for manual overrides.

The workflow emits a `workflow step` log for each major phase:

- `01_resolve_request`
- `02_build_search_plan`
- `03_collect_search_evidence`
- `04_find_markets`
- `05_select_market`
- `06_analyze_evidence`
- `07_enrich_decision`
- `08_evaluate_risk`
- `09_build_and_execute_order`
- `10_write_audit`
- `11_return_response`

Detailed debug logs include request shape, selected execution mode, search
queries, Search API source statuses, Polymarket market candidate counts, LLM
decision summaries, risk rule reason codes, guarded trade-executor decisions,
and audit file paths. Secrets such as `OPENAI_API_KEY`, `POLYMARKET_PK`, and
`POLYMARKET_FUNDER` are not logged.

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
