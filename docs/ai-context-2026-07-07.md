# AI Context / Session Handoff — 2026-07-07

Continuation notes for picking this up tomorrow. Captures what was done today, the current
**deployed** state on `ssr`, and open decisions. Read alongside `docs/AI_CONTEXT.md` (broader
project orientation) and `docs/DEPLOY_SSR.md` (deploy runbook).

---

## TL;DR of today

1. Fixed the market-finder so natural-language questions actually select the live market
   (was returning `None` for verbose phrasing).
2. Made the search-client tolerant of malformed results.
3. Built an **opportunity scanner** — an autonomous loop that samples random liquid near-term
   markets every 10 min and live-trades any with edge.
4. Switched the **primary LLM to an OpenAI-protocol backend** (user's preference — cheaper),
   with the Anthropic backend demoted to backup.
5. Spent significant time on LLM reliability tuning (the OpenAI gateway is flaky under load).

**Everything is deployed and running on `ssr`. Container healthy, 0 open positions, 0 real
orders placed so far (no market has cleared the edge gate).**

---

## Current deployed state (`ssr`)

- Host `ssr` (aarch64), container `ai-polymarket-trading`, port `10801`, `restart: unless-stopped`.
- Config: `configs/production.sean.test.toml` (via `AI_POLYMARKET_CONFIG` in `.env`).
- **Live trading is ON**: `[risk] allow_live_trading = true`, `[trade_execution] provider = "polymarket_clob"`.
- Order caps (sized for the ~5 USDC account): `max_single_order_amount=1.0`, `max_market_exposure=2.0`,
  `max_total_exposure=4.5`, `max_open_markets=3`, `min_confidence=0.60`, `min_probability_edge=0.03`.
- Monitor loop + cleanup stay `dry_run` (only the scanner and manual `POST /runs` trade live).

### `.env` on `ssr` (secrets — gitignored, NOT synced by rsync)
Only these are actually consumed by the app:
- `AI_POLYMARKET_CONFIG=configs/production.sean.test.toml`
- `OPENAI_API_KEY` = key ending `...PrkI` (primary LLM)
- `ANTHROPIC_API_KEY` = key ending `...2LPv` (backup LLM)
- `POLYMARKET_PK`, `POLYMARKET_FUNDER` (funder `0x0c47...e095`)
- **`ANTHROPIC_BASE_URL` was intentionally removed** — see gotcha #2.
- Backups of prior `.env` states exist on the host: `.env.clobbered.*.bak`, `.env.pre-openai.*.bak`.

---

## LLM configuration (as deployed)

Failover pool (`[llm]` primary → `[[llm.fallback]]` in order):

| Priority | provider | protocol | model | key env | base_url |
|---|---|---|---|---|---|
| **primary** | `openai` | OpenAI Responses (`/v1/responses`) | `deepseek-v4-flash` (lowercase!) | `OPENAI_API_KEY` | `https://ai.yxkl.cloud/v1/responses` |
| backup 1 | `claudecode` | Anthropic Messages (`/v1/messages`) | `Deepseek-v4-flash` (capital!) | `ANTHROPIC_API_KEY` | `https://ai.yxkl.cloud/v1/messages` |
| backup 2 | `heuristic` | — | — | — | token-free terminal fallback |

`llm-core` timeouts: `OPENAI_TIMEOUT_SECONDS=150`, `ANTHROPIC_TIMEOUT_SECONDS=60`. Timeouts are
**not retried** (fail over fast); other transient errors still retry up to 3×.

### Gotchas (these bit us today — do not relearn the hard way)
1. **Model id is case-sensitive per key.** The OpenAI key exposes `deepseek-v4-flash` (lowercase);
   the Anthropic key uses `Deepseek-v4-flash` (capital). Wrong case → `503 model_not_found`.
2. **Env overrides the primary base_url.** `apply_env_overrides` (in `app-orchestrator/src/lib.rs`)
   resolves `config.llm.base_url` from `OPENAI_BASE_URL` > `ANTHROPIC_BASE_URL` >
   `AI_POLYMARKET_LLM_BASE_URL`. If any is set in `.env`, it **overrides the primary's TOML
   base_url**. That's why `ANTHROPIC_BASE_URL` had to be removed (it was forcing the OpenAI
   primary onto `/v1/messages`). Fallback base_urls come from their TOML entries, never env.
3. **`base_url`/`model` come from TOML, not `.env`.** Only `OPENAI_API_KEY`/`ANTHROPIC_API_KEY`
   (named by `api_key_env`) and `AI_POLYMARKET_CONFIG` are read from env by the app.

---

## The opportunity scanner (new feature)

`run_scanner_loop` / `run_scanner_cycle` in `crates/app-orchestrator/src/lib.rs`, spawned at
startup in `apps/api-server/src/main.rs` when `[scanner] enabled = true`.

Config `[scanner]`: `interval_seconds=600`, `execution_mode="live_trade"`, `sample_size=8`,
`min_liquidity=10000`, `close_within_seconds=432000` (5d), `universe_limit=500`, `max_order_amount=1.0`.

Each cycle: skip if open markets ≥ `max_open_markets`; else pull the universe via
`MarketFinder::list_markets` (Gamma `/markets`, `active&!closed&liquidity_num_min&end_date_min=now
&end_date_max=now+5d&order=volumeNum`, paginated 100/page), **randomly sample 8**
(`sample_markets`, time-seeded Fisher-Yates — deliberately not top-N, so each round differs),
then `self.run(live_trade)` on each. Per-run risk gate enforces everything; a null result / error
just skips that market.

