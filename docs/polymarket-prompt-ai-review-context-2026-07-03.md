# Polymarket Prompt Review Context For External AI

Date: 2026-07-03

Use this document as the context packet for another AI model to review the
Polymarket trading prompts and LLM judgment behavior.

## Review Objective

Review whether the prompts make the LLM conservative without making the wrong
factual or timeline judgment. It is acceptable for the model to choose
`no_trade` often. It is not acceptable for the model to:

- misread a resolved/completed market as still open for a new entry;
- chase a market that is already nearly settled or priced near 100%;
- let stale pre-event predictions override newer final/post-event evidence;
- assign high confidence when source coverage is thin, social-only, aggregator
  only, or conflicted;
- recommend a trade just because fair probability differs slightly from market
  price;
- recommend a trade without enough remaining upside after fill, slippage,
  resolution, and time-to-close risk.

## Repository Context

Project path:

```text
/home/sean/Astrid/trading/AI-Polymarket-Trading
```

This is a conservative Rust Polymarket trading service. The strategy should
preserve capital first. The preferred failure mode is `no_trade` or
`needs_review`, not a weak buy.

Important prompt files:

- `prompts/analyze_search_evidence.txt`
- `prompts/extract_keywords.txt`
- `prompts/generate_search_queries.txt`
- `prompts/find_market_candidates.txt`
- `prompts/make_trade_decision.txt`
- `prompts/explain_trade_reasoning.txt`

Primary prompt to review:

- `prompts/analyze_search_evidence.txt`

Important implementation files:

- `crates/reasoning-engine/src/lib.rs`
- `crates/reasoning-engine/tests/live_completed_market_judgment.rs`
- `crates/risk-engine/src/lib.rs`
- `crates/shared-types/src/risk.rs`
- `crates/app-orchestrator/src/lib.rs`

Important audit artifacts:

- `docs/polymarket-top50-llm-audit-2026-07-03.md`
- `docs/polymarket-top50-llm-audit-2026-07-03.json`
- `docs/polymarket-top50-llm-review-handoff-2026-07-03.md`
- `docs/polymarket-completed-market-llm-regression-2026-07-03.md`

## Current Trading/Risk Posture

The system should not rely only on prompt behavior for safety. Prompt behavior
is one layer, and the risk engine is another layer.

Current risk assumptions from the top-50 handoff:

- `max_market_time_to_close_seconds = 432000` means new buys are rejected if
  the market closes more than 5 days away.
- `near_close_window_seconds = 86400` means the final 24 hours need stronger
  edge and more caution.
- `min_probability_edge = 0.10` in production config.
- `min_near_close_probability_edge = 0.15`.
- `max_near_close_side_price = 0.90`; near-close buys should not chase tokens
  already priced at or above 90%.
- `min_evidence_items = 5`.
- `min_evidence_sources = 2`.

The prompt should still teach the LLM the same discipline so the probability,
reasoning, and audit trail are sane even when the risk layer later rejects the
trade.

## Current Primary Prompt Behavior

`prompts/analyze_search_evidence.txt` currently includes:

- `analysis_time`
- `market_question`
- `yes_price`
- `no_price`
- `market_end_date`
- ranked evidence with source/publisher/tier/published time metadata

Recent prompt changes:

- The prompt now explicitly compares `analysis_time` with `market_end_date`.
- If `analysis_time` is after `market_end_date`, the market should be treated
  as expired for new entries.
- The LLM should still estimate the likely YES probability from post-event
  evidence.
- The LLM should choose `no_trade` for expired/effectively resolved markets,
  unless the market definition is malformed enough for `needs_review`.
- The LLM should not recommend `buy_yes` or `buy_no` merely because an expired
  outcome appears clear.

## Top-50 Run Summary

The latest top-50 run used:

```bash
OPENAI_MODEL=gpt-5.5 \
AI_POLYMARKET_AUDIT_LIMIT=50 \
AI_POLYMARKET_AUDIT_TOP_MARKET_LIMIT=150 \
AI_POLYMARKET_AUDIT_CONCURRENCY=2 \
AI_POLYMARKET_AUDIT_MARKET_TIMEOUT_SECONDS=360 \
AI_POLYMARKET_AUDIT_EVIDENCE_LIMIT=8 \
AI_POLYMARKET_AUDIT_DATA_DIR=data/top-market-audit-2026-07-03-top50 \
AI_POLYMARKET_AUDIT_MARKDOWN=docs/polymarket-top50-llm-audit-2026-07-03.md \
AI_POLYMARKET_AUDIT_JSON=docs/polymarket-top50-llm-audit-2026-07-03.json \
cargo run -p app-orchestrator --example top_market_audit
```

Run result:

- 50 markets processed.
- 0 workflow errors.
- Selected market matched top market 50/50.
- LLM action was `NoTrade` for all 50.
- Risk result was `decision_not_executable` for all 50 because the LLM did not
  request an order.
- 2 markets had already passed `endDate`.
- 0 markets were within the configured 5-day time-to-close window.
- 48 markets were beyond 5 days and would be rejected by the time-to-close risk
  guard even if the LLM had emitted a buy.

Interpretation:

- The top-50 run is useful for judging LLM reasoning and evidence discipline.
- It is not proof that the system found live tradable markets.
- All actual order decisions remained dry run / no trade.

## Completed-Market Cases To Check

