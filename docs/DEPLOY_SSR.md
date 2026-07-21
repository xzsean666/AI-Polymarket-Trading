# Deploying to `ssr` (prebuilt, aarch64)

Runbook for the `ssr` deployment of the AI Polymarket trading agent. Reflects the
prebuilt ARM64 deployment shape and the current small-wallet live scanner profile.

## What is deployed

| Item | Value |
|---|---|
| Host | `ssr` (Linux **aarch64/ARM64**), Docker 29 + Compose v5, reached via `ssh root@ssr` |
| Deploy dir | `/home/dockers/ai-polymarket-trading` (rsynced working tree) |
| Image | `ai-polymarket-trading:prebuilt` (built from `Dockerfile.prebuilt`) |
| Compose file | `docker-compose.deploy.yml` (host networking, healthcheck on 10801) |
| Container | `ai-polymarket-trading`, `restart: unless-stopped` |
| App port | `0.0.0.0:10801` (from `configs/production.sean.test.toml`), reachable at `http://ssr:10801` |
| Config | `configs/production.sean.test.toml` (set via `AI_POLYMARKET_CONFIG` in `.env`) |
| Mode | Default manual `/runs` mode is `dry_run`; the scanner runs `live_trade` with `allow_live_trading = true` and `trade_execution.provider = "polymarket_clob"` |
| Data volume | `ai-polymarket-data` → `/app/data` (audit + trading records) |

## Key wrinkle: ARM64 + "prebuilt"

`ssr` is **aarch64**, but the committed `deploy/prebuilt/bin/api-server` is **x86-64** and
will not run there. The prebuilt image just *copies* a precompiled binary, so a matching
`arm64` binary must be produced first. There is **no Rust toolchain on `ssr`**, so we compile
inside a throwaway `rust:bookworm` container (native arm64), which runs
`scripts/build-prebuilt.sh` and writes `deploy/prebuilt/{bin,configs,prompts}`.

`crates.io`, its sparse index, and `github.com` are all reachable from `ssr`, so no cargo
mirror is needed.

## Deploy from scratch

```sh
# 1. Sync the working tree to ssr (from your dev machine, repo root)
rsync -az --delete \
  --exclude='target/' --exclude='.git/' --exclude='data/' --exclude='node_modules/' \
  --exclude='.env*' --exclude='deploy/prebuilt/' \
  -e "ssh -o BatchMode=yes" \
  ./ root@ssr:/home/dockers/ai-polymarket-trading/
# NOTE: `--exclude='.env*'` is REQUIRED. The host `.env` holds the real secrets
# (LLM API key, wallet key). Without this exclude, a stray local `.env` will
# overwrite the host's — silently swapping the API key and config path.
# NOTE: `--exclude='deploy/prebuilt/'` is REQUIRED. That dir holds the compiled
# arm64 binary built ON ssr. Your dev machine's copy is x86_64; without this
# exclude, `--delete` overwrites the host's arm64 binary with an x86 one and the
# container crash-loops with `exec format error`. The step-3 build regenerates
# deploy/prebuilt on ssr, so it must never be pushed from the dev machine.
# (Hit on 2026-07-10 during a config-only redeploy that skipped the step-3 build.)

# 2. On ssr: point the deployed env at the sean.test config
ssh root@ssr
cd /home/dockers/ai-polymarket-trading
sed -i 's#^AI_POLYMARKET_CONFIG=.*#AI_POLYMARKET_CONFIG=configs/production.sean.test.toml#' .env

# 3. Compile the arm64 binary in a rust container (native aarch64).
#    NOTE: use `bash -c` (NOT `bash -lc`) — a login shell drops
#    /usr/local/cargo/bin from PATH and you get "cargo: command not found".
docker rm -f aipm-build 2>/dev/null || true
docker run -d --name aipm-build \
  -v /home/dockers/ai-polymarket-trading:/work -w /work \
  -v aipm-cargo-registry:/usr/local/cargo/registry \
  -e PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
  rust:bookworm \
  bash -c './scripts/build-prebuilt.sh'
docker logs -f aipm-build          # ~6 min build; wait for "prebuilt artifacts written"
file deploy/prebuilt/bin/api-server # must say: ELF 64-bit ... ARM aarch64
docker rm -f aipm-build

# 4. Build the slim image and start
docker compose -f docker-compose.deploy.yml build
docker compose -f docker-compose.deploy.yml up -d

# 5. Verify
curl -fsS http://127.0.0.1:10801/health          # {"status":"ok"}
docker ps --filter name=ai-polymarket-trading     # Up (healthy)
```

