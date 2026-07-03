# Rust Docker Deployment

This repository deploys the Rust `api-server` binary from the workspace package
`apps/api-server`. The container runtime contract is:

- Binary: `api-server`.
- Container port: `8080`.
- Health endpoint: `GET /health`.
- Runtime config: `AI_POLYMARKET_CONFIG=configs/production.example.toml`.
- Persistent data: `/app/data`, with audit logs under `/app/data/audit`.
- Runtime resources copied into the image: `configs/` and `prompts/`.

The current service supports research and dry-run workflows. Live Polymarket
order submission is still guarded until the signed CLOB adapter is implemented.

## Deployment Files

Generated files:

- `Dockerfile`: builds the Rust binary inside Docker.
- `Dockerfile.prebuilt`: packages a prebuilt Linux binary.
- `Dockerfile.prebuilt.cn`: packages a prebuilt Linux binary with China-friendly
  Debian image and apt mirror defaults.
- `docker-compose.yml`: source-build deployment.
- `docker-compose.prebuilt.yml`: prebuilt deployment.
- `docker-compose.prebuilt.cn.yml`: China-optimized prebuilt deployment.
- `.dockerignore`: keeps build context small and excludes secrets.
- `scripts/build-prebuilt.sh`: creates `deploy/prebuilt` artifacts.
- `deploy/prebuilt/README.md`: documents ignored prebuilt artifacts.

## Production Config

Docker uses `configs/production.example.toml` by default. For container port
publishing, production config must listen on all interfaces:

```toml
[application]
bind_address = "0.0.0.0:8080"
```

Keep real secrets out of git. Start from:

```bash
cp .env.production.example .env.production
```

When using a real `.env.production`, pass it to Compose for both variable
interpolation and container env injection:

```bash
AI_POLYMARKET_ENV_FILE=.env.production docker compose --env-file .env.production up -d --build
```

Minimum production env:

```bash
AI_POLYMARKET_CONFIG=configs/production.example.toml
AI_POLYMARKET_HTTP_PORT=8080
OPENAI_API_KEY=
OPENAI_BASE_URL=http://joe-ubuntu:8317/v1/responses
AI_POLYMARKET_SEARCH_API_BASE_URL=http://ssr:10000
AI_POLYMARKET_DEBUG=false
POLYMARKET_PK=
POLYMARKET_FUNDER=
```

`OPENAI_BASE_URL` and `AI_POLYMARKET_SEARCH_API_BASE_URL` override the TOML
values at runtime. `AI_POLYMARKET_HTTP_PORT` controls the host-side compose port
mapping only; the container still listens on `8080`.

The production example does not require a separate service API key. If the HTTP
API is exposed outside a private network, protect it with a reverse proxy,
firewall, or an explicit `[application] api_key_env` setting.

Keep Polymarket account addresses in the env file, not in TOML. The production
TOML intentionally omits account addresses; `POLYMARKET_USER_ADDRESS` overrides
the read-only account address when set, otherwise `POLYMARKET_FUNDER` is used
for account snapshots.

Set `AI_POLYMARKET_DEBUG=true` for diagnostic runs. When `RUST_LOG` is not set,
debug mode logs every workflow step plus Search API, Polymarket Gamma, LLM,
risk, trade-guard, and audit details for the project crates. `RUST_LOG` takes
precedence if you need a custom filter.

## Source Build Deployment

Use this when the deploy machine or CI should compile from source:

```bash
docker compose up -d --build
```

With `.env.production`:

```bash
AI_POLYMARKET_ENV_FILE=.env.production docker compose --env-file .env.production up -d --build
```

Equivalent direct build:

```bash
docker build -f Dockerfile -t ai-polymarket-trading:local .
```

The source Dockerfile uses `rust:1-bookworm` for the build stage and
`debian:bookworm-slim` for runtime. Override images when needed:

