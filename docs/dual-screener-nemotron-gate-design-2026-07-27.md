# Screener-Chain Design: Configurable Pre-Screener(s) → Base Screener → Judge

- Date: 2026-07-27
- Proposal (user, evolved across discussion): add `nvidia/nemotron-3-ultra-550b-a55b`
  as an additional screener that runs before the existing screener
  (`gpt-5.6-luna`). Both must independently recommend the **same** trade
  direction (`buy_yes`/`buy_no`) before the market proceeds to the
  escalation/judge stage. If the new screener errors or fails to parse,
  **skip the market immediately** — no fallback, no retry-with-degraded-
  behavior, no falling through to "just ask luna alone."
- **Final requirement (this doc)**: make this **config-driven and
  arbitrary-length** — the user wants to be able to run a single screener
  (today's behavior, unchanged) *or* chain any number of screeners in
  series, purely by editing config, with no code change required to go from
  1 to N stages.

## Context established during evaluation (see prior discussion, not repeated in full)

- Nemotron agreed with luna's actual historical trade direction in only
  11/65 (17%) of replayed real trade entries — a strict agreement gate will
  substantially cut how many markets clear this stage.
- Nemotron's free NVIDIA endpoint hit 503 rate-limit errors and outright
  timeouts under modest concurrency in testing (~24% failure rate in one
  batch) — this is a real, not hypothetical, fail-closed exposure.
- Latency (25-112s/call, spikes to 250-380s under contention) was raised as
  a concern; **user confirmed this is a non-issue** — Polymarket is not a
  latency-sensitive market for this bot's strategy, and the scanner already
  works from random-sampled 4-minute cycles (see below), not first-mover
  urgency. Sequential chaining (accept the added latency to save a luna
  call when an earlier stage already rejects) is the intended design, not
  an oversight.
- The scanner's actual market-selection mechanism
  (`configs/production.sean.test.toml:324-379`,
  `crates/app-orchestrator/src/lib.rs:663-741`) pulls a liquidity/time/
  category-filtered universe (up to 500 markets, restricted to specific
  Gamma tag IDs), then **randomly samples 8 per 4-minute cycle** (movers
  biased first, Fisher-Yates shuffle fills the rest). A market skipped this
  cycle by the screener chain is very likely to be resampled in a later
  cycle, as long as it stays inside the close-time window — so a stricter
  gate mostly means "traded less often," not "this specific opportunity is
  gone forever."

---

## 1. Design: a generic, ordered screener chain

Replace the "screener 1 / screener 2" framing with a **list**. The
existing `[llm]` section stays exactly as it is today and remains the
**base screener** — last in the chain, and the only stage whose probability
feeds the existing tuned edge-gate math (`app-orchestrator/src/lib.rs:2103-2120`).
A new, optional, ordered list runs *before* it:

```toml
[llm]
provider = "openai"
model = "gpt-5.6-luna"
api_key_env = "OPENAI_GPT_API_KEY"
base_url = "https://ai.yxkl.cloud/v1/responses"
# ...unchanged from today...

# NEW — optional, any length (0, 1, or many). Executed in array order.
# Empty/absent = today's exact single-screener behavior, zero overhead.
[[llm.pre_screeners]]
provider = "nvidia"
model = "nvidia/nemotron-3-ultra-550b-a55b"
api_key_env = "NVIDIA_API_KEY"
base_url = "https://integrate.api.nvidia.com/v1/chat/completions"
web_search = false
# no `fallback` field honored here — fail-closed by design, see §5

# Optional second pre-screener stage, same shape, runs after the first:
# [[llm.pre_screeners]]
# provider = "..."
# ...
```

Semantics: each `pre_screeners` entry runs in array order. Every stage must
independently return `buy_yes` or `buy_no`, and **every stage's action must
match the previous stage's action** (the first pre-screener sets the
candidate direction; each subsequent stage, including the final base
screener, must confirm it). The first `Err`, parse failure, `no_trade`/
`needs_review` action, or direction mismatch **anywhere in the chain**
aborts the market immediately — no later stage runs, including the base
screener and judge.

- 0 entries → identical to today, no behavior change, no extra calls.
- 1 entry → the originally-discussed Nemotron-then-luna design.
- N entries → an N+1-stage unanimous chain (N pre-screeners + the base
  screener), still purely a config change.

## 2. New wire shape needed: NVIDIA / classic Chat Completions

`OpenAiResponsesProvider` (`llm-core/src/lib.rs:480-501`) implements the
`LlmProvider` trait (`llm-core/src/lib.rs:39-54`) against the OpenAI
**Responses** API shape (`{model, input: <prompt text>}`, parsed from
`output[].content[]`). NVIDIA's endpoint uses the **classic** Chat
Completions shape instead:

```
request:  {"model": ..., "messages": [{"role":"user","content": <prompt text>}], ...}
response: choices[0].message.content              (final answer)
          choices[0].message.reasoning_content     (chain-of-thought, optional)
```

