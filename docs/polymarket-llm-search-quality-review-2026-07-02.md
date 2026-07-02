# Polymarket LLM/Search Quality Review

Generated on 2026-07-02 after the top-100 audit and the conservative prompt v2
sample run.

## Bottom Line

The execution/risk path is conservative, but the old research prompt was not
conservative enough by itself.

The top-100 audit did not expose an uncontrolled-loss path:

- 100/100 markets completed after retry.
- 0 selected-market mismatches.
- 0 edge/price calculation mismatches.
- 0 risk-allowed orders.
- LLM actions: 74 `NoTrade`, 20 `BuyNo`, 6 `BuyYes`.
- Every executable LLM action was rejected by risk:
  `price_stale=22`, `confidence_too_low=3`, `edge_too_small=1`.

That means the risk layer stopped all candidate orders in the audit. This is the
right default for a steady strategy. The issue was earlier in the pipeline: the
LLM sometimes emitted `BuyYes` or `BuyNo` even when confidence, edge, source
quality, or timeline quality did not justify an order.

## LLM Judgment

Before prompt v2, the LLM was often directionally reasonable but too willing to
label small apparent edges as buy actions. Examples from the completed top-100
audit:

- Mexico World Cup: `BuyYes`, confidence `0.43`, edge `0.0245`, rejected.
- Paraguay World Cup: `BuyYes`, confidence `0.55`, edge `0.0135`, rejected.
- Strait of Hormuz: `BuyNo`, confidence `0.62`, edge `0.0015`, rejected.
- US aliens by 2027: `BuyNo`, confidence `0.62`, edge `0.0400`, rejected.

This did not create an execution risk because risk rejected them, but it made
the AI trading record noisier than it should be.

Prompt v2 now forces:

- no trade unless confidence is at least `0.75`;
- no trade unless the selected side has at least `0.08` probability edge;
- no trade when the source/timeline quality is weak even if there is a numeric
  edge;
- confidence caps for stale, conflicting, aggregator-heavy, social-heavy, or
  secondary-source evidence.

The reasoning layer also has a hard evidence-quality gate now: if the LLM emits
`BuyYes` or `BuyNo` but the evidence set has no publication timestamps, only
weak sources, or no fresh high-quality source within 7 days, the decision is
downgraded to `NoTrade` and confidence is capped at `0.60`.

The post-change live sample was conservative:

- Market: `Will USA win the 2026 FIFA World Cup?`
- Action: `NoTrade`
- Probability YES: `0.032`
- Market YES price: `0.0275`
- Edge: `0.0045`
- Confidence: `0.58`
- Risk: `decision_not_executable`
- LLM returned `timeline_summary`, `source_quality=mixed`, and a
  `confidence_cap_reason`.

## Search Quality

Search did cover every audited market and market selection was correct in the
top-100 audit. That is good.

The weak point is evidence quality, especially for broad sports and political
markets:

- The old top-100 report sample had 500 displayed evidence rows.
- 456/500 displayed URLs were `news.google.com`.
- 41/500 were `reddit.com`.
- Only a few displayed rows exposed direct publisher domains.

Google News RSS is useful for discovery, but it hides the final source domain in
the URL. Without parsing the publisher from the title, the LLM can treat a
Google News aggregation row, a betting roundup, Reddit, and a major publisher as
similar evidence. That is not good enough for steady trading.

The audit runner now parses publisher hints from titles such as
`... - The New York Times`, assigns source tiers, and writes `evidence_quality`
to JSON/Markdown.

## Timeline Handling

The old prompt did not force a chronological timeline. This is dangerous for
Polymarket because many markets depend on exact dates, already-passed
deadlines, post-event results, or stale pre-event predictions.

Prompt v2 now requires the LLM to:

- compare evidence against the current analysis time;
- distinguish post-event facts from pre-event predictions;
- reject stale speculation;
- use no_trade when the deadline/resolution status may already have passed but
  current high-quality evidence is not decisive.

The sample report now also records evidence time coverage:

- `total_results=40`
- `dated_results=40`
- `fresh_7d_results=40`
- `recent_30d_results=40`
- `oldest_published_at=2026-06-28T09:12:00+00:00`
- `newest_published_at=2026-07-02T09:02:12+00:00`

The LLM output for the sample explicitly separated post-USA-vs-Bosnia evidence
from pre-USA-vs-Belgium evidence, then chose no_trade.

## Source Weighting

Source weighting is now implemented as a research-layer input and audit signal.
It does not bypass risk.

Current source tier order:

1. `official`
2. `wire_or_major`
3. `subject_specialist`
4. `market_data_or_odds`
5. `aggregator`
6. `social`
7. `unknown_or_secondary`

The LLM prompt tells the model to treat Google News/Yahoo/MSN/Reddit/blogs as
discovery or weak evidence unless a named high-quality publisher supports the
claim. The audit JSON now includes `source_tier_counts`, `top_publishers`,
`best_source_tier`, date coverage, and freshness counts.

## 60 Percent Market vs 70 Percent AI Estimate

A 60% YES market price and a 70% AI YES estimate is not automatically a trade.
For this system, it should only become a candidate if all of these are true:

- confidence is at least `0.75`;
- selected-side edge is at least `0.08`;
- the newest decisive evidence is timely;
- source quality is strong enough;
- evidence is not materially conflicting;
- price/book freshness passes risk;
- account exposure, same-market YES/NO direction, and stop-loss checks pass.

If any of those fail, the correct steady action is `no_trade`.

## New Artifacts

- Prompt v2: `prompts/analyze_search_evidence.txt`
- Sample v2 Markdown: `docs/polymarket-top-market-audit-prompt-v2-sample-2026-07-02.md`
- Sample v2 JSON: `docs/polymarket-top-market-audit-prompt-v2-sample-2026-07-02.json`
- Batch v2 comparison:
  `docs/polymarket-prompt-v2-batch-comparison-2026-07-02.md`
- Prior complete top-100 JSON:
  `docs/polymarket-top-market-audit-complete-2026-07-02.json`

## Remaining Improvements

The next improvement should be upstream search quality:

- Prefer direct article URLs over Google News RSS links where possible.
- Preserve publisher/domain explicitly in the Search API response.
- Add market-type-specific search templates, especially for sports brackets,
  elections, and date-bound resolution markets.
- Add typed `source_quality` fields to `TradeDecision` instead of keeping them
  only in raw LLM output and audit/report metadata.
