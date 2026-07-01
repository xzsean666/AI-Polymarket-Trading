# External Integration Docs

This file records the latest known documentation addresses for external systems
that this project depends on. Future AI sessions should check this file before
editing integration code or prompts.

Last reviewed: 2026-07-01.

## Search Intelligence Platform

- Purpose: External search API used by this trading agent.
- Current local docs:
  `/home/sean/git/Search-Intelligence-Platform/docs/MVP_API_USAGE.md`
- Current SSR base URL from local docs: `http://ssr:10000`
- Health endpoint: `GET /health`
- Search endpoint: `POST /search`
- Important response fields: `results[]`, `source`, `title`, `url`, `content`,
  `author`, `published_at`, `score`, `sources`, `meta`.
- Integration note: API results contain analyzable `content`, but content may be
  snippets rather than full article text. The caller must store `collected_at`
  if later analysis needs time-series history.

## Polymarket

- Purpose: Market discovery, prices, token identifiers, and order execution.
- Main developer docs: `https://docs.polymarket.com/`
- CLOB API docs: `https://docs.polymarket.com/developers/CLOB/introduction`
- Gamma Markets API docs:
  `https://docs.polymarket.com/developers/gamma-markets-api/overview`
- Integration note: keep market discovery, price reading, risk checks, and order
  placement as separate modules. Do not let LLM reasoning submit exchange
  orders directly.

## LLM Provider

- Purpose: Keyword extraction, search-query generation, evidence analysis, and
  trade-decision proposal.
- Provider-specific docs are intentionally not fixed yet.
- If OpenAI is selected, start from: `https://platform.openai.com/docs`
- Integration note: all LLM providers must sit behind `llm-core` traits, and
  raw prompt/response payloads must be persisted in audit records.

## Documentation Maintenance Rule

When adding a new external dependency:

1. Add its docs URL here before implementation.
2. Describe which module owns the integration.
3. Document expected request and response shapes.
4. Document failure behavior and retry expectations.
5. Update `docs/ARCHITECTURE.md` if the dependency changes module boundaries.
