#!/usr/bin/env python3
"""List every realized (actually filled) sell/exit trade found in the audit trail.

Run ON the host that owns the audit volume (e.g. `ssh root@ssr`). See
../README.md for background and the audit directory path.

A "realized trade" here means: trade_decision.action is sell_yes/sell_no,
order_response.status == "accepted", AND the fill was real (making_amount and
taking_amount both > 0 — excludes the known CLOB "DELAYED; making_amount=0
taking_amount=0" zero-fill bug, which is not an actual close).

Entry price comes from that same audit record's account_snapshot.positions
average_price for the matching condition_id/market_id (the position's own
cost basis at the moment of the sell decision, before the sell reduces it).
Exit price is taking_amount/making_amount from the fill.
"""
import argparse
import glob
import json
import os
import re

FILL_RE = re.compile(r"making_amount=([0-9.]+)\s+taking_amount=([0-9.]+)")


def market_key(market: dict) -> str:
    return market.get("condition_id") or market.get("market_id") or ""


def find_entry_price(record: dict, key: str):
    snapshot = record.get("account_snapshot") or {}
    for position in snapshot.get("positions", []):
        position_key = position.get("condition_id") or position.get("slug") or ""
        if position_key == key or key in (position.get("slug") or ""):
            return position.get("average_price")
    return None


def iter_realized_trades(audit_dir: str, since: str):
    for path in glob.glob(os.path.join(audit_dir, "*.json")):
        try:
            record = json.load(open(path))
        except Exception:
            continue
        created_at = record.get("created_at") or ""
        if since and created_at < since:
            continue
        decision = record.get("trade_decision") or {}
        action = decision.get("action")
        if action not in ("sell_yes", "sell_no"):
            continue
        order_response = record.get("order_response") or {}
        if order_response.get("status") != "accepted":
            continue
        match = FILL_RE.search(order_response.get("message") or "")
        if not match:
            continue
        making, taking = float(match.group(1)), float(match.group(2))
        if making <= 0 or taking <= 0:
            continue
        market = record.get("selected_market") or {}
        key = market_key(market)
        entry_price = find_entry_price(record, key)
        exit_price = taking / making
        pnl = None
        if entry_price is not None:
            pnl = (exit_price - entry_price) * making
        yield {
            "created_at": created_at,
            "question": market.get("question"),
            "side": "yes" if action == "sell_yes" else "no",
            "shares": making,
            "entry_price": entry_price,
            "exit_price": exit_price,
            "pnl": pnl,
            "reasoning": decision.get("reasoning", ""),
        }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--audit-dir",
        default="/var/lib/docker/volumes/ai-polymarket-trading_ai-polymarket-data/_data/audit",
    )
    parser.add_argument("--since", default="", help="ISO8601 timestamp, e.g. 2026-07-20T00:00:00Z")
    args = parser.parse_args()

    trades = sorted(iter_realized_trades(args.audit_dir, args.since), key=lambda t: t["created_at"])

    header = f"{'when':<24} {'side':<4} {'shares':>7} {'entry':>7} {'exit':>7} {'pnl':>8}  market"
    print(header)
    print("-" * len(header))
    total_pnl = 0.0
    counted = 0
    for t in trades:
        pnl_str = f"{t['pnl']:>8.4f}" if t["pnl"] is not None else "     n/a"
        entry_str = f"{t['entry_price']:>7.4f}" if t["entry_price"] is not None else "    n/a"
        print(
            f"{t['created_at'][:19]:<24} {t['side']:<4} {t['shares']:>7.4f} "
            f"{entry_str} {t['exit_price']:>7.4f} {pnl_str}  {t['question']}"
        )
        if t["pnl"] is not None:
            total_pnl += t["pnl"]
            counted += 1

    print("-" * len(header))
    wins = sum(1 for t in trades if t["pnl"] is not None and t["pnl"] > 0)
    losses = sum(1 for t in trades if t["pnl"] is not None and t["pnl"] <= 0)
    print(f"Total: {len(trades)} realized trades, {counted} with known PnL "
          f"({wins} wins / {losses} losses), net PnL = {total_pnl:.4f}")


if __name__ == "__main__":
    main()
