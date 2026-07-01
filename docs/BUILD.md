# Step 2 - Build And Usage Instructions

This repository is currently in the documentation phase. There is no Rust
workspace yet because implementation is blocked until explicit Step 4 approval.

## Current State

Completed:

- Architecture operating rules in `Agent.md`.
- Architecture design in `docs/ARCHITECTURE.md`.
- External integration doc index in `docs/EXTERNAL_DOCS.md`.
- System specification in `docs/SPEC.md`.
- Build and usage plan in this file.

Not created yet:

- `Cargo.toml`
- `crates/`
- `apps/`
- Rust source files.
- Prompt templates.
- Runtime config files.

## Prerequisites For Future Implementation

Expected local tools:

- Rust stable toolchain.
- Cargo.
- `rustfmt`.
- `clippy`.
- `curl`.
- `jq` for manual API inspection.

Expected external services:

- Search Intelligence API.
- Polymarket API.
- LLM provider API.

Current Search Intelligence API from local docs:

```text
Base URL: http://ssr:10000
Health:   GET /health
Search:   POST /search
```

From the workstation, bypass local proxy when testing SSR host ports:

```bash
curl --noproxy '*' http://ssr:10000/health
```

## Planned Build Commands

After Step 4 implementation approval and workspace creation:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace
```

These commands are intentionally listed as future commands. They are not
expected to pass before the Rust workspace exists.

## Planned Run Modes

### Research Only

Use this mode to test question understanding, Search API integration, and LLM
evidence analysis without creating order requests.

Expected behavior:

- Generates search queries.
- Calls Search API.
- Analyzes evidence.
- May find market candidates.
- Writes audit record.
- Does not create or submit orders.

### Dry Run

Use this mode as the default end-to-end workflow.

Expected behavior:

- Runs all research-only steps.
- Produces a trade decision.
- Runs risk checks.
- Creates a simulated order request only if risk allows it.
- Writes audit record.
- Does not submit orders.

### Live Trade

Use this mode only after explicit configuration.

Expected behavior:

- Runs dry-run workflow.
- Requires risk approval.
- Requires audit logging availability.
- Submits order through trade engine.
- Writes exchange response to audit log.

## Planned Configuration Files

Future config examples should live in `configs/`:

```text
configs/
|-- local.example.toml
`-- production.example.toml
```

Required sections:

- `application`
- `llm`
- `search_api`
- `polymarket`
- `risk`
- `audit`
- `prompts`

Secrets must not be committed. Example configs should use placeholders only.

## Planned Prompt Files

Prompt templates should live in `prompts/`:

```text
prompts/
|-- extract_keywords.txt
|-- generate_search_queries.txt
|-- analyze_search_evidence.txt
|-- find_market_candidates.txt
|-- make_trade_decision.txt
`-- explain_trade_reasoning.txt
```

Each prompt file should include:

- Prompt purpose.
- Expected input variables.
- Expected output shape.
- Version marker.

## Manual Search API Smoke Test

The downstream Search Intelligence Platform currently documents this request:

```bash
curl --noproxy '*' -sS http://ssr:10000/search \
  -H 'Content-Type: application/json' \
  -d '{"query":"OpenAI","sources":["news","reddit"]}' | jq
```

The trading agent should eventually wrap this through `crates/search-client`.

Expected usable response fields:

- `results[].source`
- `results[].title`
- `results[].url`
- `results[].content`
- `results[].author`
- `results[].published_at`
- `results[].score`
- `sources`
- `meta`

## Development Workflow

For future implementation work:

1. Read `Agent.md`.
2. Read `docs/ARCHITECTURE.md`.
3. Read `docs/SPEC.md`.
4. Read `docs/EXTERNAL_DOCS.md`.
5. Confirm the user has approved Step 4 implementation.
6. Create the Rust workspace skeleton.
7. Add shared types first.
8. Add pure business modules before external adapters.
9. Add dry-run workflow before live trading.
10. Keep live trading disabled by default.

## Git Workflow

After each major step:

```bash
git add .
git commit -m "feat: <describe current step>"
```

Do not push unless the user explicitly asks.

## Verification Expectations

Before implementation:

- Verify docs exist.
- Verify no source code was created early.
- Verify commits are split by step.

After implementation starts:

- `cargo fmt --all`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Search API smoke test.
- Dry-run workflow test.
- Audit record inspection.

Live trading verification must use a deliberately tiny configured limit and must
only run after the user explicitly requests it.