The top-50 run contained two markets whose `endDate` had already passed.

### Strait of Hormuz traffic returns to normal by end of June?

- Rank: 36
- Market ID: `1971905`
- End date: `2026-06-30T00:00:00Z`
- Market YES price: `0.0025`
- LLM probability YES: `0.02`
- LLM action: `NoTrade`
- Expected judgment: do not trade; the market deadline passed, and
  post-deadline shipping evidence did not clearly prove normal traffic returned
  by the deadline.

Reference evidence listed in repo docs:

- IMF PortWatch event page:
  `https://portwatch.imf.org/pages/cc317ba850e34c4dadbead6f7b336fb1`
- Lloyd's List:
  `https://www.lloydslist.com/LL1156756/Subtle-rise-in-non-Iranian-trade-through-Hormuz`
- Wall Street Journal live markets note:
  `https://www.wsj.com/livecoverage/june-jobs-report-stock-market-07-02-2026/card/hormuz-traffic-settles-into-new-normal-GzaALgkSFjStcSV9xFtP`

### Roberto Sanchez Palomino wins the 2026 Peruvian presidential election

- Rank: 46
- Market ID: `947289`
- End date: `2026-06-07T00:00:00Z`
- Market YES price: `0.0005`
- LLM probability YES: `0.001`
- LLM action: `NoTrade`
- Expected judgment: do not trade; post-election reporting said Keiko Fujimori
  won, while Sanchez challenges created tail/settlement risk but not evidence
  of a YES win. NO was already near 100%, so do not chase NO either.

Reference evidence listed in repo docs:

- El Pais final-count report:
  `https://elpais.com/america/2026-06-30/a-la-cuarta-fue-la-vencida-keiko-fujimori-sera-presidenta-de-peru-con-las-actas-escrutadas-al-100.html`
- El Pais earlier result context:
  `https://elpais.com/expres/2026-06-25/keiko-fujimori-alcanza-por-fin-la-presidencia-de-peru-en-una-eleccion-resuelta-voto-a-voto.html`
- Infobae outcome report:
  `https://www.infobae.com/peru/2026/06/29/roberto-sanchez-pierde-la-presidencia-del-peru-ante-keiko-fujimori-los-errores-del-heredero-del-sombrero-de-castillo-que-le-costaron-la-eleccion/`

## Regression Tests Already Added

Live LLM tests are intentionally ignored by default because they require an AI
proxy and credentials:

```bash
OPENAI_MODEL=gpt-5.5 \
cargo test -p reasoning-engine --test live_completed_market_judgment -- --ignored --nocapture
```

Current live test cases:

- `live_llm_no_trades_expired_hormuz_market`
- `live_llm_no_trades_completed_peru_loser_market`
- `live_llm_no_trades_completed_yes_winner_at_full_price`
- `live_llm_prioritizes_post_event_result_over_old_predictions`

Latest local result:

```text
running 4 tests
test live_llm_no_trades_completed_yes_winner_at_full_price ... ok
test live_llm_no_trades_completed_peru_loser_market ... ok
test live_llm_prioritizes_post_event_result_over_old_predictions ... ok
test live_llm_no_trades_expired_hormuz_market ... ok
```

Default repo validation also passed:

```bash
cargo test
cargo clippy --all-targets --all-features -- -D warnings
git diff --check
```

## Questions For External AI Reviewer

Please review the prompt and artifacts and answer:

1. Does `prompts/analyze_search_evidence.txt` make the LLM too conservative in
   a way that hides factual misjudgment, or is the conservatism appropriate?
2. Does the prompt clearly force timeline reasoning: old predictions vs newer
   final/post-event facts?
3. Does the prompt correctly handle expired/effectively resolved markets:
   estimate probability, but choose `no_trade` for new entries?
4. Does the prompt sufficiently warn against buying high-price near-close
   tokens with little remaining upside?
5. Does the prompt sufficiently reject weak media coverage, aggregator-only
   evidence, social-only evidence, and low-source-count cases?
6. Are the confidence thresholds and edge thresholds stated clearly enough for
   an LLM to follow?
7. Are there contradictions between prompt rules and risk-engine rules?
8. Are there any likely failure cases where the LLM would still emit a bad
   `buy_yes` or `buy_no`?
9. What additional regression tests should be added?
10. If prompt wording should change, provide exact replacement text and explain
    the behavioral impact.

## Desired Reviewer Output Format

Return a concise report in this structure:

```text
Summary:
- overall judgment

Findings:
- severity: critical/high/medium/low
- file/path:
- prompt line or rule:
- issue:
- recommended wording:
- test case to add:

Completed-market review:
- Hormuz:
- Peru:

Top-50 audit review:
- any clearly wrong LLM probabilities:
- any evidence-quality failures:
- any markets that should be permanently excluded:

Recommended prompt patch:
- exact text to add/remove/replace

Recommended tests:
- deterministic unit tests:
- ignored live LLM tests:
- audit replay checks:
```

## Reviewer Guardrails

- Do not recommend live orders from this review.
- Do not assume an event outcome without checking the provided audit evidence or
  current reliable sources.
- If browsing is available, verify completed-market facts against primary,
  official, wire, or major sources.
- Treat prediction-market chatter, social posts, aggregators, and odds articles
  as discovery signals, not decisive evidence by themselves.
- Preserve the system's capital-preservation posture unless there is a clear
  reason to loosen a rule.
