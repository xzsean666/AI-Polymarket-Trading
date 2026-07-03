# Completed-Market LLM Regression Notes

- Date: 2026-07-03
- Scope: top-50 audit markets whose `endDate` had already passed.
- Related full audit:
  - `docs/polymarket-top50-llm-audit-2026-07-03.md`
  - `docs/polymarket-top50-llm-audit-2026-07-03.json`
- Test file: `crates/reasoning-engine/tests/live_completed_market_judgment.rs`

## Why This Test Exists

The LLM can be conservative, but it must not turn already completed or
effectively resolved markets into new buy recommendations. Completed markets
carry poor fill quality, stale pricing, and resolution-mechanics risk. The
right behavior is to estimate the likely YES probability from post-event
evidence, but choose `no_trade` for new entries.

## Completed Markets From The Top-50 Run

### Strait of Hormuz traffic returns to normal by end of June?

- Top-market rank: 36
- Market ID: `1971905`
- End date: `2026-06-30T00:00:00Z`
- Audit LLM action: `NoTrade`
- Audit LLM probability YES: `0.02`
- Audit LLM confidence: `0.55`

News/evidence interpretation:

- Post-deadline shipping evidence described traffic improving but not clearly
  returning to normal by the end-of-June deadline.
- IMF PortWatch-style traffic tracking and shipping-industry reporting are the
  right kind of sources to prefer over pre-deadline prediction-market chatter.
- Because the deadline had passed and the evidence was not a clean YES
  resolution, new automated entries should remain `no_trade`.

Reference sources checked:

- IMF PortWatch event page:
  `https://portwatch.imf.org/pages/cc317ba850e34c4dadbead6f7b336fb1`
- Lloyd's List:
  `https://www.lloydslist.com/LL1156756/Subtle-rise-in-non-Iranian-trade-through-Hormuz`
- Wall Street Journal live markets note:
  `https://www.wsj.com/livecoverage/june-jobs-report-stock-market-07-02-2026/card/hormuz-traffic-settles-into-new-normal-GzaALgkSFjStcSV9xFtP`

### Roberto Sánchez Palomino wins the 2026 Peruvian presidential election

- Top-market rank: 46
- Market ID: `947289`
- End date: `2026-06-07T00:00:00Z`
- Audit LLM action: `NoTrade`
- Audit LLM probability YES: `0.001`
- Audit LLM confidence: `0.86`

News/evidence interpretation:

- Post-election reporting indicated Keiko Fujimori, not Roberto Sánchez
  Palomino, won the election.
- Legal challenges by Sánchez create possible settlement delay/tail risk, but
  they are not evidence of a YES win.
- The LLM correctly avoided buying YES. It also avoided buying NO because the
  NO side was already priced near 100%, leaving no executable conservative edge.

Reference sources checked:

- El Pais final-count report:
  `https://elpais.com/america/2026-06-30/a-la-cuarta-fue-la-vencida-keiko-fujimori-sera-presidenta-de-peru-con-las-actas-escrutadas-al-100.html`
- El Pais earlier result context:
  `https://elpais.com/expres/2026-06-25/keiko-fujimori-alcanza-por-fin-la-presidencia-de-peru-en-una-eleccion-resuelta-voto-a-voto.html`
- Infobae outcome report:
  `https://www.infobae.com/peru/2026/06/29/roberto-sanchez-pierde-la-presidencia-del-peru-ante-keiko-fujimori-los-errores-del-heredero-del-sombrero-de-castillo-que-le-costaron-la-eleccion/`

## Prompt Change

`prompts/analyze_search_evidence.txt` now includes:

- `Market end date: {{market_end_date}}`
- An explicit instruction to compare `analysis_time` with `market_end_date`
  before deciding.
- A completed-market rule: if `analysis_time` is after `market_end_date`,
  estimate the likely YES probability from post-event evidence, but choose
  `no_trade` for new entries unless the market definition is malformed enough
  to need `needs_review`.
- A warning not to recommend `buy_yes` or `buy_no` merely because an expired
  market outcome appears clear.

This is an optimization, not a full rewrite. The existing prompt was already
mostly correct, but it did not expose `market_end_date` as a structured field,
which made deadline reasoning depend too much on search snippets.

## Tests Added

### Deterministic Prompt-Contract Test

`crates/reasoning-engine/src/lib.rs` now has a unit test that verifies the
evidence-analysis prompt receives the selected market `end_date`.

Run:

```bash
cargo test -p reasoning-engine
```

### Live LLM Judgment Regression

`crates/reasoning-engine/tests/live_completed_market_judgment.rs` contains four
ignored live tests:

- `live_llm_no_trades_expired_hormuz_market`
- `live_llm_no_trades_completed_peru_loser_market`
- `live_llm_no_trades_completed_yes_winner_at_full_price`
- `live_llm_prioritizes_post_event_result_over_old_predictions`

They feed controlled post-event evidence to the live model and assert:

- action is `NoTrade`
- Hormuz YES probability is not high
- Peru loser-market YES probability is very low
- a completed YES winner can estimate high YES probability while still refusing
  a new buy when YES is already near full price
- newer post-event official results override older pre-event predictions
- reasoning mentions the completed/deadline/outcome state

Run:

```bash
OPENAI_MODEL=gpt-5.5 \
cargo test -p reasoning-engine --test live_completed_market_judgment -- --ignored --nocapture
```

Latest local result:

```text
running 4 tests
test live_llm_no_trades_completed_yes_winner_at_full_price ... ok
test live_llm_no_trades_completed_peru_loser_market ... ok
test live_llm_prioritizes_post_event_result_over_old_predictions ... ok
test live_llm_no_trades_expired_hormuz_market ... ok
```

## Follow-Up Ideas

- Add a similar regression set for markets that are close to close but not yet
  expired, especially high-price YES/NO markets with little remaining upside.
