# Next Session Handoff

Last updated: 2026-07-01.

## Current Progress

Step 4 implementation has started and the MVP code is in place. The project now
builds as a Rust workspace and supports end-to-end research/dry-run workflows
through an HTTP API.

Completed earlier commits:

- `4c7c582 feat: add architecture design docs`
- `4dc7d38 feat: add system specification docs`
- `7e1fff3 feat: add context handoff docs`

The implementation commit should include the Rust workspace, configs, prompts,
scripts, and updated docs.

## Architecture Summary

Primary flow:

```text
User Question
  -> Prompt Manager
  -> LLM Core
  -> Search Client
  -> Reasoning Engine
  -> Market Finder
  -> Risk Engine
  -> Trade Engine
  -> Audit Log
```

Important boundaries:

- LLM reasoning may propose a decision but cannot place orders.
- Risk engine is a hard gate before execution.
- Trade engine is the only module allowed to handle order execution.
- Current trade engine supports dry-run and rejects live execution.
- Audit logging is mandatory for every completed run.
- Search API is external; this repo does not implement crawlers.
- Market discovery is read-only through Polymarket Gamma public search.

## Completed Parts

Implemented files and modules:

- `Cargo.toml`
  - Workspace definition and shared dependency versions.

- `crates/shared-types`
  - Cross-crate data contracts for questions, search, markets, decisions, risk,
    orders, audit records, and config.

- `crates/prompt-manager`
  - Prompt file loading, version parsing, and `{{variable}}` rendering.

- `crates/llm-core`
  - `LlmProvider` trait.
  - Conservative `HeuristicLlmProvider`.
  - `OpenAiResponsesProvider` adapter.

- `crates/search-client`
  - `SearchProvider` trait.
  - Search Intelligence API client for `POST /search`.
  - Source status and result normalization.

- `crates/market-finder`
  - `MarketFinder` trait.
  - Polymarket Gamma `/public-search` reader.
  - Parser for stringified token IDs and outcome prices.
  - Uses the original user question first for market lookup, then falls back to
    LLM-generated keyword search when no candidates are found.
  - MVP default market search limit is 100 candidates.

- `crates/reasoning-engine`
  - Prompt/LLM orchestration for search planning and evidence analysis.

- `crates/risk-engine`
  - Confidence, edge, liquidity, market status, token ID, amount, live-trade,
    exposure, maximum open-market count, daily-loss, stop-loss, no
    bidirectional-position, and no averaging-down checks.

- `crates/trade-engine`
  - Order request builder.
  - Dry-run execution.
  - Live execution guard that rejects until signed CLOB support exists.

- `crates/audit-log`
  - File audit writer using create-new JSON files under `data/audit/`.

- `crates/app-orchestrator`
  - Full workflow orchestration and config loading.
  - Passes a portfolio snapshot into the risk engine and writes that snapshot
    into audit records and API responses.
  - Prioritizes matching markets already present in the portfolio snapshot
    before otherwise similar new-market candidates.

- `apps/api-server`
  - `GET /health`.
  - `POST /runs`.

- `configs/`
  - Local and production example TOML configs.

- `prompts/`
  - Initial versioned prompt templates.

- `scripts/`
  - Search API smoke helper.
  - Local config/server health helper.

## Verification Completed

These commands passed:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
scripts/run-e2e.sh live
```

Runtime smoke test passed on `http://127.0.0.1:8080`:

- `GET /health` returned `{"status":"ok"}`.
- `POST /runs` with `Will OpenAI release GPT-6 before 2027?` returned
  `status=completed`, `decision=needs_review`, `selected_market=null`, and
  `risk_result.reason_code=decision_not_executable`.
- Audit file was written under `data/audit/`.

E2E coverage added after the MVP implementation:

- `crates/app-orchestrator/tests/e2e_workflow.rs`: 7 mock E2E tests covering
  dry-run audit output, research-only no-order behavior, ambiguous market
  handling, loose market rejection, source failure audit preservation,
  portfolio snapshot preservation, and empty question rejection.
- `apps/api-server/tests/http_e2e.rs`: 3 HTTP E2E tests covering `/health`,
  `/runs`, and API error response behavior.
- `crates/llm-core/tests/live_openai.rs`: ignored live AI proxy test using
  `.env.test`.
- `crates/app-orchestrator/tests/live_e2e.rs`: ignored live dry-run through AI
  proxy, SSR Search API, Polymarket public search, and audit writing.
- `scripts/run-e2e.sh`: runs mock E2E by default; `scripts/run-e2e.sh live`
  runs ignored live E2E.

Latest live E2E results on 2026-07-01 after risk hardening:

- AI proxy test passed.
- Full live dry-run passed in about 68 seconds.
- Updated full live dry-run now selects one real market from the current
  Polymarket top 100 active markets. The latest run selected market `558936`,
  `Will France win the 2026 FIFA World Cup?`, with YES price `0.3275`.
- AI returned `NoTrade`, probability `0.29`, confidence `0.45`, so
  `ai_chosen_token_id=none` and `risk_reason_code=decision_not_executable`.
  The run still verified the concrete YES token
  `108233603819467706476318984012158651931658302669301887462181073562758483842092`
  and NO token
  `32270411694523539495262303868629477861017829722282576458031815333486368239544`
  from the selected real market.
- Portfolio snapshot was included in the response and audit path; current
  live dry-run had `portfolio_positions=0` because account/position reading is
  still pending.

## Next Actions

Recommended next work:

1. Add a config validation command that checks directories, URLs, and risk
   bounds without starting the server.
2. Improve OpenAI prompts and schemas so real LLM output is more reliable.
3. Add a read-only Polymarket price refresh path from CLOB market data.
4. Add account/position reader before any live trading work.
5. Wire the account/position reader into `PortfolioSnapshot` so the existing
   bidirectional-holding, stop-loss, daily-loss, and exposure gates use real
   account state instead of the current empty dry-run snapshot.
6. Use the account/position reader to feed already-held markets into every
   autonomous top-100 scan before considering new entries.
7. Implement signed Polymarket CLOB order submission only after reviewing the
   current official docs and adding dedicated tests.
8. Add automatic stop-loss sell/reduce order support only after the signed CLOB
   adapter can safely submit and audit exit orders.

## Risks And Unknowns

- Heuristic LLM provider is only a conservative plumbing aid, not a trading
  model.
- OpenAI adapter expects JSON matching Rust types; prompts may need tightening.
- Polymarket public-search can return closed or ambiguous markets; selection is
  intentionally conservative.
- Live order submission is not implemented.
- API server has no authentication yet.
- Audit files are local JSON files, not a database.
- Account exposure, bidirectional-position, stop-loss, and daily-loss checks
  currently use an empty portfolio snapshot because no account/position reader
  exists yet.
- The max-open-markets gate defaults to 10, but it is only as accurate as the
  portfolio snapshot supplied to the run.
- `.env.test` is local-only and ignored by git. It is used by ignored live E2E
  tests for the AI proxy and SSR Search API. The minimum AI proxy variables are
  `OPENAI_API_KEY` and `OPENAI_BASE_URL`; Codex CLI variables are not required
  by this Rust project.

## External Integration Reminder

Before editing integration code, check:

- `docs/EXTERNAL_DOCS.md`
- `/home/sean/git/Search-Intelligence-Platform/docs/MVP_API_USAGE.md`
- Current Polymarket developer docs listed in `docs/EXTERNAL_DOCS.md`

Do not implement authenticated trading from memory. Use official current CLOB
docs and add tests for signing, headers, order construction, and rejection
handling.
