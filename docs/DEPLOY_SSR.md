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
  --exclude='.env*' \
  -e "ssh -o BatchMode=yes" \
  ./ root@ssr:/home/dockers/ai-polymarket-trading/
# NOTE: `--exclude='.env*'` is REQUIRED. The host `.env` holds the real secrets
# (LLM API key, wallet key). Without this exclude, a stray local `.env` will
# overwrite the host's — silently swapping the API key and config path.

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
  --exclude='.env*' \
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
  not from `.env`: primary `openai` Responses gateway
  `https://ai.yxkl.cloud/v1/responses` with `deepseek-v4-flash`, fallback
  `claudecode` Messages gateway `https://ai.yxkl.cloud/v1/messages` with
  `Deepseek-v4-flash`, and escalation `openai` Responses gateway with
  `deepseek-v4-pro`.
- LLM is a **failover pool** (see `docs/AI_CONTEXT.md`): primary OpenAI
  Responses, Anthropic Messages fallback, then token-free `heuristic` fallback.
  Keep stale `OPENAI_BASE_URL` / `ANTHROPIC_BASE_URL` overrides out of `.env`
  unless intentionally changing the runtime endpoint, because environment
  overrides replace the TOML primary before provider construction.

## Live risk sizing notes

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

## Known issues / findings

1. The previous `joe-ubuntu:8317` proxy was unreachable from `ssr`; SSR now points at the
   reachable `ai.yxkl.cloud` gateway instead.
2. API auth is still disabled unless `[application].api_key_env` is configured. Keep the port
   private or add API-key auth before exposing it beyond trusted networks.
3. Broad runs using `news`, `reddit`, `truth_social`, and `x` can be slow because
   unavailable upstreams still consume per-query timeout. For focused dry-run
   validation, pass a narrow `search_sources` list such as `["news"]`.
