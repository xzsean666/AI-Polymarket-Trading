#!/usr/bin/env python3
"""Break down realized_trades.py's output by market category (win rate, total/avg PnL).

Run ON the host that owns the audit volume (e.g. `ssh root@ssr`), from this
same directory (it imports realized_trades.py next to it). See ../README.md.

Categories mirror the exclusion/threshold rules already in
crates/app-orchestrator/src/lib.rs (is_evidence_starved_category,
is_single_match_win_on_date_market, is_binary_single_event_market) — kept
finer-grained here since this is for statistics, not a scanner filter.
"""
import argparse
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from realized_trades import iter_realized_trades  # noqa: E402


def categorize(question: str) -> str:
    q = (question or "").lower()
    if "military action" in q:
        return "geopolitical_bracket"
    if "highest temperature" in q or "°" in question:
        return "weather_bracket"
    if any(coin in q for coin in ("bitcoin", "ethereum", "solana", "xrp", "dogecoin", "cardano")) and (
        "price of" in q or "reach $" in q or "dip to $" in q
    ):
        return "crypto_bracket"
    if "ships transit" in q or "strait of hormuz" in q:
        return "shipping_bracket"
    if "tweets from" in q:
        return "social_media_bracket"
    if any(marker in q for marker in ("s&p 500", "(spy)", "stock", "nasdaq")) and (
        "hit" in q or "price" in q or "$" in question
    ):
        return "stock_price_bracket"
    if re_win_on_date(question) or " vs " in q or " vs. " in q or "to win the" in q or "method of victory" in q:
        return "single_match_sports"
    return "other"


def re_win_on_date(question: str) -> bool:
    lower = question.lower()
    if " win on " not in lower:
        return False
    after = lower.rsplit(" win on ", 1)[1].rstrip("?").strip()
    return len(after) == 10 and after[4] == "-" and after[7] == "-"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--audit-dir",
        default="/var/lib/docker/volumes/ai-polymarket-trading_ai-polymarket-data/_data/audit",
    )
    parser.add_argument("--since", default="")
    args = parser.parse_args()

    trades = list(iter_realized_trades(args.audit_dir, args.since))
    by_category = {}
    for t in trades:
        if t["pnl"] is None:
            continue
        category = categorize(t["question"] or "")
        by_category.setdefault(category, []).append(t)

    header = f"{'category':<22} {'trades':>6} {'wins':>5} {'losses':>7} {'win%':>6} {'total_pnl':>10} {'avg_pnl':>9}"
    print(header)
    print("-" * len(header))
    for category, items in sorted(by_category.items(), key=lambda kv: -sum(t["pnl"] for t in kv[1])):
        wins = sum(1 for t in items if t["pnl"] > 0)
        losses = sum(1 for t in items if t["pnl"] <= 0)
        total = sum(t["pnl"] for t in items)
        avg = total / len(items)
        win_rate = wins / len(items) * 100
        print(f"{category:<22} {len(items):>6} {wins:>5} {losses:>7} {win_rate:>5.1f}% {total:>10.4f} {avg:>9.4f}")


if __name__ == "__main__":
    main()
