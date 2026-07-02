# Polymarket Top 100 Audit Findings

Generated from the July 2, 2026 top-market audit run.

## Artifacts

- Full first-pass report: `docs/polymarket-top-market-audit-2026-07-02.md`
- Full first-pass JSON: `docs/polymarket-top-market-audit-2026-07-02.json`
- Timeout retry report: `docs/polymarket-top-market-audit-retry-2026-07-02.md`
- Timeout retry JSON: `docs/polymarket-top-market-audit-retry-2026-07-02.json`
- Complete merged JSON: `docs/polymarket-top-market-audit-complete-2026-07-02.json`
- LLM/search quality review after prompt v2:
  `docs/polymarket-llm-search-quality-review-2026-07-02.md`

## Coverage

- Top markets audited: 100
- Markets with completed LLM decision after retry: 100
- Selected-market mismatches: 0
- Edge/price calculation mismatches: 0
- Markets with no search evidence after successful workflow: 0
- Risk-allowed orders: 0

Two first-pass markets timed out at 180 seconds and were rerun successfully with
a longer timeout:

- Rank 29: `Will Byron Donalds win the 2028 Republican presidential nomination?`
- Rank 93: `Will Erika Kirk win the 2028 Republican presidential nomination?`

## Decision Distribution

- `NoTrade`: 74
- `BuyNo`: 20
- `BuyYes`: 6

Risk rejected every executable LLM action:

- `decision_not_executable`: 74
- `price_stale`: 22
- `confidence_too_low`: 3
- `edge_too_small`: 1

This is conservative from a loss-control perspective: the audit found no case
where the system would have placed an order in the current dry-run/risk setup.

## Prompt And Search Findings

The market-understanding path is broadly working:

- The selected Polymarket market matched the fixed top market in every completed
  run.
- Keyword extraction generally preserved the core entity, event, and timeframe.
- Search returned evidence for every completed market.
- The LLM usually recognized noisy evidence and lowered confidence instead of
  forcing a trade.

The main prompt issue was action discipline. Some LLM outputs used `BuyYes` or
`BuyNo` even when confidence or edge was too low for risk to accept. This did
not create a trading-loss path because the risk engine rejected those actions,
but it makes the AI trading log harder to read. The analysis prompt has been
tightened so low-confidence or low-edge cases should now return `no_trade`
directly.

## Runtime Findings

The local AI proxy returned intermittent 502s and some calls were slow. The LLM
client now has retry handling for 5xx/429/send failures and a 60 second HTTP
timeout, and the batch audit runner has a per-market timeout.

The local proxy worked with `OPENAI_MODEL=gpt-5.5`. Using the production example
model with this proxy produced 502s, so audit runs against this proxy should set
`OPENAI_MODEL=gpt-5.5` explicitly.

## Trading Readiness

The audit did not reveal a large uncontrolled-loss path in this workflow:

- No live order path is enabled.
- No top100 audit item passed risk.
- YES/NO side and edge calculations were consistent.
- No selected-market mismatch was observed.

The main remaining production blocker is price freshness. Many executable LLM
actions were rejected as `price_stale`, which is appropriate for safety, but it
means real trading needs a fresher CLOB quote/book adapter before any live order
adapter should be considered.
