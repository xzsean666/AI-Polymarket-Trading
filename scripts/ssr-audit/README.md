# ssr-audit scripts

Ad-hoc analysis tools for the live trading bot's audit trail, built up while
investigating stop-loss failures and win/loss patterns on 2026-07-23. All
three are stdlib-only Python 3 (no pip install needed) and read the audit
JSON files directly off disk — they do not call any API and make no changes.

## Where the data lives

The audit trail (one JSON file per decision run — scanner candidate,
position-monitor cycle, cleanup, etc.) lives on the **ssr host itself**, not
inside a container:

```
/var/lib/docker/volumes/ai-polymarket-trading_ai-polymarket-data/_data/audit/*.json
```

The container (`ai-polymarket-trading`) has no `python3` installed, so these
scripts must run **on the host**, not via `docker exec`. There can be
15,000-20,000+ files (one per scanner/monitor cycle since deployment), and
the same held position is re-audited every cycle for as long as it stays
open — that's why every script here matches by `condition_id` (falling back
to `market_id`/`slug`) rather than by question text.

## Running

Copy the folder to the host once, then run scripts there:

```bash
scp -r scripts/ssr-audit root@ssr:/tmp/ssr-audit
ssh root@ssr "cd /tmp/ssr-audit && python3 account_status.py"
```

Or invoke a single script without a persistent copy:

```bash
ssh root@ssr "python3 -" < scripts/ssr-audit/account_status.py
```

(the one-liner form only works for `account_status.py` and
`realized_trades.py`, since `category_stats.py` imports `realized_trades.py`
as a local module — copy the folder for that one.)

Full-history scans (no `--since`) read all 15k+ files and take 20-60+
seconds; pass `--since <ISO8601>` to narrow the window and speed things up.

## Scripts

### `account_status.py`

Prints the most recent account PnL snapshot (`realized_pnl`,
`unrealized_cash_pnl`, `total_pnl`, `open_position_count`, ...) plus a table
of every currently open position with entry price, current price, and
$/% PnL, sorted worst-to-best.

```
ssh root@ssr "cd /tmp/ssr-audit && python3 account_status.py"
```

### `realized_trades.py`

Lists every **actually filled** exit (sell_yes/sell_no with
`order_response.status == accepted` and a real nonzero fill — excludes the
known CLOB `DELAYED; making_amount=0 taking_amount=0` zero-fill bug, which is
not a real close) across the audit history, with entry price, exit price,
and $ PnL per trade, plus a win/loss/net-PnL summary line.

```
ssh root@ssr "cd /tmp/ssr-audit && python3 realized_trades.py --since 2026-07-20T00:00:00Z"
```

Entry price comes from that same closing record's own
`account_snapshot.positions[].average_price` (the position's real cost basis
at the moment of the sell decision) — not a separate lookup of the original
buy fill, so it's robust even when the original entry audit file can't be
found.

### `category_stats.py`

Runs `realized_trades.py`'s extraction, buckets each trade into a market
category (`single_match_sports`, `geopolitical_bracket`, `weather_bracket`,
`crypto_bracket`, `shipping_bracket`, `social_media_bracket`,
`stock_price_bracket`, `other`), and prints win rate / total PnL / average
PnL per category. The category rules mirror (but are more fine-grained than)
the scanner-level exclusions in
`crates/app-orchestrator/src/lib.rs` (`is_evidence_starved_category`,
`is_single_match_win_on_date_market`, `is_binary_single_event_market`) — see
those functions for the authoritative, currently-enforced rules; this script
is for after-the-fact statistics, not a live filter.

```
ssh root@ssr "cd /tmp/ssr-audit && python3 category_stats.py"
```

**Caveat established 2026-07-23**: every realized close so far has been an
early exit via stop-loss/take-profit, none have been held to actual market
resolution — so "win" here means "price moved favorably before risk
management fired," not "the original directional call was correct at
settlement." With ~28 total realized trades to date, category averages are
easily swung by one or two outliers; re-run periodically as more trades
close rather than treating any single run as a final verdict.
