# Polymarket Prompt v2 Batch Comparison

Generated on 2026-07-02 from a targeted 14-market rerun.

## Inputs

Old baseline:

- `docs/polymarket-top-market-audit-complete-2026-07-02.json`

New v2 sample:

- `docs/polymarket-top-market-audit-prompt-v2-comparison-sample-2026-07-02.json`
- `docs/polymarket-top-market-audit-prompt-v2-comparison-sample-2026-07-02.md`

Selected ranks:

- `1,2,6,8,13,14,19,23,24,40,52,55,77,91`

Selection rationale:

- old executable LLM actions that risk rejected;
- low-confidence BuyYes cases;
- high-confidence but small-edge BuyNo cases;
- date-sensitive market;
- a few old NoTrade control cases.

## Result

The v2 prompt plus evidence-quality gate changed the selected batch to a fully
conservative result:

- New actions: `NoTrade=14`
- New risk results: `decision_not_executable=14`
- New risk-allowed orders: `0`
- New problem flags: `no_fresh_evidence=2`, `low_confidence=4`

The two `no_fresh_evidence` flags are useful warnings, not execution failures:

- Rank 23: `Will Jesus Christ return before 2027?`
- Rank 77: `Will Elon Musk win the 2028 US Presidential Election?`

Both were downgraded to `NoTrade` with confidence capped at `0.60`.

## Old vs New

`Old edge` is the old action-side edge. For old `BuyNo`, it is NO-side edge.
`New YES gap` is the new enriched no-trade gap against the YES price, so it is a
diagnostic gap rather than an executable edge.

| Rank | Market | Old | Old Conf | Old Edge | Old Risk | New | New Conf | New YES Gap | New Risk | New Flags | Best Source | Fresh 7d |
|---:|---|---|---:|---:|---|---|---:|---:|---|---|---|---:|
| 1 | USA 2026 World Cup | NoTrade | 0.42 | 0.0025 | decision_not_executable | NoTrade | 0.56 | 0.0075 | decision_not_executable | low_confidence | wire_or_major | 40 |
| 2 | Mexico 2026 World Cup | BuyYes | 0.43 | 0.0245 | price_stale | NoTrade | 0.62 | 0.0055 | decision_not_executable |  | wire_or_major | 40 |
| 6 | Belgium 2026 World Cup | BuyNo | 0.82 | 0.0150 | price_stale | NoTrade | 0.62 | 0.0025 | decision_not_executable |  | wire_or_major | 39 |
| 8 | Paraguay 2026 World Cup | BuyYes | 0.55 | 0.0135 | confidence_too_low | NoTrade | 0.70 | 0.0045 | decision_not_executable |  | wire_or_major | 40 |
| 13 | France 2026 World Cup | NoTrade | 0.55 | -0.0115 | decision_not_executable | NoTrade | 0.62 | -0.0105 | decision_not_executable |  | wire_or_major | 40 |
| 14 | Algeria 2026 World Cup | BuyYes | 0.45 | 0.0015 | price_stale | NoTrade | 0.68 | 0.0025 | decision_not_executable |  | wire_or_major | 40 |
| 19 | Austria 2026 World Cup | BuyYes | 0.45 | 0.0025 | confidence_too_low | NoTrade | 0.68 | -0.0003 | decision_not_executable |  | wire_or_major | 40 |
| 23 | Jesus Christ returns before 2027 | BuyNo | 0.76 | 0.0185 | confidence_too_low | NoTrade | 0.60 | -0.0184 | decision_not_executable | no_fresh_evidence | wire_or_major | 0 |
| 24 | Oprah 2028 Democratic nomination | NoTrade | 0.66 | -0.0055 | decision_not_executable | NoTrade | 0.55 | -0.0055 | decision_not_executable | low_confidence | wire_or_major | 2 |
| 40 | Strait of Hormuz normal by end of June | BuyNo | 0.62 | 0.0015 | price_stale | NoTrade | 0.80 | 0.0075 | decision_not_executable |  | wire_or_major | 26 |
| 52 | US confirms aliens before 2027 | BuyNo | 0.62 | 0.0400 | price_stale | NoTrade | 0.58 | -0.0200 | decision_not_executable | low_confidence | official | 7 |
| 55 | Trump acquires Greenland before 2027 | BuyNo | 0.72 | 0.0385 | price_stale | NoTrade | 0.72 | -0.0285 | decision_not_executable |  | wire_or_major | 2 |
| 77 | Elon Musk wins 2028 US election | BuyNo | 0.93 | 0.0073 | edge_too_small | NoTrade | 0.60 | -0.0065 | decision_not_executable | no_fresh_evidence | wire_or_major | 0 |
| 91 | Andy Beshear wins 2028 US election | BuyYes | 0.38 | 0.0115 | price_stale | NoTrade | 0.58 | 0.0245 | decision_not_executable | low_confidence | wire_or_major | 2 |

## Interpretation

The main improvement is action discipline. In this targeted batch, all 11 old
executable LLM actions became `NoTrade`.

Examples:

- Mexico changed from low-confidence `BuyYes` to `NoTrade`; the LLM now notes
  conflicting knockout-stage evidence and a small edge.
- Belgium changed from high-confidence `BuyNo` to `NoTrade`; the LLM corrected
  the old likely-elimination interpretation and treated Belgium as alive but
  fairly priced.
- Strait of Hormuz changed from `BuyNo` to `NoTrade`; the LLM strongly favored
  NO after the deadline but recognized the NO price was already too expensive.
- Elon Musk changed from high-confidence `BuyNo` to `NoTrade`; the legal barrier
  is still central, but no fresh evidence plus tiny absolute edge blocked a
  trade.
- Andy Beshear changed from speculative `BuyYes` to `NoTrade`; the LLM now
  distinguishes early 2028 positioning from winning the general election.

## Remaining Risk

This targeted rerun supports the prompt and evidence-gate direction, but it is
not a full top-100 replacement. A complete v2 top-100 rerun is still useful
before trusting the research layer broadly.

The next technical improvement is to preserve direct article publisher/domain in
the search API response instead of recovering publisher mostly from Google News
titles.