This needs a new struct, e.g. `ChatCompletionsProvider`, implementing
`LlmProvider` — reusing what already exists rather than writing a new
transport stack:

- `extract_response_text` (`llm-core/src/lib.rs:780-825`) already parses
  `choices[0].message.content` (lines 785-794, unit-tested at `:855-871`) —
  no changes needed.
- `post_json_with_retries` (`llm-core/src/lib.rs:351-423`) is
  transport-agnostic (takes a `RequestBuilder` closure) — reused as-is.
- Net-new: a `chat_completions_payload(model, prompt, reasoning_effort,
  web_search) -> Value` function (analogous to `openai_responses_payload`
  at `:295-330`) building `{model, messages, chat_template_kwargs:
  {enable_thinking: true}, reasoning_budget}`, and a `LlmProvider` impl
  analogous to `OpenAiResponsesProvider`'s (`:480-501`).

Since NVIDIA's endpoint has no hosted `web_search` tool (confirmed live —
it 400s on `tools:[{"type":"web_search"}]`), `ChatCompletionsProvider`
should simply not add tools at all; every `pre_screeners` entry is
necessarily non-web_search (matches the base screener's own current
`web_search=false` shape anyway).

This same `ChatCompletionsProvider` also covers **any future OpenAI-Chat-
Completions-shaped model** (DeepSeek via NVIDIA, or any other vendor on the
same wire shape) — it's not Nemotron-specific, just shape-specific. A model
using the Responses shape instead reuses the existing `OpenAiResponsesProvider`.

`ReasoningEngine` (`reasoning-engine/src/lib.rs:20-22, 57`) needs **no
changes** — it only holds `Arc<dyn LlmProvider>` and renders the same
`analyze_search_evidence` template regardless of which provider is behind it.

## 3. Config schema

`LlmConfig` (`shared-types/src/config.rs:23-41`) gains one field:

```rust
pub struct LlmConfig {
    // ...existing fields unchanged: provider, model, reasoning_effort,
    // api_key_env, base_url, fallback, escalation...
    #[serde(default)]
    pub pre_screeners: Vec<LlmBackendConfig>,   // NEW — empty = today's behavior
}
```

`LlmBackendConfig` (`:60-80`) is reused verbatim (`provider`, `model`,
`reasoning_effort`, `api_key_env`, `base_url`, `web_search`, `fallback`).
Each `pre_screeners[i].fallback` is parsed but **must be ignored** when
constructing the stage (see §5) — ignoring rather than rejecting keeps the
struct shared/simple instead of forking a parallel no-fallback config type.

`provider` stays a plain `String`, routed by the `match` in
`build_pooled_backend` (`app-orchestrator/src/lib.rs:3168-3210`, currently
`"heuristic"`/`"openai"`/`"anthropic"|"claudecode"|"claude"`, erroring on
anything else at `:3208`). Add a `"nvidia"` (or more generically
`"chat_completions"`, since the shape isn't NVIDIA-specific — naming choice
for you) arm constructing `ChatCompletionsProvider`, plus a
`DEFAULT_NVIDIA_BASE_URL` constant alongside the existing
`DEFAULT_OPENAI_BASE_URL`/`DEFAULT_ANTHROPIC_BASE_URL` (`:3120-3121`).

## 4. Orchestrator wiring

New field: `pre_screener_engines: Vec<ReasoningEngine>` on the orchestrator
struct, built from `config.llm.pre_screeners` in array order — each one a
**bare single provider, never wrapped in `LlmProviderPool`**
(`llm-core/src/lib.rs:716-742` tries every backend in a pool and only
errors if *all* fail — the opposite of fail-closed; see §5). Build them the
same way `escalation_engine` is built (`app-orchestrator/src/lib.rs:230-293`)
but iterate the `Vec` instead of a single `Option`.

Scan-loop change, right before the existing base-screener call at
`app-orchestrator/src/lib.rs:2075-2079`:

```rust
let mut chain_action: Option<TradeAction> = None;
for (stage_index, engine) in self.pre_screener_engines.iter().enumerate() {
    match engine.analyze_evidence(&question, selected_market.as_ref(), &evidence).await {
        Err(e) => {
            tracing::warn!(stage = stage_index, error = %e,
                "pre-screener failed; skipping market (fail-closed)");
            continue 'market_loop; // skip this market entirely, no fallback
        }
        Ok((decision, ..)) => {
            if !matches!(decision.action, TradeAction::BuyYes | TradeAction::BuyNo) {
                tracing::info!(stage = stage_index, action = ?decision.action,
                    "pre-screener declined to trade; skipping market");
                continue 'market_loop;
            }
            if let Some(prev_action) = chain_action {
                if prev_action != decision.action {
                    tracing::info!(stage = stage_index, prev = ?prev_action, this = ?decision.action,
                        "pre-screener chain direction disagreement; skipping market");
                    continue 'market_loop;
                }
            }
            chain_action = Some(decision.action);
        }
    }
}

// existing base-screener call, completely unchanged:
let (primary_decision, ..) = self.reasoning_engine.analyze_evidence(...).await?;

// NEW — final chain-agreement check, only matters if pre_screeners is non-empty:
if let Some(chain_action) = chain_action {
    if chain_action != primary_decision.action {
        tracing::info!(chain_action = ?chain_action, base_action = ?primary_decision.action,
            "pre-screener chain vs base screener disagreement; skipping market");
        continue 'market_loop;
    }
}

// existing edge-gate / escalation logic (:2103-2196) runs completely
// unchanged, still keyed off primary_decision (base screener)'s
// probability — pre-screeners are a directional gate only, they never
// feed the edge/threshold arithmetic that's already tuned around the base
// screener's calibration.
```

