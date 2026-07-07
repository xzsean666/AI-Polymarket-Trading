# Step 2 - System Specification

This document is the product and engineering specification for the AI
Polymarket Trading Agent. It contains no implementation code.

## System Goal

Build a Rust service that can:

1. Receive a natural-language prediction-market question.
2. Generate search queries from that question.
3. Call an external Search Intelligence API.
4. Ask an LLM to reason over the returned evidence.
5. Find the matching Polymarket market and outcome tokens.
6. Compare estimated probability against market price.
7. Apply risk controls.
8. Execute a trade only when all gates pass.
9. Write a complete append-only audit record.

The target user is operating an AI-assisted prediction-market trading workflow.
The system must be understandable and extendable by future AI sessions.

## Non-Goals

The system will not implement:

- Search engine infrastructure.
- Crawlers or social data collectors.
- Vector database or embedding search.
- Model training.
- Reinforcement learning.
- Backtesting engine in the MVP.
- Multi-exchange execution in the MVP.
- Multi-account execution in the MVP.

## MVP Scope

MVP includes:

- One API server entry point.
- One LLM provider behind a replaceable interface.
- One Search Intelligence API provider.
- One Polymarket account.
- Market discovery for binary Polymarket markets.
- Market order execution first.
- Limit order data contracts, but optional live execution.
- Basic risk controls.
- Append-only audit logging.
- Dry-run mode.
- Live-trade mode gated by explicit configuration.

## Required Execution Modes

### Dry Run

- Default mode.
- Runs the full workflow through risk checks.
- Does not submit orders.
- Writes audit records with `execution_mode = "dry_run"`.
- Returns what would have been submitted.

### Live Trade

- Must be explicitly enabled in configuration.
- Requires validated Polymarket credentials.
- Requires audit logging to be available.
- Requires risk engine approval.
- Writes audit records with `execution_mode = "live_trade"`.

### Research Only

- Calls LLM and Search API.
- May find market candidates.
- Does not create order requests.
- Useful for prompt testing and evidence review.

## Functional Requirements

### User Question Intake

Input:

- Natural-language question.
- Optional execution mode.
- Optional maximum order amount.
- Optional source filter for search.
- Optional request metadata.

Output:

- Run ID.
- Final status.
- Decision summary.
- Audit record ID.

Validation:

- Question must be non-empty.
- Question must be prediction-market compatible.
- Live execution requires explicit live mode.

### Prompt Management

The system must support:

- Prompt template files.
- Prompt names.
- Prompt versions.
- Structured parameter injection.
- Rendered prompt capture in audit logs.

Required prompt categories:

- Keyword extraction.
- Search-query generation.
- Search evidence analysis.
- Market candidate review.
- Trade decision.
- Trade reasoning explanation.

### LLM Reasoning

The LLM layer must produce structured outputs for:

- Extracted keywords.
- Search query plan.
- Evidence summary.
- Supporting evidence.
- Opposing evidence.
- Estimated event probability.
- Confidence score.
- Proposed trade action.
- Reasoning summary.

The system must reject LLM outputs that:

- Fail schema validation.
- Omit required fields.
- Produce unsupported actions.
- Produce probabilities outside 0.0 to 1.0.
- Produce confidence outside 0.0 to 1.0.

### Search API Integration

The Search API layer must:

- Call the external Search Intelligence API.
- Support a configurable base URL.
- Support optional source selection.
- Preserve per-source status.
- Normalize search results into shared internal types.
- Retain raw response metadata for audit.

Expected external Search API fields:

- `results[]`
- `results[].source`
- `results[].title`
- `results[].url`
- `results[].content`
- `results[].author`
- `results[].published_at`
- `results[].score`
- `sources`
- `meta`

Failure behavior:

- A failed source does not automatically fail the run.
- Critical source failures may lower confidence or stop live trading.
- Total Search API failure must stop before reasoning and trading.

### Market Discovery

Market discovery must:

- Search for Polymarket markets matching the user question.
- Search within the configured top candidate window. MVP default is 100
  candidates.
- Return ranked candidates.
- Include market ID and outcome token IDs.
- Include market status.
- Include best-known YES and NO prices.
- Include liquidity if available.
- Include an explanation of why the market matches.
- Prioritize matching markets that already exist in the portfolio snapshot
  before opening new markets.

Market discovery must reject or stop live execution when:

- No active market is found.
- Multiple candidates are close and ambiguous.
- Outcome token IDs are missing.
- The market is closed, resolved, paused, or too illiquid.

### Trade Decision

A decision must contain:

- Action: `buy_yes`, `buy_no`, `no_trade`, or `needs_review`.
- Estimated event probability.
- Market-implied probability.
- Edge.
- Confidence.
- Evidence references.
- Reasoning summary.

Decision rules:

- `no_trade` is the default safe action.
- `needs_review` is required for ambiguous market mapping or weak evidence.
- Buy actions require probability edge and confidence above configured limits.

### Risk Control

Minimum risk controls:

- Maximum single order amount.
- Maximum market exposure.
- Maximum total account exposure.
- Maximum number of open markets. MVP default is 10.
- Maximum daily loss.
- Maximum unrealized loss per market.
- Stop-loss fraction by position cost basis.
- No bidirectional YES/NO holdings in the same market.
- No averaging down while an existing same-side position is losing, unless
  explicitly enabled in risk configuration.
