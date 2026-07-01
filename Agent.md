# AI Polymarket Trading Agent Instructions

This repository is a Rust-based AI Polymarket trading agent. The primary goal is
to let future AI sessions understand, extend, and verify the system with limited
context. Optimize for explicit architecture, small modules, and durable docs.

## Current Development Protocol

Follow these steps in order:

1. Architecture design.
2. Documentation.
3. Context handoff.
4. Implementation only after explicit user approval.

Before starting any step, state the step and what it will produce. Do not write
implementation code during steps 1-3.

After each major step, run:

```bash
git add .
git commit -m "feat: <describe current step>"
```

Do not push unless the user explicitly asks.

## Repository Contract

- Root `Agent.md` contains operating rules for future AI agents.
- All supporting project docs live under `docs/`.
- External integration documentation is tracked in `docs/EXTERNAL_DOCS.md`.
- Rust workspace source will live under `crates/` and `apps/` only after
  implementation is approved.
- Shared data contracts belong in `crates/shared-types`.
- External systems must be accessed through explicit traits or client modules.
- Trading actions must always pass risk checks and must always write audit logs.

## Architecture Priorities

- Split modules by what an AI can understand in isolation.
- Keep module inputs, outputs, and dependencies visible.
- Prefer composition over inheritance-like patterns.
- Avoid global mutable state and hidden configuration.
- Keep strategy reasoning separate from exchange adapters.
- Keep research/search evidence separate from live order execution.
- Default to no trade when evidence, market mapping, or risk status is unclear.

## Documentation Map

- `docs/ARCHITECTURE.md`: overall architecture, module responsibilities, data
  flow, and design decisions.
- `docs/EXTERNAL_DOCS.md`: latest known documentation addresses for integrated
  external projects and services.
- `docs/SPEC.md`: system specification. Created in Step 2.
- `docs/BUILD.md`: build and usage instructions. Created in Step 2.
- `docs/nextsession.md`: context handoff for the next AI session. Created in
  Step 3.

## Implementation Guardrails

Implementation is not allowed until the user explicitly approves Step 4.

When implementation begins:

- Build a Rust workspace with clear crates.
- Add tests with each business rule and adapter contract.
- Use typed configuration with validation.
- Keep prompt templates in `prompts/`.
- Treat every order placement as irreversible unless proven otherwise by the
  exchange API.
- Record prompts, search payloads, LLM decisions, market data, risk decisions,
  and order responses in append-only audit records.