```bash
AI_POLYMARKET_RUST_IMAGE=rust:1.88-bookworm \
AI_POLYMARKET_RUNTIME_IMAGE=debian:bookworm-slim \
docker compose build
```

## Prebuilt Deployment

Use this when CI or the host builds the release binary first and Docker should
only package runtime files:

```bash
scripts/build-prebuilt.sh
docker compose -f docker-compose.prebuilt.yml up -d --build
```

With `.env.production`:

```bash
scripts/build-prebuilt.sh
AI_POLYMARKET_ENV_FILE=.env.production docker compose --env-file .env.production -f docker-compose.prebuilt.yml up -d --build
```

The prebuilt script writes:

```text
deploy/prebuilt/bin/api-server
deploy/prebuilt/configs/
deploy/prebuilt/prompts/
deploy/prebuilt/BUILD_INFO
```

Build the image directly:

```bash
docker build -f Dockerfile.prebuilt -t ai-polymarket-trading:prebuilt .
```

The prebuilt binary must be built for the same OS and CPU architecture as the
runtime image. For the default Debian runtime, build on Linux/glibc for the
target architecture.

## China-Optimized Prebuilt Deployment

Use this when Docker Hub or Debian apt access is slow from the deployment host:

```bash
scripts/build-prebuilt.sh
docker compose -f docker-compose.prebuilt.cn.yml up -d --build
```

With `.env.production`:

```bash
scripts/build-prebuilt.sh
AI_POLYMARKET_ENV_FILE=.env.production docker compose --env-file .env.production -f docker-compose.prebuilt.cn.yml up -d --build
```

Defaults:

```text
AI_POLYMARKET_CN_RUNTIME_IMAGE=m.daocloud.io/docker.io/library/debian:bookworm-slim
AI_POLYMARKET_DEBIAN_MIRROR=mirrors.aliyun.com
```

Override them if the host has a better local mirror:

```bash
AI_POLYMARKET_CN_RUNTIME_IMAGE=debian:bookworm-slim \
AI_POLYMARKET_DEBIAN_MIRROR=mirrors.tuna.tsinghua.edu.cn \
docker compose -f docker-compose.prebuilt.cn.yml build
```

## Runtime Checks

Check compose rendering:

```bash
docker compose config
docker compose -f docker-compose.prebuilt.yml config
docker compose -f docker-compose.prebuilt.cn.yml config
```

Check service state:

```bash
docker compose ps
docker compose logs --tail=100 ai-polymarket-trading
curl -fsS http://127.0.0.1:8080/health
```

For a debug run:

```bash
AI_POLYMARKET_DEBUG=true \
AI_POLYMARKET_ENV_FILE=.env.production \
docker compose --env-file .env.production up -d

docker compose logs -f --tail=200 ai-polymarket-trading
```

Create a dry-run request:

```bash
curl -sS http://127.0.0.1:8080/runs \
  -H 'Content-Type: application/json' \
  -d '{
    "question": "Will OpenAI release GPT-6 before 2027?",
    "execution_mode": "dry_run",
    "max_order_amount": 5,
    "search_sources": ["news", "reddit"],
    "portfolio_snapshot": {
      "positions": [],
      "total_exposure": 0,
      "daily_realized_pnl": 0,
      "updated_at": null
    }
  }'
```

## Common Issues

If `docker compose config` fails with a missing env file, create
`.env.production` from `.env.production.example` or pass:

```bash
AI_POLYMARKET_ENV_FILE=.env.production.example docker compose config
```

If host curl cannot reach the service but Docker health is healthy, verify that
`configs/production.example.toml` uses `0.0.0.0:8080`, not `127.0.0.1:8080`.

If startup fails with `OPENAI_API_KEY` missing, the selected TOML config uses
`[llm] provider = "openai"`. Set `OPENAI_API_KEY` or use a heuristic config for
local plumbing tests.

If the prebuilt image fails with `exec format error`, rebuild
`deploy/prebuilt/bin/api-server` on the target CPU architecture.
