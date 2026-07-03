# Step 1 - Architecture Design

This document defines the architecture for a Rust-based AI Polymarket trading
agent. It is architecture only. It intentionally contains no implementation
code.

## Purpose

The system accepts a user natural-language market question, gathers external
evidence through a search API, asks an LLM to reason over the evidence, finds
the matching Polymarket market, checks risk, optionally executes a trade, and
records the complete decision trail.

The system does not implement search engines, crawlers, vector databases,
embedding pipelines, model training, or external data collection.

## Overall Architecture

```text
User Question
    |
    v
Application Orchestrator
    |
    +--> Prompt Manager
    +--> LLM Core
    +--> Search Client
    +--> Reasoning Engine
    +--> Market Finder
    +--> Risk Engine
    +--> Trade Engine
    +--> Audit Log
```

The architecture has three high-level layers:

```text
LLM Layer
    - prompt management
    - question understanding
    - query generation
    - evidence reasoning
    - trade decision proposal

Search API Layer
    - external search API client
    - result normalization
    - source-status handling

Trading Layer
    - Polymarket market discovery
    - risk checks
    - order construction
    - order execution
    - audit logging
```

## Directory Structure

Target structure after implementation approval:

```text
.
|-- Agent.md
|-- docs/
|   |-- ARCHITECTURE.md
|   |-- SPEC.md
|   |-- BUILD.md
|   |-- EXTERNAL_DOCS.md
|   `-- nextsession.md
|-- prompts/
|   |-- extract_keywords.txt
|   |-- generate_search_queries.txt
|   |-- analyze_search_evidence.txt
|   |-- find_market_candidates.txt
|   |-- make_trade_decision.txt
|   `-- explain_trade_reasoning.txt
|-- configs/
|   |-- local.example.toml
|   `-- production.example.toml
|-- crates/
|   |-- shared-types/
|   |-- prompt-manager/
|   |-- llm-core/
|   |-- search-client/
|   |-- reasoning-engine/
|   |-- market-finder/
|   |-- risk-engine/
|   |-- trade-engine/
|   |-- audit-log/
|   `-- app-orchestrator/
|-- apps/
|   `-- api-server/
`-- scripts/
    |-- check-config.sh
    `-- smoke-search-api.sh
