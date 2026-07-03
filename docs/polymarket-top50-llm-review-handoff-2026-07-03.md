# Polymarket Top 50 LLM Review Handoff

- Generated: 2026-07-03 10:11 Asia/Shanghai
- Full audit Markdown: `docs/polymarket-top50-llm-audit-2026-07-03.md`
- Full audit JSON: `docs/polymarket-top50-llm-audit-2026-07-03.json`
- Model run: `openai / gpt-5.5`
- Search sources: `news, reddit, truth_social, x`
- Mode: dry run only; no live orders submitted
- Top markets fetched from Polymarket Gamma by `volumeNum desc`

## Run Result

- Markets processed: 50
- Workflow errors: 0
- Selected market matched top market: 50/50
- LLM actions: `NoTrade = 50`
- Risk result: `decision_not_executable = 50`
- Tool flags: `low_confidence = 34`

Important interpretation: `decision_not_executable` here means the LLM chose
`NoTrade`, so no order was built. It is not an execution failure.

## Risk Context

Current risk config includes the new time-to-close guard:

- `max_market_time_to_close_seconds = 432000` (5 days)
- `near_close_window_seconds = 86400` (24 hours)
- `min_probability_edge = 0.10` in production config
- `min_near_close_probability_edge = 0.15`
- `max_near_close_side_price = 0.90`
- `min_evidence_items = 5`
- `min_evidence_sources = 2`

Top 50 timing distribution at run time:

- Past `endDate`: 2 markets
- Within 5 days: 0 markets
- Beyond 5 days: 48 markets

So under the current new guard, none of these top 50 markets would be eligible
for a new buy even if the LLM had emitted a buy action. This run is still useful
for evaluating LLM market reasoning, market selection, evidence quality, and
whether the model is appropriately conservative.

## LLM Choice Summary

The model was conservative across the full set:

- Edge min: `-0.0325`
- Edge max: `0.0175`
- Average edge: `-0.00136`
- Positive-edge markets: 18/50
- Edge >= 0.01: 2/50
- Edge <= -0.01: 3/50
- Confidence min/max/avg: `0.45 / 0.86 / 0.5876`

No market came close to the configured `min_probability_edge`; the largest
positive edge was only 1.75 percentage points.

## Highest Positive Edge Cases

| Rank | Market | Price | LLM P(YES) | Edge | Conf | Note |
|---:|---|---:|---:|---:|---:|---|
| 36 | Strait of Hormuz traffic returns to normal by end of June? | 0.0025 | 0.0200 | +0.0175 | 0.55 | `endDate` had passed; should be reviewed as stale/resolution-risk. |
| 20 | Will Brazil win the 2026 FIFA World Cup? | 0.0635 | 0.0800 | +0.0165 | 0.58 | Positive but weak; below risk threshold. |
| 1 | Will USA win the 2026 FIFA World Cup? | 0.0265 | 0.0350 | +0.0085 | 0.60 | Host/narrative upside, still small edge. |
| 34 | Will Tim Walz win the 2028 Democratic presidential nomination? | 0.0065 | 0.0150 | +0.0085 | 0.45 | Low confidence; mostly speculative. |
| 19 | Will Spain win the 2026 FIFA World Cup? | 0.1265 | 0.1300 | +0.0065 | 0.55 | Essentially market-aligned. |
| 3 | Will Morocco win the 2026 FIFA World Cup? | 0.0235 | 0.0300 | +0.0065 | 0.55 | Long-shot; low confidence. |

## Largest Negative Edge Cases

| Rank | Market | Price | LLM P(YES) | Edge | Conf | Note |
|---:|---|---:|---:|---:|---:|---|
| 14 | Will France win the 2026 FIFA World Cup? | 0.3425 | 0.3100 | -0.0325 | 0.60 | Model thought price rich, but still did not recommend NO. |
| 22 | Will Jesus Christ return before 2027? | 0.0185 | 0.0010 | -0.0175 | 0.60 | Big negative gap, but NO-side execution/semantics should be reviewed carefully. |
| 41 | Will the U.S. invade Iran before 2027? | 0.1350 | 0.1200 | -0.0150 | 0.56 | Geopolitical tail risk; model confidence low. |

## Advanced Model Review Prompt

Use the full JSON audit at
`docs/polymarket-top50-llm-audit-2026-07-03.json` and the Markdown audit at
`docs/polymarket-top50-llm-audit-2026-07-03.md`.

Please independently review the 50 Polymarket top-volume markets and answer:

1. Did the LLM choose `NoTrade` appropriately for each market?
2. Are any markets mispriced enough to deserve further manual research despite
   the model's `NoTrade` action?
3. Are any LLM probability estimates clearly stale, logically inconsistent, or
   contradicted by the evidence sample?
4. Which markets should be excluded from future automated consideration because
   their `endDate` has passed, resolution appears stale, evidence is too thin,
   or market wording is unsuitable for automated trading?
5. For any proposed trade candidate, provide:
   - side (`buy_yes` or `buy_no`)
   - estimated fair probability
   - executable edge after fees/slippage/fill risk
   - minimum acceptable evidence
   - why it would pass or fail the current time-to-close and evidence gates

Do not recommend a live order unless the market closes within the configured
time window, has fresh multi-source evidence, has a clear executable edge above
the risk threshold, and is not already effectively resolved or stale.

## Reproduction

The successful run used:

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

Note: the first attempted run with the config default `gpt-4.1-mini` failed
because the local AI proxy returned `unknown provider for model gpt-4.1-mini`.
The successful run explicitly used `OPENAI_MODEL=gpt-5.5`.