- Minimum confidence.
- Minimum probability edge.
- Minimum market liquidity.
- Maximum acceptable price staleness.
- Maximum market time-to-close. Default is 5 days; markets farther from close
  are rejected for new buys.
- Stricter near-close checks. Default near-close window is 24 hours; near-close
  buys require a larger probability edge and reject very high side prices.
- Minimum relevant media/search evidence coverage before any buy.

Risk result and audit context must include:

- Allowed or rejected status.
- Machine-readable reason code.
- Human-readable explanation.
- Checked limits.
- Portfolio snapshot used for the check.

Risk rejection must prevent order execution.

Stop-loss behavior in the MVP is fail-closed: when an existing position crosses
the configured unrealized-loss amount or fraction, the risk engine rejects new
orders for that side and records `stop_loss_required`. Automatic sell/reduce
orders are not implemented until a signed Polymarket CLOB execution adapter and
account position reader are added.

### Trade Execution

Trade execution must:

- Accept only risk-approved requests.
- Construct Polymarket-compatible orders.
- Submit orders only in live mode.
- Return order status and exchange response.
- Record failed, rejected, partial, and filled outcomes.

Supported MVP actions:

- Buy YES.
- Buy NO.
- Market order.

Designed but optional in MVP:

- Limit order.
- Order cancellation.
- Post-only behavior.

### Audit Logging

Audit logging is mandatory for every run.

Each audit record must include:

- Run ID.
- Timestamp.
- Execution mode.
- User question.
- Configuration snapshot or config version.
- Prompt names, versions, and rendered prompts.
- LLM raw output and parsed output.
- Search queries.
- Search API raw metadata.
- Normalized search results.
- Market candidates.
- Selected market.
- Trade decision.
- Portfolio snapshot used by risk checks.
- Risk result.
- Order request if created.
- Order response if submitted.
- Final status.

Audit records must be append-only. Correction records may be added, but previous
records must not be deleted or mutated as part of normal operation.

## Non-Functional Requirements

### AI Understandability

- Each crate must have one primary responsibility.
- Each crate must have visible inputs and outputs.
- Shared types must avoid circular dependencies.
- Module names must describe business purpose.
- Avoid hidden state and implicit behavior.

### Reliability

- External API timeouts must be configured.
- Failed dependencies must produce explicit errors.
- Partial source failures must be visible in the final result.
- Live trading must fail closed.

### Security

- Secrets must not be committed.
- Polymarket credentials must be loaded from secure configuration or secret
  manager paths.
- Audit logs must avoid storing private keys or raw secrets.
- Live execution must require explicit opt-in configuration.
- Production HTTP deployments must be protected by a private network boundary,
  reverse proxy, firewall, or explicit service-level API-key authentication if
  exposed outside trusted infrastructure.

### Observability

- Every run must have a run ID.
- Logs must include module-level failure reasons.
- API responses must include enough status to locate the failed stage.
- Audit records must allow later reconstruction.

### Configuration

Configuration must be centralized and typed.

Required config groups:

- Application mode.
- LLM provider.
- Search API base URL and timeout.
- Polymarket API credentials and endpoints.
- Risk limits.
- Audit storage backend.
- Prompt directory and prompt versions.

Configuration should support hot reload for risk limits and prompt versions when
implementation begins. Live credential changes should require process restart
unless a secure reload design is explicitly added.

## High-Level Workflow

```text
Receive user question
Create audit run
Render keyword prompt
Build cached search plan for keywords and search queries
Call Search Intelligence API
Normalize search evidence
Find Polymarket market candidates
Render analysis prompt
Call LLM for probability and decision proposal
Calculate market edge
Run risk checks
If approved and live mode, execute order
Write final audit record
Return decision summary and audit ID
```

## Public API Shape

The MVP API server should expose:

- Health check endpoint.
- Submit question endpoint.
- Get run status endpoint.
- Get audit summary endpoint.

The exact HTTP routes will be finalized during implementation, but the API must
separate request submission from audit retrieval.

## Acceptance Criteria

Architecture and docs phase is complete when:

- `Agent.md` exists at repo root.
- `docs/ARCHITECTURE.md` exists.
- `docs/EXTERNAL_DOCS.md` exists.
- `docs/SPEC.md` exists.
- `docs/BUILD.md` exists.
- `docs/nextsession.md` exists after Step 3.
- No implementation code is added before Step 4 approval.
- Each major step has its own git commit.

Implementation phase will be complete when:

- Rust workspace builds.
- Unit tests cover shared types, validation, risk checks, and adapters.
- Dry-run workflow executes end to end.
- Search API integration is smoke tested against configured base URL.
- Live trading remains disabled by default.
- Audit log records every dry-run stage.
- Live trading has an explicit manual enablement path and risk gate.

## Open Questions

- Which LLM provider will be used first.
- Which Polymarket API/auth flow will be used first.
- Which audit storage backend will be used first.
- Whether MVP live execution should start with market orders only or include
  limit orders.
- Whether local-only development should keep unauthenticated HTTP enabled.
