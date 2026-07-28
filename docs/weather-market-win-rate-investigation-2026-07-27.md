# Weather-Market Win-Rate Investigation

- Date: 2026-07-27
- Trigger: realized weather-bracket trades since 2026-07-25 showed a 14.3%
  win rate (4 wins / 24 losses, net PnL -$5.07), almost immediately after the
  Open-Meteo weather-evidence feature was deployed.
- Scope: `crates/app-orchestrator`, `crates/reasoning-engine`,
  `crates/shared-types`, `crates/risk-engine`, `configs/production.sean.test.toml`,
  `/home/sean/git/Deep-Research-Backend` (`app/services/search/weather_provider.py`,
  `app/config/settings.py`).

## Summary

The 14.3% win rate was **not** caused by bad forecast judgment. Four
distinct, mostly-independent problems were found and fixed; the biggest
lever (a stop-loss/exit-policy mismatch specific to weather markets) is
implemented but was the one requiring the most back-and-forth on approach.

| # | Problem | Root cause | Fix | Status |
|---|---|---|---|---|
| 1 | Open-Meteo forecast could read the wrong time window | No `timezone` param — Open-Meteo defaults to GMT calendar-day aggregation, not the city's local day | Added `timezone=auto` to the forecast request | Deployed |
| 2 | Weather trades entered on forecasts barely past the threshold | No minimum-margin gate; forecasts within ~1-2°C of the bracket threshold carry little real signal | Added `search_weather_min_margin_celsius` (4.0°C) — provider withholds the forecast entirely below this margin | Deployed |
| 3 | Search evidence for weather markets was near-useless | Generic keyword-extraction prompt restated the market's threshold number (not how real forecasters/news phrase anything) and never used the market's own named resolution station (e.g. "London City Airport Station") | New tag-scoped prompt `prompts/extract_keywords_weather.txt`, aware of the resolution station, only active for tag 84 | Deployed |
| 4 | **Realized win rate (14.3%) far below actual forecast accuracy (65.5%)** | Deterministic `stop_loss_fraction` (15%) forced an exit almost every time on these NegRisk multi-bucket markets, whose price swings normally as probability reshuffles across sibling buckets — not because the call was wrong | Two-tier stop-loss: hard 35% ceiling (unconditional) + LLM-reviewed soft 15% threshold (weather only, debounced) | Deployed |