Polymarket API facts learned: ~2500 active markets total (so "top 10000 by volume" ≈ all of
them); `/markets` caps at 100/page; near-term liquid pool (≤5d, ≥10k liq) is ~100+ markets;
`active=true` markets can have **past** end dates (unresolved) — must filter `end_date_min=now`.

---

## Code changes made today (all in the working tree; **NOT yet committed to git**)

- `crates/market-finder/src/lib.rs` — drop closed/expired markets in `parse_market`; merge
  candidates across all queries (no short-circuit on stale batch); add a salient "entity+date"
  query (`salient_market_query`) so verbose questions surface the live market; add
  `MarketScanFilter` + `list_markets` (Gamma `/markets`). Tests added.
- `crates/search-client/src/lib.rs` — parse results as `Vec<Value>` + `search_result_from_value`
  so one malformed result can't fail the whole batch; log body preview on total decode failure. Test added.
- `crates/shared-types/src/config.rs` — added `ScannerConfig` + `SystemConfig.scanner`.
- `crates/shared-types/src/decision.rs` — `probability`/`confidence` tolerate JSON `null`
  (`f64_null_as_zero`) so the OpenAI model emitting a null number doesn't fail the backend. Tests added.
- `crates/app-orchestrator/src/lib.rs` — scanner loop/cycle/sampling; `MarketScanFilter` import;
  `scanner_lock`.
- `crates/llm-core/src/lib.rs` — `OPENAI_TIMEOUT_SECONDS=150`; don't retry on `is_timeout()`.
- `apps/api-server/src/main.rs` — spawn scanner loop.
- `configs/production.sean.test.toml` — OpenAI primary, `[scanner]` section, `allow_live_trading=true`,
  `provider=polymarket_clob`, `min_confidence=0.60`, `min_probability_edge=0.03`.
- `docs/DEPLOY_SSR.md` — rsync now excludes `.env*` (see incident below).

`cargo check --workspace` and all crate tests pass. **Consider committing this.**

---

## Deploy process reminder (config or code change)
Rust code change needs a recompile; config-only does not.
1. `rsync -az --delete --exclude='target/' --exclude='.git/' --exclude='data/' --exclude='node_modules/' --exclude='.env*' ./ root@ssr:/home/dockers/ai-polymarket-trading/`
   — **the `--exclude='.env*'` is mandatory** (see incident).
2. (code change only) recompile arm64 in a throwaway `rust:bookworm` container running
   `./scripts/build-prebuilt.sh` (~45–80s incremental; artifacts → `deploy/prebuilt/`).
3. `cp configs/*.toml deploy/prebuilt/configs/` then
   `docker compose -f docker-compose.deploy.yml up -d --build`.
4. Verify: `curl http://127.0.0.1:10801/health` → `{"status":"ok"}`.

### Incident today (do not repeat)
A tree-wide `rsync --delete` **without `--exclude='.env*'`** overwrote the host `.env` with a
local one — swapped the LLM key (→ 401), changed the config path, and injected a stray
`OPENAI_BASE_URL` pointing at a dead proxy. The runbook is now fixed. If LLM breaks after a
deploy, check the host `.env` first.

---

## Open issues / decisions for tomorrow

1. **OpenAI primary reliability (main open item).** The `ai.yxkl.cloud` gateway is flaky for the
   OpenAI `/v1/responses` path under load: intermittent **timeouts** (reasoning model, ~55s+ per
   large analyze call) and occasional **`404 Not Found`**. Failover to `claudecode` keeps every
   run working (never fell to heuristic), but it means openai isn't used on those calls.
   - Much of the observed contention was **self-inflicted**: manual + cron probes hitting openai
     *concurrently* with the scanner. In normal solo operation (scanner is sequential) openai
     success should be higher. **Next step: let it run solo a few cycles and measure the real
     openai success/fallback rate** before more tuning.
   - User priorities (explicit): **maximize openai usage AND preserve answer accuracy** — so do
     NOT lower `reasoning_effort` to gain speed. The 150s timeout was chosen to let full reasoning
     complete rather than fail over early.
   - **Proposed (unimplemented) lever:** treat the gateway's intermittent `404` as retryable on
     openai (currently only 5xx/429 retry) so transient blips stay on openai instead of failing
     over to claudecode. Needs a recompile. User was asked A (measure first) vs B (add 404 retry) —
     **no answer yet; default to A.**
2. **Search service (`ssr:10000`) emits invalid JSON** occasionally (broken `\u` escape on
   emoji/x content) → one search query dropped, run continues on partial evidence. Also seen an
   intermittent `403` from Polymarket `/public-search` (one market skipped). Both benign/handled.
   Root fix would be on the search service side.
3. **Uncommitted work** — today's changes are only in the working tree + deployed binary. Not
   committed to git yet.
4. **Session-only crons/monitors** — the every-30-min probe cron and the log monitors are
   session-scoped and die when the Claude session ends. Not durable. The scanner itself runs in
   the container and persists.

---

## Quick health check commands
```sh
ssh root@ssr 'docker inspect -f "{{.State.Status}} health={{.State.Health.Status}} restarts={{.RestartCount}}" ai-polymarket-trading'
ssh root@ssr 'curl -fsS http://127.0.0.1:10801/health'
# openai fallback breakdown since restart:
ssh root@ssr 'L=$(docker logs ai-polymarket-trading 2>&1); echo "fallbacks: $(echo "$L"|grep -c "trying next backend")  heuristic-final: $(echo "$L"|grep -c backend=heuristic)  scanner-cycles: $(echo "$L"|grep -c "scanner cycle completed")  orders: $(echo "$L"|grep -c order_placed=true)"'
# fire a run:
ssh root@ssr 'curl -sS -X POST http://127.0.0.1:10801/runs -H "Content-Type: application/json" -d "{\"question\":\"...\"}" --max-time 200'
```
