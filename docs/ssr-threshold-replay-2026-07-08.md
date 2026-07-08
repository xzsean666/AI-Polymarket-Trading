# SSR threshold replay - 2026-07-08

This note records why the SSR live scanner was not trading under the prior
entry thresholds, and the threshold change made for small-wallet live
observation.

## Change

Active SSR profile:

- `configs/production.sean.test.toml`
- prompt: `prompts/analyze_search_evidence.txt`

Entry thresholds were changed from:

- `min_confidence = 0.80`
- `min_probability_edge = 0.10`

to:

- `min_confidence = 0.60`
- `min_probability_edge = 0.03`

The account and exposure caps were not changed:

- `max_single_order_amount = 1.0`
- `max_market_exposure = 2.0`
- `max_total_exposure = 4.5`
- `max_open_markets = 3`

Near-close protection remains stricter:

- `near_close_window_seconds = 86400`
- `min_near_close_probability_edge = 0.15`
- `max_near_close_side_price = 0.90`

## Replay basis

SSR data snapshot:

- window: `2026-07-07T03:41:12Z` to `2026-07-08T02:00:59Z`
- trading records: `308`
- records with selected market and both YES/NO prices: `269`

Observed live outcomes before this change:

- `no_trade`: `300`
- `needs_review`: `8`
- executable buy/sell actions: `0`
- `decision_not_executable`: `308`
- orders submitted to CLOB: `0`

This means the previous configuration was not failing at CLOB submission. The
LLM/policy layer did not emit executable entry actions, so the risk layer never
created an order request.

## Threshold replay

Unique-market candidates from the same records:

| Thresholds | Raw numeric candidates | Strict filtered candidates |
| --- | ---: | ---: |
| `confidence >= 0.80`, `edge >= 0.10` | 0 | 0 |
| `confidence >= 0.75`, `edge >= 0.08` | 1 | 0 |
| `confidence >= 0.65`, `edge >= 0.05` | 1 | 0 |
| `confidence >= 0.60`, `edge >= 0.05` | 5 | 1 |
| `confidence >= 0.60`, `edge >= 0.03` | 11 | 4 |
| `confidence >= 0.55`, `edge >= 0.03` | 33 | 5 |

The strict filter excluded malformed markets, evidence mismatches, missing
prices/token ids, extreme side prices, inactive/closed markets, and markets
inside the 24-hour near-close window.

The current `0.80 / 0.10` thresholds produced zero candidates in this replay.
Keeping those thresholds means the scanner is expected to keep recording mostly
`no_trade` decisions unless the market/evidence quality becomes much stronger.

## Expected effect

With `0.60 / 0.03`, the replay produced four strict candidates over roughly one
day. This is the first setting in the replay that matched the operational goal
of surfacing around three tradeable markets per day while keeping position and
near-close protections in place.

This is a live observation setting, not a claim of profitability. Review
`data/trading-records/<funder>/ai-trades.jsonl` and the CLOB order responses
after the scanner has run for at least one day before deciding whether to keep,
tighten, or loosen the thresholds.