## Update / redeploy (code or config change)

```sh
# from dev machine
rsync -az --delete --exclude='target/' --exclude='.git/' --exclude='data/' \
  --exclude='.env*' --exclude='deploy/prebuilt/' \
  -e "ssh -o BatchMode=yes" ./ root@ssr:/home/dockers/ai-polymarket-trading/
# on ssr
cd /home/dockers/ai-polymarket-trading
# re-run steps 3 (recompile) only if Rust code changed; then:
docker compose -f docker-compose.deploy.yml up -d --build
```

TOML/config change: skip the Rust recompile, copy `configs/` into `deploy/prebuilt/configs/`,
then run `docker compose -f docker-compose.deploy.yml up -d --build`. Pure `.env` changes only
need `docker compose -f docker-compose.deploy.yml up -d` so the container is recreated with the
new environment.

**arm64 binary safety:** always keep `--exclude='deploy/prebuilt/'` on rsync (see the
from-scratch note above). On a config-only redeploy you skip the step-3 build, so nothing
regenerates the arm64 binary — if rsync clobbered it with the dev machine's x86 copy, the
container will `exec format error`. If that happens, just re-run step 3 on ssr (cargo is a
cache no-op when code is unchanged; it only re-copies the intact arm64 binary from
`target/release`) and redeploy.

## Rollback / stop

```sh
docker compose -f docker-compose.deploy.yml down        # stop + remove container (keeps volume)
docker compose -f docker-compose.deploy.yml down -v      # also drop the data volume
```

The `ai-polymarket-data` volume persists audit records and trading records across redeploys.

## Secrets & config

- `.env` on `ssr` holds the real secrets (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`,
  `POLYMARKET_PK`, `POLYMARKET_FUNDER`) and is the container `env_file`.
  It is gitignored; keep it off version control.
- SSR currently takes LLM URLs/models from `configs/production.sean.test.toml`,
  not from `.env`: `[llm]` screener is `openai` Responses gateway
  `https://ai.yxkl.cloud/v1/responses` with `gpt-5.6-luna` (no `web_search`;
  by design there is **no retry and no fallback** here — an error or
  empty/degenerate response just skips the market). `[llm.escalation]` judge
  is the same gateway with `gpt-5.6-terra` plus `web_search = true`; only
  markets the screener flags get escalated there for an independent,
  web-grounded verdict. `gpt-5.4`/`gpt-5.4-mini` must **never** be used on
  this gateway — they return a broken "Codex coding-agent" build that echoes
  its own system prompt instead of analyzing, silently turning every call
  into a conservative no-op. There is currently no `[llm.fallback]` entry
  configured, so neither backend falls back to Anthropic or `heuristic`.
- The LLM layer supports an **ordered failover pool** (see `docs/AI_CONTEXT.md`)
  when `[[llm.fallback]]` entries are present, but SSR's current config runs
  single-backend screener + escalation as above. Keep stale
  `OPENAI_BASE_URL` / `ANTHROPIC_BASE_URL` overrides out of `.env` unless
  intentionally changing the runtime endpoint, because environment overrides
  replace the TOML primary before provider construction.

## Outbound proxy (Shadowsocks / VLESS) for Polymarket API traffic

`ssr` is on a CN network, so Polymarket's CLOB/Gamma/Data API calls need to go
through a proxy node. This is baked into the same container (no sidecar, no
other container affected) via `scripts/docker-entrypoint.sh`, which supports
two interchangeable backends selected by `PROXY_TYPE`:

- `PROXY_TYPE=ss` (default) — Shadowsocks via `sslocal` (shadowsocks-rust).
  Set `SS_SERVER` / `SS_SERVER_PORT` / `SS_PASSWORD` (and optionally
  `SS_METHOD`, default `aes-256-gcm`; `SS_LOCAL_PORT`, default `1080`).
- `PROXY_TYPE=vless` — VLESS+REALITY via Xray-core (`xray`). Set `VLESS_SERVER`
  / `VLESS_PORT` / `VLESS_UUID` (and optionally `VLESS_FLOW`, default
  `xtls-rprx-vision`; `VLESS_NETWORK`, default `tcp`; `VLESS_SECURITY`,
  default `reality`; `VLESS_SNI`; `VLESS_FP`, default `chrome`; `VLESS_PBK`;
  `VLESS_SID`; `VLESS_LOCAL_PORT`, default `1080`) — these map directly to the
  fields of a `vless://` share link. This is a **backup** path: the SS node
  has known intermittent SOCKS5 drops (see "Known issues"), and switching to
  VLESS is a one-line `.env` change (`PROXY_TYPE=vless`) plus redeploy — the
  SS credentials stay in `.env` unused, ready to switch back the same way.
- All `.env` variables for both backends are in `.env.production.example`.
- On container start, the entrypoint starts the selected backend's client
  locally and exports `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` (+
  `NO_PROXY=127.0.0.1,localhost`) before `exec`'ing `api-server`. Only one
  backend runs at a time.
- **LLM traffic never uses this proxy** — `crates/llm-core` explicitly calls
  `.no_proxy()`, so it keeps going straight to the `ai.yxkl.cloud` gateway above.
- The internal search-API sidecar (`[search_api].base_url`, `http://ssr:10010`
  as of 2026-07-17 — see below) also never uses it — `search-client` bypasses
  via `[search_api].bypass_proxy` (default `true`).
- Polymarket CLOB (`polymarket_client_sdk_v2`), Gamma (`market-finder`), and Data
  API (`account-client`) calls all pick up the proxy env vars automatically.
- Leave both `SS_SERVER` and `VLESS_SERVER` unset to run without a proxy
  (entrypoint skips straight to `exec`).
- Verify the tunnel directly: `docker exec ai-polymarket-trading curl -s
  --socks5-hostname 127.0.0.1:${SS_LOCAL_PORT:-1080} https://ifconfig.me`
  (or `${VLESS_LOCAL_PORT:-1080}` when `PROXY_TYPE=vless`) should return the
  active backend's exit node IP.

## Live risk sizing notes

- For an AI decision that can create an order, the selected Gamma market is
  fetched again by market id inside the execution lock immediately before risk
  evaluation. The refreshed prices replace the scanner cycle-start snapshot,
  edge is recomputed, and the refresh observation time drives `price_stale`.
  A failed refresh does not bypass safety: the original stale-price rejection
  remains active.
- `price_stale` means the selected market's Polymarket price timestamp is older
  than `[risk].max_price_staleness_seconds` (currently 300s in the SSR profile).
  It still hard-rejects because stale price invalidates the edge and limit price.
- `[risk].min_evidence_sources = 2` remains the normal evidence-quality bar.
  When a candidate has enough evidence items but only one source category,
  `[risk].low_evidence_source_order_fraction = 0.25` lets it continue with a
  reduced order amount instead of rejecting. For the current scanner
  `max_order_amount = 1.0`, that caps a one-source entry at 0.25.

## Verify checklist

- `curl http://ssr:10801/health` → `{"status":"ok"}`
- `docker logs ai-polymarket-trading | grep "listening"` → `0.0.0.0:10801`
- `docker logs ai-polymarket-trading | grep "config loaded"` → `production.sean.test.toml`
- `POST /runs` in `dry_run` should complete without `LLM backend failed` warnings.
- If a candidate enters pro review, logs should include
  `cascade: supplemental search evidence collected` before
  `cascade: escalated to pro model; using its independent verdict`.