```

No source files are created during this architecture step.

## Module Definitions

### `shared-types`

- Purpose: Own all cross-crate data structures.
- Input: None directly; other crates import these types.
- Output: Typed contracts such as search results, market candidates, decisions,
  risk results, order requests, order responses, and audit records.
- Dependencies: Serialization, time, decimal/number libraries.

Shared types prevent circular dependencies and make data flow visible.

### `prompt-manager`

- Purpose: Load, version, validate, and render prompt templates.
- Input: Prompt name, prompt version, and structured parameters.
- Output: Rendered prompt text plus prompt metadata for audit logging.
- Dependencies: Filesystem template loader and shared prompt metadata types.

Prompt templates are data, not business logic. Runtime code should not contain
large hardcoded prompt bodies.

### `llm-core`

- Purpose: Provide a replaceable interface for LLM calls.
- Input: Rendered prompt, model configuration, and expected output schema.
- Output: Parsed LLM response with raw response retained for audit.
- Dependencies: LLM provider client, prompt-manager, shared-types.

The LLM provider must be replaceable. Business modules should depend on an LLM
trait, not a concrete provider.

### `search-client`

- Purpose: Call the external Search Intelligence API and normalize the response.
- Input: Search query, optional source list, timeout, and result limit.
- Output: Normalized search results and source-status metadata.
- Dependencies: HTTP client, shared-types, Search Intelligence API contract.

This module does not crawl, scrape, summarize, or store long-term history.

### `reasoning-engine`

- Purpose: Convert evidence into a decision proposal.
- Input: User question, search results, market prices, and rendered prompt
  responses.
- Output: Probability estimate, confidence score, supporting evidence, opposing
  evidence, and proposed action.
- Dependencies: llm-core, prompt-manager, shared-types.

The reasoning engine proposes a decision. It does not place trades.

### `market-finder`

- Purpose: Find the Polymarket market and token identifiers that match the user
  question.
- Input: User question, optional generated market-search terms, and Polymarket
  API configuration.
- Output: Ranked market candidates with market ID, outcome token IDs, prices,
  liquidity, status, and match rationale.
- Dependencies: Polymarket API adapter, shared-types.

If the market match is ambiguous, the output must preserve ambiguity and the
orchestrator should stop before trading.
The MVP searches a top-100 candidate window and the orchestrator prioritizes
matching markets that already appear in the portfolio snapshot.

### `risk-engine`

- Purpose: Enforce position, exposure, loss, liquidity, and confidence limits.
- Input: Proposed trade decision, account state, market state, and risk config.
- Output: Allow or reject result with explicit reasons.
- Dependencies: shared-types and account/position reader interfaces.

Risk rejection must prevent order execution. Protective checks include
single-order size, per-market exposure, total exposure, daily loss, same-market
YES/NO bidirectional holding prevention, stop-loss thresholds, and rejection of
averaging down into losing positions unless explicitly enabled. MVP also caps
the number of open markets at 10 while still allowing already-held markets to
be processed. New buy checks also enforce market close-time bounds, stricter
near-close edge/price limits, price freshness, liquidity, and relevant media
evidence coverage.

### `trade-engine`

- Purpose: Convert approved decisions into Polymarket orders and submit them.
- Input: Risk-approved order request and Polymarket credentials.
- Output: Order response, rejected order response, or execution error.
- Dependencies: Polymarket exchange adapter, shared-types.

This module must not call the LLM or Search API.

### `audit-log`

- Purpose: Write append-only decision records.
- Input: User question, prompts, search payloads, LLM outputs, market candidates,
  risk results, order requests, and order responses.
- Output: Durable audit records.
- Dependencies: Storage backend and shared-types.

Audit records are part of the trading system, not optional debug logs.

### `app-orchestrator`

- Purpose: Coordinate the full workflow without owning business logic.
- Input: User question and runtime configuration.
- Output: Final run status, decision summary, and audit record identifier.
- Dependencies: All domain module traits.

The orchestrator is the main application flow. It should stay readable and avoid
embedding provider-specific logic.

### `api-server`

- Purpose: Expose the system as a service.
- Input: HTTP requests containing user questions and optional execution mode.
- Output: HTTP responses containing run status, decision summary, and audit ID.
- Dependencies: app-orchestrator and configuration loader.

The API server is an adapter. It must not contain trading logic.

## Data Flow

```text
1. User submits a market question.
2. Orchestrator creates an audit run.
3. Prompt Manager renders keyword and search-query prompts.
4. LLM Core extracts keywords and search queries.
5. Search Client calls the external Search Intelligence API.
6. Search Client returns normalized evidence and source status.
7. Market Finder locates matching Polymarket markets and outcome token IDs.
8. Reasoning Engine asks the LLM to evaluate evidence against market prices.
9. Reasoning Engine produces a proposed decision.
10. Risk Engine evaluates the proposed order.
11. Trade Engine submits an order only when risk allows execution.
12. Audit Log records every input, prompt, result, decision, and order response.
13. API Server returns the final run status and audit ID.
```

## Core Data Contracts

The implementation should define typed equivalents for these concepts:

- `UserQuestion`: original user input and request metadata.
- `SearchQueryPlan`: extracted keywords and generated search queries.
- `SearchResult`: source, title, URL, content, author, published time, score.
- `SearchSourceStatus`: per-provider success, failure, timeout, or skipped state.
- `MarketCandidate`: Polymarket market, outcome tokens, price, liquidity, status.
- `EvidenceAssessment`: supporting evidence, opposing evidence, probability, and
  confidence.
- `TradeDecision`: buy yes, buy no, no trade, or needs review.
- `RiskResult`: allowed or rejected with machine-readable reason codes.
- `OrderRequest`: market ID, token ID, side, order type, price, amount.
- `OrderResponse`: accepted, rejected, filled, partially filled, or failed.
- `AuditRecord`: append-only snapshot of the full decision path.

## Key Design Decisions

1. Rust workspace first.
   Rust is the implementation language. A workspace keeps each module isolated
   while still allowing shared types and tests.

2. Traits at external boundaries.
   LLM providers, Search API, Polymarket market discovery, exchange order
   placement, account state, and audit storage should all sit behind explicit
   traits.

3. No hidden trading side effects.
   Only the trade engine can submit orders, and only after a risk-approved
   request is passed to it.

4. Conservative default.
   Missing evidence, ambiguous market mapping, failed source status, low
   confidence, stale prices, or failed risk checks must resolve to no trade.

5. Prompt templates are external assets.
   Prompts live in `prompts/`, have names and versions, and are always included
   in audit records.

6. Search evidence is not persistent market data.
   Search API results are evidence snapshots. If later trend analysis or
   backtesting needs history, this project must explicitly store collected
   results with `collected_at`.

7. Market discovery is separate from reasoning.
   Reasoning determines whether a market is mispriced. Market discovery only
   identifies candidate markets and token IDs.

8. Risk is a hard gate.
   Risk checks are not advisory. A rejected risk result prevents order
   execution.

9. Audit is append-only.
   Trading decisions must be reconstructable even when the final action is no
   trade.

10. Implementation remains blocked until approved.
    This repository is currently in docs-first mode. Code generation starts only
    after explicit Step 4 approval.

## MVP Scope

Included in the first implementation phase after approval:

- Single LLM provider through a replaceable trait.
- Single external Search Intelligence API provider.
- Single Polymarket account.
- Market order support first, with limit order support designed but optional.
- Basic risk controls.
- Append-only audit logs.
- API server entry point.

Excluded from MVP:

- Multi-agent system.
- Reinforcement learning.
- Strategy auto-optimization.
- Multi-account execution.
- Multi-exchange execution.
- Backtesting engine.
- Model training.
- Vector database.
- Search crawler implementation.

## Risk Boundaries

The system trades real prediction-market positions. Treat these conditions as
hard stops:

- No matching active market.
- Multiple plausible markets without a clear top candidate.
- Missing outcome token IDs.
- Market closed, paused, resolved, or illiquid.
- Search API source failures that remove critical evidence.
- LLM output fails schema validation.
- Probability edge is below configured threshold.
- Confidence is below configured threshold.
- Order size exceeds configured exposure limits.
- Daily loss limit is reached.
- Audit logging is unavailable.

## Entry Points

Planned entry points after implementation approval:

- Main application entry: `apps/api-server`.
- Configuration entry: `configs/*.toml`.
- Prompt entry: `prompts/*.txt`.
- Full workflow entry: `crates/app-orchestrator`.
- External Search API boundary: `crates/search-client`.
- Polymarket execution boundary: `crates/trade-engine`.

## AI Maintainability Rules

- A future AI should be able to understand each crate by reading that crate plus
  `shared-types`.
- Do not scatter one workflow across unrelated crates.
- Avoid generic utility modules unless the utility has a narrow purpose.
- Prefer explicit structs and enums over loosely typed maps.
- Keep validation near the boundary where invalid data enters the system.
- Keep external API response shapes separate from internal domain types.