With `pre_screeners` empty, the `for` loop body never executes,
`chain_action` stays `None`, and the final check is skipped — byte-for-byte
today's behavior, confirming the "0 entries = no change" property.

## 5. Fail-closed semantics (unchanged from earlier discussion, now generalized to every stage)

Two existing mechanisms must **not** apply to any `pre_screeners` stage:

- `[[llm.fallback]]` → `LlmProviderPool` (`llm-core/src/lib.rs:716-742`)
  tries every backend, only fails if *all* fail. Every `pre_screeners[i]`
  must be built as a bare provider outside this pool machinery, regardless
  of whether its config struct happens to carry a `fallback` field.
- `post_json_with_retries` (`llm-core/src/lib.rs:351-423`,
  `OPENAI_MAX_ATTEMPTS = 3`) — a low-level **transport** retry (5xx/429/
  timeout), orthogonal to "fallback." Fine to leave in place: it still
  surfaces as a single `Err` if all 3 attempts fail, which the loop above
  already treats as "skip the market."

Any `Err`, parse failure, or non-`buy_yes`/`buy_no` action at **any** stage
→ skip the market, full stop — no later stage runs (including the base
screener and judge). Recommend recording the skip reason on the audit
record (extend `AuditRecord` with the existing generic `Vec<PromptRecord>`/
`Vec<Value>` fields — just push each stage's prompt/output as it runs, plus
a `final_status`/reason string) rather than dropping it silently, purely
for the observability reasons in §7.

## 6. Testing

- Unit tests for `ChatCompletionsProvider`, analogous to existing
  `OpenAiResponsesProvider` tests in `llm-core/src/lib.rs` (payload shape,
  response parsing, error surfacing, and specifically: no `tools` field
  ever added, since NVIDIA's endpoint 400s on the hosted `web_search` tool).
- A unit test for the chain-loop control flow itself with 0/1/3 fake
  `pre_screeners` (mocked `LlmProvider`) covering: empty chain no-op,
  single-stage pass/fail/disagree, multi-stage where an early stage fails
  (later stages must not be called — assert on a call counter).
- A `#[ignore]`d live integration test analogous to
  `crates/reasoning-engine/tests/live_completed_market_judgment.rs`, running
  the same fixtures through a configured 1-pre-screener chain to confirm
  agreement/disagreement/skip behavior end-to-end against the real NVIDIA
  endpoint.

## 7. Observability

Given the `ai.yxkl.cloud` outage that happened earlier the same day this
was designed (entire pipeline silently down for hours before being
noticed), add distinct, greppable log lines / metrics per skip reason so an
operator can tell "a pre-screener gateway is down" apart from "the chain
just keeps disagreeing" apart from "no markets cleared the edge bar":

- `pre_screener_unavailable{stage=N}` (Err, all retries exhausted)
- `pre_screener_no_trade{stage=N}` (that stage itself said no_trade/needs_review)
- `pre_screener_chain_disagreement{stage=N}` (direction mismatch vs previous stage)
- `pre_screener_vs_base_disagreement` (chain agreed, base screener didn't)
- existing escalation skip reasons, unchanged

A simple ratio alert (e.g. "`pre_screener_unavailable` rate over the last N
cycles > 20%") would have caught both today's `ai.yxkl.cloud` DNS outage and
the NVIDIA 503/timeout behavior observed in this session's testing, for
whichever gateway is behind a given stage.

## 8. Decisions (confirmed 2026-07-27)

1. **Provider string name**: `"chat_completions"` (shape-generic — this
   provider struct is reused for any vendor on the classic Chat Completions
   wire shape, not just NVIDIA/Nemotron; switching vendors later is a
   config-only change).
2. **Audit visibility on skip**: record it. Every `pre_screeners` skip
   (unavailable / no_trade / disagreement) writes an audit record with the
   specific reason, so an outage or a disagreement pattern is visible in
   the audit trail immediately rather than only in debug logs — directly
   motivated by the `ai.yxkl.cloud` outage going unnoticed for hours earlier
   the same day.
3. **"Agree" definition**: exact action match only (`buy_yes==buy_yes` /
   `buy_no==buy_no`); no soft-pass for `needs_review`.
4. **Sequential, not concurrent**: latency is confirmed a non-issue given
   the scanner's 4-minute random-resampling cadence, so the chain runs
   strictly in order as designed in §4 — no concurrent-execution variant.