- Position monitor loop logs a cycle every 300s (no-op with 0 positions).

## Manual intervention endpoints

Both endpoints below reuse the same machinery as the automated position
monitor (market resolution, `evaluate_exit`, order/cleanup execution, audit +
trading-record persistence) — only the trigger differs. Both default
`execution_mode` to `dry_run` when omitted and require `"confirm": true`, and
neither endpoint requires an API key today (port is trusted-network-only; see
"Known issues" #2).

- `POST /positions/close` — force-sell one, several, or all currently held
  positions right now, independent of the deterministic stop-loss/take-profit
  rules the automated monitor uses. Body:
  `{"condition_ids": ["0x..."], "close_all": false, "exit_fraction": 1.0, "execution_mode": "live_trade", "confirm": true}`
  (`condition_ids` ignored if `close_all` is true; `exit_fraction` defaults to
  full close).
- `POST /positions/cleanup` — manually trigger the redeem/merge-to-USDC
  cleanup flow for one, several, or all held positions that are closed,
  expired, redeemable, or mergeable, instead of waiting for the next automated
  monitor cycle (which runs cleanup under `[cleanup].execution_mode`,
  currently `dry_run` in production). Body:
  `{"condition_ids": ["0x..."], "cleanup_all": false, "execution_mode": "live_trade", "confirm": true}`.
  **Real on-chain redemption does not work for this account today.** This
  account trades through a Polymarket proxy/smart-contract wallet
  (`signature_type = "poly1271"` in `[trade_execution]`), so the CTF outcome
  tokens are held by the proxy wallet address, not by the EOA derived from
  `POLYMARKET_PK`. `PolymarketCtfCleanupEngine` (`crates/trade-engine`) only
  makes a *direct* `redeemPositions`/`redeemNegRisk` contract call signed by
  that EOA — there is no proxy-forwarding/meta-transaction logic in the
  vendored `polymarket_client_sdk_v2` CTF client. A direct call would act on
  the EOA's own (empty) token balance, not the proxy's, so it cannot recover
  a proxy-held position's value; it would only waste gas. Polymarket's own
  redemption path for proxy/Safe-wallet accounts goes through their Relayer
  API (Builder API credentials + gasless meta-tx), which is not implemented
  here. Until that's built, leave `[cleanup].provider = "guarded"` (the
  current production default) and use `/positions/cleanup` in `dry_run` for
  visibility only — do not flip `allow_live_cleanup`/`allow_negative_risk_cleanup`
  or `provider = "polymarket_ctf"` expecting it to actually redeem this
  account's positions.

## Known issues / findings

1. The previous `joe-ubuntu:8317` proxy was unreachable from `ssr`; SSR now points at the
   reachable `ai.yxkl.cloud` gateway instead.
2. API auth is still disabled unless `[application].api_key_env` is configured. Keep the port
   private or add API-key auth before exposing it beyond trusted networks.
3. **Search backend migrated 2026-07-17**: `[search_api].base_url` is now
   `http://ssr:10010` (Deep-Research-Backend, `/v1/research` protocol),
   replacing `http://ssr:10000` (Search-Intelligence-Platform, `/search`
   protocol) — confirmed via live comparison to return far more relevant
   results on niche/compound market questions, full crawled document text
   instead of ~500-char snippets, real `published_at` dates (the evidence
   quality gate needs at least one dated item to allow an executable
   decision), and a working Truth Social fallback. `default_sources` in
   `[search_api]` is a legacy holdover from the old named-source protocol
   and is now unused by `search-client` — 10010 has no per-request source
   selection, it fans out to a fixed composite of sources server-side. The
   escalation (judge) LLM engine additionally gets up to 30 evidence items
   with full document text (vs. the screener's 20 summary-only items) —
   see `crates/reasoning-engine/src/lib.rs` (`with_evidence_limit`,
   `with_full_content`).
