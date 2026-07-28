#!/usr/bin/env python3
"""Print the most recent account PnL snapshot and open-position table.

Run ON the host that owns the audit volume (e.g. `ssh root@ssr`) — it reads
the audit JSON files directly off disk, no API calls. See ../README.md for
the audit directory path and why this can't run inside the app container.
"""
import argparse
import glob
import json
import os


def find_latest_snapshot(audit_dir: str, scan_limit: int):
    files = glob.glob(os.path.join(audit_dir, "*.json"))
    files.sort(key=os.path.getmtime, reverse=True)
    for f in files[:scan_limit]:
        try:
            record = json.load(open(f))
        except Exception:
            continue
        snapshot = record.get("account_snapshot")
        if snapshot and snapshot.get("positions") is not None:
            return record.get("created_at"), snapshot
    return None, None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--audit-dir",
        default="/var/lib/docker/volumes/ai-polymarket-trading_ai-polymarket-data/_data/audit",
    )
    parser.add_argument(
        "--scan-limit",
        type=int,
        default=200,
        help="how many of the most recently modified audit files to scan for a snapshot",
    )
    args = parser.parse_args()

    created_at, snapshot = find_latest_snapshot(args.audit_dir, args.scan_limit)
    if snapshot is None:
        print(f"no account snapshot found in the {args.scan_limit} most recent audit files")
        return

    pnl = snapshot.get("pnl_snapshot") or {}
    print(f"Snapshot as of: {created_at}")
    print(json.dumps(pnl, indent=2))

    positions = [p for p in snapshot.get("positions", []) if abs(p.get("size") or 0) > 1e-9]
    if not positions:
        print("\nNo open positions.")
        return

    rows = []
    for p in positions:
        size = p.get("size") or 0
        avg = p.get("average_price") or 0
        cur = p.get("current_price") or 0
        cost = size * avg
        value = size * cur
        pnl_abs = value - cost
        pnl_pct = (pnl_abs / cost * 100) if cost else 0
        rows.append((p.get("title") or p.get("slug"), p.get("outcome"), size, avg, cur, cost, value, pnl_abs, pnl_pct))

    rows.sort(key=lambda r: r[7])  # worst PnL first
    print(f"\nOpen positions ({len(rows)}):")
    header = f"{'market':<55} {'side':<4} {'size':>8} {'entry':>7} {'now':>7} {'cost':>7} {'value':>7} {'pnl':>8} {'pnl%':>7}"
    print(header)
    print("-" * len(header))
    for title, side, size, avg, cur, cost, value, pnl_abs, pnl_pct in rows:
        title = (title or "?")[:55]
        print(
            f"{title:<55} {side or '?':<4} {size:>8.4f} {avg:>7.4f} {cur:>7.4f} "
            f"{cost:>7.4f} {value:>7.4f} {pnl_abs:>8.4f} {pnl_pct:>6.1f}%"
        )


if __name__ == "__main__":
    main()
