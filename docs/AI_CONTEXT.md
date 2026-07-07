# AI Context — handoff notes

Orientation for an AI agent or engineer picking up this project. Captures the moving parts,
recent design decisions, and the current deployed state that are **not** obvious from the code
or git history alone. Last updated 2026-07-07.

## System in one paragraph

Rust workspace (Cargo). An HTTP `api-server` (`apps/api-server`, axum) drives a `TradingAgent`
(`crates/app-orchestrator`) that, per `POST /runs`, runs a workflow: resolve request → build
search plan (LLM) → collect search evidence (search API) → find Polymarket markets → analyze
evidence (LLM) → risk-gate → (dry-run) record decision. Supporting crates:
`reasoning-engine`, `market-finder`, `search-client`, `account-client`, `risk-engine`,
`trade-engine`, `prompt-manager`, `audit-log`, `shared-types`, `llm-core`. Config is TOML
(`configs/*.toml`) plus env overrides; audit/trade records land under `data/`.

## LLM layer — failover pool (recent work)

Lives in `crates/llm-core/src/lib.rs`. The `LlmProvider` trait has these implementations:

- `HeuristicLlmProvider` — offline keyword/heuristic; never errors (good terminal fallback).
- `OpenAiResponsesProvider` — OpenAI-compatible `/v1/responses`, bearer auth.
- `AnthropicMessagesProvider` — Claude via the Anthropic Messages API (`/v1/messages`,
  `x-api-key` + `anthropic-version` headers). When `reasoning_effort` is set it sends
  `thinking:{type:"adaptive"}` + `output_config:{effort}` (Claude rejects `budget_tokens`).
  Reads the answer from `text` content blocks (skips `thinking`).
- `LlmProviderPool` — **ordered failover**: tries backends in sequence, `warn`-logs and moves
  to the next on any error, returns the last error if all fail. Shared HTTP retry/backoff
  (network err / 5xx / 429) is `post_json_with_retries`.

Config shape (`crates/shared-types/src/config.rs`): top-level `[llm]` is the **primary**
backend; each `[[llm.fallback]]` (`LlmBackendConfig`) appends another backend to the pool.
`build_llm_provider` in `crates/app-orchestrator/src/lib.rs` builds the pool (single backend →
returned directly; ≥2 → wrapped in `LlmProviderPool`); `build_pooled_backend` maps a provider
string to an impl with provider-aware defaults:

- `openai` → key `OPENAI_API_KEY`, base `https://api.openai.com/v1/responses`
- `anthropic` | `claudecode` | `claude` → key `ANTHROPIC_API_KEY`, base
  `https://api.anthropic.com/v1/messages`
- `heuristic` → no key

Env overrides for the **primary only** (first match wins): base_url
`OPENAI_BASE_URL` / `ANTHROPIC_BASE_URL` / `AI_POLYMARKET_LLM_BASE_URL`; likewise `*_MODEL`,
`*_REASONING_EFFORT`. **Fallback backends do not read these env vars** — set their `base_url`
in the TOML table when a networked fallback is used.

Important behavior: only `analyze_evidence` degrades to a conservative `no_trade` on LLM
failure. `build_search_plan` propagates the error (`?`), so if the whole pool fails on the
search-plan step, the run errors out.

Tests: `crates/llm-core/src/lib.rs` unit tests (payload shapes, text extraction, pool
failover); live tests `crates/llm-core/tests/live_openai.rs` and `live_anthropic.rs`
(`#[ignore]`; run with `-- --ignored`).

## Current config in use (`configs/production.sean.test.toml`)

- Primary: `claudecode` / `Deepseek-v4-flash`, key `ANTHROPIC_API_KEY`, base
  `https://ai.yxkl.cloud/v1/messages`.
- Fallback: token-free `heuristic` / `heuristic-v1` if the upstream LLM gateway errors.
- App binds `0.0.0.0:10801`. Monitor enabled (300s, dry_run). `allow_live_trading = true`.
  Scanner is enabled with `execution_mode = "live_trade"` and `trade_execution.provider =
  "polymarket_clob"` for small real-money formal-net testing.

The deployed SSR `.env` intentionally omits `OPENAI_BASE_URL` so the primary
`claudecode` backend is not accidentally pointed at an OpenAI Responses endpoint. It sets
`ANTHROPIC_BASE_URL=https://ai.yxkl.cloud/v1/messages` and `ANTHROPIC_MODEL=Deepseek-v4-flash`.

## Deployment (see `docs/DEPLOY_SSR.md` for the runbook)

- Deployed to `ssr` (aarch64) at `/home/dockers/ai-polymarket-trading`, port 10801.
  Default `/runs` mode remains `dry_run`; the scanner profile is configured for `live_trade`.
- "Prebuilt" flow adapted for ARM: the committed prebuilt binary is x86-64, so the arm64
  `api-server` is compiled on `ssr` in a `rust:bookworm` container, then copied into the slim
  `Dockerfile.prebuilt` image. `docker-compose.deploy.yml` runs it with **host networking**.
- Verified: image builds, container healthy, `/health` 200, config loaded, binds 10801,
  `/runs` completes through the Anthropic Messages gateway, monitor cycle completes.

## Open items / decisions

1. Pool semantics are **ordered failover only** (confirmed as the desired behavior). No
   health-tracking / round-robin / load-balancing.
2. If the Anthropic-compatible gateway degrades, this SSR profile falls back to the local
   heuristic provider to avoid extra token spend and hard 500s.

## Key files

- `crates/llm-core/src/lib.rs` — providers + pool + retry helper + tests.
- `crates/shared-types/src/config.rs` — `LlmConfig` + `LlmBackendConfig` (fallback list).
- `crates/app-orchestrator/src/lib.rs` — `build_llm_provider` / `build_pooled_backend`, env
  overrides (`apply_env_overrides`), run workflow.
- `configs/production.sean.test.toml` — active deploy config.
- `docker-compose.deploy.yml`, `Dockerfile.prebuilt`, `scripts/build-prebuilt.sh` — deploy.
- `docs/DEPLOY_SSR.md` — deployment runbook.
