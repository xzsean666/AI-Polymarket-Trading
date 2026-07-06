# Deploying to `ssr` (prebuilt, aarch64)

Runbook for the dry-run deployment of the AI Polymarket trading agent on the `ssr`
host. Reflects the actual deployment performed on 2026-07-06.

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
| Mode | `dry_run` / `allow_live_trading = false` — **no live trades** |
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
  -e "ssh -o BatchMode=yes" \
  ./ root@ssr:/home/dockers/ai-polymarket-trading/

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
  -e "ssh -o BatchMode=yes" ./ root@ssr:/home/dockers/ai-polymarket-trading/
# on ssr
cd /home/dockers/ai-polymarket-trading
# re-run steps 3 (recompile) only if Rust code changed; then:
docker compose -f docker-compose.deploy.yml up -d --build
```

Config/`.env`-only change: skip the recompile, just `up -d --build` (or `restart`).

## Rollback / stop

```sh
docker compose -f docker-compose.deploy.yml down        # stop + remove container (keeps volume)
docker compose -f docker-compose.deploy.yml down -v      # also drop the data volume
```

The `ai-polymarket-data` volume persists audit records and trading records across redeploys.

## Secrets & config

- `.env` on `ssr` holds the real secrets (`OPENAI_API_KEY`, `ANTHROPIC_API_KEY`,
  `OPENAI_BASE_URL`, `ANTHROPIC_BASE_URL`, `POLYMARKET_PK`, `POLYMARKET_FUNDER`) and is the
  container `env_file`. It is gitignored; keep it off version control.
- LLM is a **failover pool** (see `docs/AI_CONTEXT.md`): primary `openai` + a `claudecode`
  (Anthropic Messages API) `[[llm.fallback]]`, both currently pointed at the `joe-ubuntu:8317`
  proxy.

## Verify checklist

- `curl http://ssr:10801/health` → `{"status":"ok"}`
- `docker logs ai-polymarket-trading | grep "listening"` → `0.0.0.0:10801`
- `docker logs ai-polymarket-trading | grep "config loaded"` → `production.sean.test.toml`
- Position monitor loop logs a cycle every 300s (no-op with 0 positions).

## Known issues / findings (dry-run check, 2026-07-06)

1. **LLM proxy `joe-ubuntu:8317` is unreachable from `ssr`.** It resolves over Tailscale
   (`100.119.91.14`) but `ping` gives 100% loss and `curl` times out on both hostname and IP —
   a **Tailscale ACL / firewall** issue between the `ssr` node and the `tagged-devices`
   (`joe-ubuntu`) node. **Required fix (on your side):** allow `ssr → joe-ubuntu:8317` in the
   tailnet ACL (and ensure the proxy listens on the tailscale interface). Until then, every
   LLM call from `ssr` fails.
2. **`POST /runs` fails (HTTP 500) while the proxy is down**, after ~3–6 min. The failover pool
   works correctly (logs show `openai` retry ×3 → "trying next backend" → `claudecode`), but
   `build_search_plan` has **no non-LLM fallback** (only `analyze_evidence` degrades to a
   conservative `no_trade`), so the whole run errors once both backends are exhausted. Each
   unreachable attempt blocks the full 60s client timeout, so failure is slow.
3. The server itself stays **healthy** throughout (`/health` OK); the position monitor cycle
   completes normally (0 positions → no LLM call). No panics/crashes.

Once fix (1) is in place, `/runs` should complete normally and the pool will use `openai`
first, `claudecode` on failure.