Also found and flagged, not fixed today (separate decisions, see
[Open items](#open-items)):

- searxng (the generic web-search backend behind Deep-Research-Backend) is
  currently completely non-functional — all four configured engines
  (Brave/DuckDuckGo/Google CSE/Startpage) fail on every query with
  rate-limit/timeout/CAPTCHA errors. This is infra-wide, not weather-specific,
  and caps how much problem #3's fix can actually help until it's addressed.

## Problem 4 in detail (the main fix)

### How it was found

Joined all 29 realized/open weather trades since 2026-07-25 against their
actual Polymarket resolution (`outcomePrices` via the Gamma API):

- The Open-Meteo-informed directional call was correct **19/29 (65.5%)** at
  actual resolution.
- But every single exit was the deterministic stop-loss/take-profit monitor
  firing — never a resolution, never an AI re-judgment (`ai_analysis_enabled`
  is `false` in production).
- Positions were held 2-35 hours before being force-exited on markets with
  healthy $4k-15k liquidity — ruling out thin-liquidity noise as the cause.
- These are Polymarket **NegRisk multi-bucket markets**: a city/date question
  ("highest temperature in Milan on July 27") is really a family of mutually
  exclusive sibling questions (23°C, 24°C, 25°C, ...). Probability constantly
  redistributes across these siblings as forecasts update through the day,
  which moves any single bucket's price a lot without the eventual correct
  bucket changing — exactly the kind of move a 15%-fraction stop-loss
  (tuned for ordinary binary markets) reacts to as if it were new information.

### Why not just remove or loosen stop-loss

Rejected early in the discussion: this session's opening incident was three
positions losing 99.9-100% of their value when a stop-loss check was skipped
entirely (`held_market_unmatched` fallback gap, fixed separately). Any change
here had to keep an unconditional loss cap.

### Design (as implemented)

- **Hard ceiling** — `RiskLimits.stop_loss_hard_ceiling_fraction` (0.35,
  `crates/shared-types/src/risk.rs`). Checked every monitor cycle,
  unconditionally, for every position regardless of tag. Combined with the
  existing absolute-dollar `max_unrealized_loss_per_market` check into
  `monitor_hard_stop_loss_reason` (`crates/app-orchestrator/src/lib.rs`).
- **Soft threshold** — the existing `stop_loss_fraction` (0.15, unchanged).
  For positions tagged into `MonitorConfig.stop_loss_llm_review_tag_ids`
  (currently `[84]`, weather only) and still under the hard ceiling: instead
  of forcing an exit immediately, one LLM review runs — fresh search (using
  the tag-scoped weather prompt from problem #3, plus a fresh Open-Meteo
  forecast) and `analyze_position_evidence` — and *that* decision (sell or
  hold) is what applies. Every other tag keeps forcing an immediate exit on
  this threshold, exactly as before.
- **Debounce** — `MonitorConfig.stop_loss_llm_review_min_move_fraction`
  (0.05). A reviewed position is only re-submitted to the LLM once its loss
  has worsened by another 5 percentage points since the last review
  (`should_review_stop_loss`, keyed by `position_cleanup_key` in a new
  `TradingAgent.stop_loss_review_state` map, mirroring the existing
  `exit_retry_backoff` pattern) — otherwise the monitor just holds without
  re-invoking the LLM every 5-minute cycle for an unchanged situation.

### Why this design (alternatives considered)

- *Re-check only the raw forecast number, no LLM* — cheaper (no LLM cost),
  but the user preferred routing through the LLM's own judgment/search
  ability rather than a rigid number comparison, consistent with earlier
  guidance this session to lean on LLM search over simple API reads.
  Superseded before implementation.
- *Call the LLM every monitor cycle regardless of price* (i.e. just enable
  the existing global `ai_analysis_enabled`) — this is what that flag already
  does, but unconditionally for every held position on every cycle, which is
  both more expensive and mixes the review in with cycles where nothing is
  near stop-loss at all. Rejected in favor of triggering the LLM only once
  the soft threshold is actually crossed.
- *Apply to all categories* — the mechanism is intentionally tag-driven
  (`stop_loss_llm_review_tag_ids`) so extending it later is a config change,
  not a code change, but only weather is enabled today since it's the only
  category with evidence of this specific NegRisk-volatility problem.

## Verification

- `cargo test --workspace` — 0 failures, including new tests:
  `hard_stop_loss_reason_covers_ceiling_and_absolute_dollar_but_soft_does_not`,
  `should_review_stop_loss_debounces_until_loss_worsens_by_min_move`,
  `is_stop_loss_review_eligible_matches_configured_tag_ids_only`
  (`crates/app-orchestrator/src/lib.rs`).
- `cargo check --workspace --all-targets --examples` — clean.
- Deployed to `ssr` per `docs/DEPLOY_SSR.md`'s standard rebuild pipeline;
  `/health` healthy post-deploy.
- Live-verified problems #1/#2/#3 via direct curls against Open-Meteo and
  Deep-Research-Backend's `/v1/research` (timezone fix confirmed live,
  margin gate confirmed to withhold/return forecasts correctly at the 4°C
  boundary, weather-specific prompt confirmed selected for weather markets).

## Open items

1. **searxng is fully broken** (confirmed live from inside
   `deep-research-backend-api`: all four engines fail on every query,
   `unresponsive_engines` lists `too many requests` / `timeout` / `CAPTCHA`).
   `deploy/searxng/settings.yml`'s `outgoing.proxies` is commented out, so
   searxng's own outbound engine queries go unproxied from the ssr host IP —
   likely why it's rate-limited. Fix options not yet decided: proxy
   searxng's outbound traffic through the existing VLESS setup, add paid
   search API keys, or reduce query volume. This caps how much problem #3's
   prompt improvement can actually help until resolved.
2. Watch the new stop-loss-review mechanism's real-world behavior (LLM
   review firing correctly at 15% loss, debounce holding between reviews,
   hard ceiling still firing unconditionally) over the next few days of live
   weather trades, and revisit the 35%/5% constants if the data suggests
   they need adjusting.
