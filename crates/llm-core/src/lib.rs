use anyhow::{anyhow, bail, Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};
use shared_types::{
    EvidenceItem, MarketCandidate, PromptRecord, SearchQueryPlan, SearchResult, TradeAction,
    TradeDecision,
};
use std::sync::Arc;
use std::time::Duration;

const OPENAI_MAX_ATTEMPTS: usize = 3;
// The primary is an OpenAI-protocol *reasoning* model. We deliberately want it to
// serve as many calls as possible (it is the preferred/cheaper backend) WITHOUT
// degrading answer quality — so we do not lower reasoning effort; we give it time.
// Full-reasoning on the large analyze-evidence prompt has been measured at ~55s+
// and varies with gateway load, so 150s lets it complete rather than fail over to
// the backup. Timeouts are not retried (see below), so a genuinely hung gateway
// costs one 150s wait, not three, before the pool tries the next backend.
const OPENAI_TIMEOUT_SECONDS: u64 = 150;
const ANTHROPIC_MAX_ATTEMPTS: usize = 3;
const ANTHROPIC_TIMEOUT_SECONDS: u64 = 60;
/// Anthropic Messages API version header. Pinned; bump deliberately.
const ANTHROPIC_VERSION: &str = "2023-06-01";
/// Output-token ceiling for a JSON decision. Generous for our schemas while
/// keeping non-streaming requests comfortably under the HTTP timeout.
const ANTHROPIC_MAX_TOKENS: u64 = 16_000;
/// Upper bound on an LLM HTTP response body. Generous for a JSON decision, but
/// prevents a hostile or malfunctioning proxy from streaming an unbounded body
/// and exhausting memory.
const MAX_LLM_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct LlmOutput<T> {
    pub parsed: T,
    pub raw: Value,
}

#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn build_search_plan(
        &self,
        prompt: &PromptRecord,
        question: &str,
    ) -> Result<LlmOutput<SearchQueryPlan>>;

    async fn analyze_evidence(
        &self,
        prompt: &PromptRecord,
        question: &str,
        market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
    ) -> Result<LlmOutput<TradeDecision>>;
}

#[derive(Clone, Debug, Default)]
pub struct HeuristicLlmProvider;

#[async_trait]
impl LlmProvider for HeuristicLlmProvider {
    async fn build_search_plan(
        &self,
        prompt: &PromptRecord,
        question: &str,
    ) -> Result<LlmOutput<SearchQueryPlan>> {
        tracing::debug!(
            provider = "heuristic",
            prompt_name = %prompt.name,
            question_len = question.len(),
            "building heuristic search plan"
        );
        let keywords = extract_keywords(question);
        let joined = keywords.join(" ");
        let mut search_queries = vec![question.trim().to_string()];

        if !joined.is_empty() {
            search_queries.push(format!("{joined} latest news"));
            search_queries.push(format!("{joined} official announcement"));
            search_queries.push(format!("{joined} prediction market"));
        }

        search_queries.sort();
        search_queries.dedup();

        let parsed = SearchQueryPlan {
            keywords,
            search_queries,
        };
        let raw = json!({
            "provider": "heuristic",
            "prompt": prompt,
            "parsed": parsed,
        });

        Ok(LlmOutput { parsed, raw })
    }

    async fn analyze_evidence(
        &self,
        prompt: &PromptRecord,
        question: &str,
        market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
    ) -> Result<LlmOutput<TradeDecision>> {
        tracing::debug!(
            provider = "heuristic",
            prompt_name = %prompt.name,
            question_len = question.len(),
            selected_market_id = market.map(|candidate| candidate.market_id.as_str()).unwrap_or("none"),
            evidence_count = evidence.len(),
            "building heuristic trade decision"
        );
        let market_probability = market.and_then(|candidate| candidate.yes_price);
        let evidence_text = evidence
            .iter()
            .map(|item| format!("{} {}", item.title, item.content))
            .collect::<Vec<_>>()
            .join("\n")
            .to_lowercase();
        let positive_score = count_terms(
            &evidence_text,
            &[
                "confirmed",
                "official",
                "released",
                "launch",
                "announced",
                "approved",
            ],
        );
        let negative_score = count_terms(
            &evidence_text,
            &[
                "denied",
                "delay",
                "delayed",
                "unlikely",
                "cancelled",
                "rumor",
                "unclear",
            ],
        );

        let probability = (0.5 + (positive_score as f64 * 0.04) - (negative_score as f64 * 0.04))
            .clamp(0.05, 0.95);
        let confidence = if evidence.len() >= 8 { 0.55 } else { 0.35 };
        let edge = market_probability.map(|market_price| probability - market_price);
        let action = match edge {
            Some(value) if value >= 0.15 && confidence >= 0.80 => TradeAction::BuyYes,
            Some(value) if value <= -0.15 && confidence >= 0.80 => TradeAction::BuyNo,
            Some(_) => TradeAction::NoTrade,
            None => TradeAction::NeedsReview,
        };

        let supporting_evidence = evidence_items(evidence.iter().take(3));
        let opposing_evidence = evidence_items(evidence.iter().skip(3).take(3));
        let parsed = TradeDecision {
            action,
            probability,
            market_probability,
            edge,
            confidence,
            reasoning: format!(
                "Heuristic analysis for '{question}' used {} evidence items. Confidence is intentionally conservative; live trading requires a stronger LLM-backed assessment.",
                evidence.len()
            ),
            supporting_evidence,
            opposing_evidence,
        };
        let raw = json!({
            "provider": "heuristic",
            "prompt": prompt,
            "parsed": parsed,
        });

        Ok(LlmOutput { parsed, raw })
    }
}

#[derive(Clone)]
pub struct OpenAiResponsesProvider {
    client: Client,
    base_url: String,
    model: String,
    reasoning_effort: Option<String>,
    api_key: String,
    /// When true, attach the server-executed `web_search` tool so the model
    /// gathers live evidence itself (Responses API hosted tool).
    web_search: bool,
}

impl OpenAiResponsesProvider {
    pub fn new(
        base_url: impl Into<String>,
        model: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(OPENAI_TIMEOUT_SECONDS))
            // LLM traffic goes through a directly-reachable gateway and must never
            // be routed through a proxy configured for Polymarket API traffic.
            .no_proxy()
            .build()
            .expect("failed to build OpenAI-compatible HTTP client");
        Self {
            client,
            base_url: base_url.into(),
            model: model.into(),
            reasoning_effort: None,
            api_key: api_key.into(),
            web_search: false,
        }
    }

    pub fn with_reasoning_effort(mut self, reasoning_effort: Option<String>) -> Self {
        self.reasoning_effort = normalize_reasoning_effort(reasoning_effort);
        self
    }

    pub fn with_web_search(mut self, web_search: bool) -> Self {
        self.web_search = web_search;
        self
    }

    async fn complete_json<T>(&self, prompt: &PromptRecord) -> Result<LlmOutput<T>>
    where
        T: serde::de::DeserializeOwned,
    {
        tracing::debug!(
            provider = "openai",
            base_url = %self.base_url,
            model = %self.model,
            reasoning_effort = self.reasoning_effort.as_deref().unwrap_or("none"),
            prompt_name = %prompt.name,
            prompt_len = prompt.rendered_text.len(),
            "calling OpenAI-compatible Responses endpoint"
        );
        let payload = openai_responses_payload(
            &self.model,
            &prompt.rendered_text,
            self.reasoning_effort.as_deref(),
            self.web_search,
        );
        let response =
            post_json_with_retries("openai", &self.base_url, OPENAI_MAX_ATTEMPTS, || {
                self.client
                    .post(&self.base_url)
                    .bearer_auth(&self.api_key)
                    .json(&payload)
            })
            .await?;

        if self.web_search && !response_used_web_search(&response) {
            let actual_model = response
                .get("model")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            return Err(anyhow!(
                "OpenAI response did not execute required web_search (requested model {}, actual model {})",
                self.model,
                actual_model
            ));
        }

        // No retry on an empty/degenerate completion (user rule 2026-07-11): if the
        // model returns no output text, treat it as a failed analysis and skip the
        // market — the caller (scanner) moves on to the next one.
        let text = extract_response_text(&response)
            .filter(|candidate| !candidate.trim().is_empty())
            .ok_or_else(|| anyhow!("OpenAI response did not include output text"))?;
        let json_text = extract_json_object(&text).unwrap_or(text.as_str());
        let parsed = serde_json::from_str(json_text).context("failed to parse LLM JSON output")?;
        tracing::debug!(
            provider = "openai",
            model = %self.model,
            reasoning_effort = self.reasoning_effort.as_deref().unwrap_or("none"),
            output_text_len = text.len(),
            json_text_len = json_text.len(),
            "OpenAI-compatible Responses output parsed"
        );

        Ok(LlmOutput {
            parsed,
            raw: response,
        })
    }
}

fn normalize_reasoning_effort(reasoning_effort: Option<String>) -> Option<String> {
    reasoning_effort
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn openai_responses_payload(
    model: &str,
    input: &str,
    reasoning_effort: Option<&str>,
    web_search: bool,
) -> Value {
    let mut payload = json!({
        "model": model,
        "input": input,
    });

    if let Some(payload_object) = payload.as_object_mut() {
        if let Some(reasoning_effort) = reasoning_effort
            .map(str::trim)
            .filter(|reasoning_effort| !reasoning_effort.is_empty())
        {
            payload_object.insert(
                "reasoning".to_string(),
                json!({ "effort": reasoning_effort }),
            );
        }
        if web_search {
            // Server-executed hosted tool: the gateway performs the searches and
            // returns the final grounded message; no client-side tool loop needed.
            payload_object.insert("tools".to_string(), json!([{ "type": "web_search" }]));
            // tool_choice=required is ESSENTIAL: with the default ("auto") these
            // gateway models decline to search and answer "I can't access live web"
            // (num_requests=0), so the web_search premium is wasted. Forcing the
            // tool makes them actually run a live search before answering, and they
            // still return the required JSON afterwards (verified 2026-07-12).
            payload_object.insert("tool_choice".to_string(), json!("required"));
        }
    }

    payload
}

fn response_used_web_search(response: &Value) -> bool {
    response
        .pointer("/tool_usage/web_search/num_requests")
        .and_then(Value::as_u64)
        .is_some_and(|count| count > 0)
        || response
            .get("output")
            .and_then(Value::as_array)
            .is_some_and(|items| {
                items
                    .iter()
                    .any(|item| item.get("type").and_then(Value::as_str) == Some("web_search_call"))
            })
}

/// Send a JSON request with bounded retries and decode the response body into a
/// [`Value`]. `make_request` builds a fresh request (auth headers + payload) on
/// each attempt so provider-specific auth stays with the caller while the retry
/// policy — transient network errors, HTTP 5xx, and 429 — lives here.
async fn post_json_with_retries<F>(
    provider: &str,
    url: &str,
    max_attempts: usize,
    make_request: F,
) -> Result<Value>
where
    F: Fn() -> reqwest::RequestBuilder,
{
    for attempt in 1..=max_attempts {
        let response = match make_request().send().await {
            Ok(response) => response,
            // Do not retry timeouts: a call that already waited the full timeout
            // is unlikely to succeed on an immediate retry, and retrying would
            // multiply the delay before the failover pool tries the next backend.
            // Fail over fast instead. Other transient send errors still retry.
            Err(error) if attempt < max_attempts && !error.is_timeout() => {
                tracing::warn!(
                    provider = provider,
                    url = %url,
                    attempt = attempt,
                    max_attempts = max_attempts,
                    error = %error,
                    "LLM request failed; retrying"
                );
                tokio::time::sleep(retry_delay(attempt)).await;
                continue;
            }
            Err(error) => return Err(error).context(format!("failed to call {provider} LLM API")),
        };

        let status = response.status();
        tracing::debug!(
            provider = provider,
            url = %url,
            attempt = attempt,
            status = %status,
            "LLM HTTP response received"
        );

        if (status.is_server_error() || status.as_u16() == 429) && attempt < max_attempts {
            let body_excerpt = response
                .text()
                .await
                .unwrap_or_default()
                .chars()
                .take(300)
                .collect::<String>();
            tracing::warn!(
                provider = provider,
                url = %url,
                attempt = attempt,
                max_attempts = max_attempts,
                status = %status,
                body_excerpt = %body_excerpt,
                "LLM API returned retriable status; retrying"
            );
            tokio::time::sleep(retry_delay(attempt)).await;
            continue;
        }

        let response = response
            .error_for_status()
            .context(format!("{provider} LLM API returned an error status"))?;
        let bytes = read_capped_body(response, MAX_LLM_RESPONSE_BYTES)
            .await
            .context(format!("failed to read {provider} response body"))?;
        return serde_json::from_slice(&bytes)
            .context(format!("failed to decode {provider} response JSON"));
    }

    bail!("{provider} LLM API did not return a response after retries")
}

/// Read a response body into memory, aborting if it exceeds `max_bytes`. Checks
/// the advertised Content-Length first, then enforces the cap while streaming in
/// case the header is absent or lies.
async fn read_capped_body(response: reqwest::Response, max_bytes: usize) -> Result<Vec<u8>> {
    if let Some(len) = response.content_length() {
        if len as usize > max_bytes {
            bail!("response body of {len} bytes exceeds cap of {max_bytes} bytes");
        }
    }
    let mut response = response;
    let mut buffer = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .context("failed to read response body chunk")?
    {
        if buffer.len() + chunk.len() > max_bytes {
            bail!("response body exceeded cap of {max_bytes} bytes");
        }
        buffer.extend_from_slice(&chunk);
    }
    Ok(buffer)
}

/// Clamp a model-produced decision into the invariants the rest of the system
/// assumes: probability/confidence in [0, 1] and a finite edge. Enforcing this
/// at the source means a wild LLM value cannot poison edge math or audit records
/// before the risk layer rejects it.
fn sanitize_trade_decision(decision: &mut TradeDecision) {
    if !decision.probability.is_finite() {
        decision.probability = 0.5;
    }
    decision.probability = decision.probability.clamp(0.0, 1.0);

    if !decision.confidence.is_finite() {
        decision.confidence = 0.0;
    }
    decision.confidence = decision.confidence.clamp(0.0, 1.0);

    if let Some(edge) = decision.edge {
        if !edge.is_finite() {
            decision.edge = None;
        }
    }
    if let Some(market_probability) = decision.market_probability {
        if !market_probability.is_finite() {
            decision.market_probability = None;
        }
    }
}

fn retry_delay(attempt: usize) -> Duration {
    Duration::from_millis(500 * attempt as u64)
}

#[async_trait]
impl LlmProvider for OpenAiResponsesProvider {
    async fn build_search_plan(
        &self,
        prompt: &PromptRecord,
        _question: &str,
    ) -> Result<LlmOutput<SearchQueryPlan>> {
        self.complete_json(prompt).await
    }

    async fn analyze_evidence(
        &self,
        prompt: &PromptRecord,
        _question: &str,
        _market: Option<&MarketCandidate>,
        _evidence: &[SearchResult],
    ) -> Result<LlmOutput<TradeDecision>> {
        let mut output: LlmOutput<TradeDecision> = self.complete_json(prompt).await?;
        sanitize_trade_decision(&mut output.parsed);
        Ok(output)
    }
}

/// Claude backend that talks to the Anthropic Messages API (`/v1/messages`).
/// Mirrors [`OpenAiResponsesProvider`]: it renders the prompt into a single user
/// message and expects a JSON object back, which is extracted from the returned
/// `text` content block(s).
#[derive(Clone)]
pub struct AnthropicMessagesProvider {
    client: Client,
    base_url: String,
    model: String,
    reasoning_effort: Option<String>,
    api_key: String,
}

impl AnthropicMessagesProvider {
    pub fn new(
        base_url: impl Into<String>,
        model: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(ANTHROPIC_TIMEOUT_SECONDS))
            // LLM traffic goes through a directly-reachable gateway and must never
            // be routed through a proxy configured for Polymarket API traffic.
            .no_proxy()
            .build()
            .expect("failed to build Anthropic HTTP client");
        Self {
            client,
            base_url: base_url.into(),
            model: model.into(),
            reasoning_effort: None,
            api_key: api_key.into(),
        }
    }

    pub fn with_reasoning_effort(mut self, reasoning_effort: Option<String>) -> Self {
        self.reasoning_effort = normalize_reasoning_effort(reasoning_effort);
        self
    }

    async fn complete_json<T>(&self, prompt: &PromptRecord) -> Result<LlmOutput<T>>
    where
        T: serde::de::DeserializeOwned,
    {
        tracing::debug!(
            provider = "anthropic",
            base_url = %self.base_url,
            model = %self.model,
            reasoning_effort = self.reasoning_effort.as_deref().unwrap_or("none"),
            prompt_name = %prompt.name,
            prompt_len = prompt.rendered_text.len(),
            "calling Anthropic Messages endpoint"
        );
        let payload = anthropic_messages_payload(
            &self.model,
            &prompt.rendered_text,
            self.reasoning_effort.as_deref(),
        );
        let response =
            post_json_with_retries("anthropic", &self.base_url, ANTHROPIC_MAX_ATTEMPTS, || {
                self.client
                    .post(&self.base_url)
                    .header("x-api-key", &self.api_key)
                    .header("anthropic-version", ANTHROPIC_VERSION)
                    .json(&payload)
            })
            .await?;

        let text = extract_anthropic_text(&response)
            .ok_or_else(|| anyhow!("Anthropic response did not include output text"))?;
        let json_text = extract_json_object(&text).unwrap_or(text.as_str());
        let parsed = serde_json::from_str(json_text).context("failed to parse LLM JSON output")?;
        tracing::debug!(
            provider = "anthropic",
            model = %self.model,
            reasoning_effort = self.reasoning_effort.as_deref().unwrap_or("none"),
            output_text_len = text.len(),
            json_text_len = json_text.len(),
            "Anthropic Messages output parsed"
        );

        Ok(LlmOutput {
            parsed,
            raw: response,
        })
    }
}

fn anthropic_messages_payload(model: &str, input: &str, reasoning_effort: Option<&str>) -> Value {
    let mut payload = json!({
        "model": model,
        "max_tokens": ANTHROPIC_MAX_TOKENS,
        "messages": [{ "role": "user", "content": input }],
    });

    // Claude models reject `budget_tokens`; depth is controlled by adaptive
    // thinking plus the GA `effort` control (no beta header required).
    if let Some(effort) = reasoning_effort
        .map(str::trim)
        .filter(|effort| !effort.is_empty())
    {
        if let Some(payload_object) = payload.as_object_mut() {
            payload_object.insert("thinking".to_string(), json!({ "type": "adaptive" }));
            payload_object.insert("output_config".to_string(), json!({ "effort": effort }));
        }
    }

    payload
}

/// Collect the text from an Anthropic Messages response, concatenating every
/// `text` content block and skipping `thinking` blocks (which carry empty text
/// under the default omitted display).
fn extract_anthropic_text(response: &Value) -> Option<String> {
    let content = response.get("content")?.as_array()?;
    let mut pieces = Vec::new();

    for block in content {
        if block.get("type").and_then(Value::as_str) != Some("text") {
            continue;
        }
        if let Some(text) = block.get("text").and_then(Value::as_str) {
            pieces.push(text.to_string());
        }
    }

    if pieces.is_empty() {
        None
    } else {
        Some(pieces.join("\n"))
    }
}

#[async_trait]
impl LlmProvider for AnthropicMessagesProvider {
    async fn build_search_plan(
        &self,
        prompt: &PromptRecord,
        _question: &str,
    ) -> Result<LlmOutput<SearchQueryPlan>> {
        self.complete_json(prompt).await
    }

    async fn analyze_evidence(
        &self,
        prompt: &PromptRecord,
        _question: &str,
        _market: Option<&MarketCandidate>,
        _evidence: &[SearchResult],
    ) -> Result<LlmOutput<TradeDecision>> {
        let mut output: LlmOutput<TradeDecision> = self.complete_json(prompt).await?;
        sanitize_trade_decision(&mut output.parsed);
        Ok(output)
    }
}

const CHAT_COMPLETIONS_MAX_ATTEMPTS: usize = 3;
// Nemotron/NVIDIA calls observed 25-112s typically in live testing
// (2026-07-27), spiking to 250-380s under provider-side contention. This
// provider is used as a fail-closed pre-screener gate with no fallback, so a
// premature timeout only costs an avoidably-skipped market — a generous
// timeout is strictly better than a tighter one here. Bumped alongside
// max_tokens below (a larger token budget can take longer to generate on a
// slow day).
const CHAT_COMPLETIONS_TIMEOUT_SECONDS: u64 = 300;
// First production run (2026-07-27, ~25min sample) showed 4/8 pre-screener
// calls failing to parse with "EOF while parsing a list" — the model's JSON
// (supporting_evidence/opposing_evidence arrays) was cut off mid-array.
// Root cause: max_tokens=4096 was shared across BOTH the "thinking"/reasoning
// phase and the final JSON answer, so a verbose reasoning trace could
// consume the whole budget and leave nothing for the answer. Fix: raise
// max_tokens well above reasoning_budget so there's always headroom left for
// the final JSON regardless of how long the model reasons.
const CHAT_COMPLETIONS_MAX_TOKENS: u64 = 12_000;
const CHAT_COMPLETIONS_REASONING_BUDGET: u64 = 4_096;

/// Backend for the classic OpenAI **Chat Completions** wire shape
/// (`{model, messages:[...]}`, response via `choices[0].message.content`) —
/// as opposed to [`OpenAiResponsesProvider`]'s Responses API shape
/// (`{model, input}`, response via `output[]`). Shape-generic, not
/// vendor-specific: any provider serving this classic shape (NVIDIA-hosted
/// models today) can use it by config alone.
#[derive(Clone)]
pub struct ChatCompletionsProvider {
    client: Client,
    base_url: String,
    model: String,
    api_key: String,
}

impl ChatCompletionsProvider {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>, api_key: impl Into<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(CHAT_COMPLETIONS_TIMEOUT_SECONDS))
            // LLM traffic goes through a directly-reachable gateway and must never
            // be routed through a proxy configured for Polymarket API traffic.
            .no_proxy()
            .build()
            .expect("failed to build chat-completions HTTP client");
        Self {
            client,
            base_url: base_url.into(),
            model: model.into(),
            api_key: api_key.into(),
        }
    }

    async fn complete_json<T>(&self, prompt: &PromptRecord) -> Result<LlmOutput<T>>
    where
        T: serde::de::DeserializeOwned,
    {
        tracing::debug!(
            provider = "chat_completions",
            base_url = %self.base_url,
            model = %self.model,
            prompt_name = %prompt.name,
            prompt_len = prompt.rendered_text.len(),
            "calling chat-completions endpoint"
        );
        let payload = chat_completions_payload(&self.model, &prompt.rendered_text);
        let response = post_json_with_retries(
            "chat_completions",
            &self.base_url,
            CHAT_COMPLETIONS_MAX_ATTEMPTS,
            || {
                self.client
                    .post(&self.base_url)
                    .bearer_auth(&self.api_key)
                    .json(&payload)
            },
        )
        .await?;

        // No retry on an empty/degenerate completion, matching the OpenAI
        // Responses provider's rule (user rule 2026-07-11): the caller skips
        // the market rather than looping on a model that returned nothing.
        let text = extract_response_text(&response)
            .filter(|candidate| !candidate.trim().is_empty())
            .ok_or_else(|| anyhow!("chat-completions response did not include output text"))?;
        let json_text = extract_json_object(&text).unwrap_or(text.as_str());
        let parsed = serde_json::from_str(json_text).with_context(|| {
            let finish_reason = chat_completions_finish_reason(&response).unwrap_or("unknown");
            format!(
                "failed to parse LLM JSON output (finish_reason={finish_reason}{})",
                if finish_reason == "length" {
                    " — output was truncated by max_tokens, not a genuine model error"
                } else {
                    ""
                }
            )
        })?;
        tracing::debug!(
            provider = "chat_completions",
            model = %self.model,
            output_text_len = text.len(),
            json_text_len = json_text.len(),
            "chat-completions output parsed"
        );

        Ok(LlmOutput {
            parsed,
            raw: response,
        })
    }
}

/// No `reasoning_effort`/`web_search` parameters: this provider is only ever
/// used as a non-web_search pre-screener stage today (confirmed live the
/// NVIDIA endpoint 400s on `tools:[{"type":"web_search"}]`, so no hosted
/// web_search tool exists to attach). `chat_template_kwargs`/`reasoning_budget`
/// are Nemotron-specific extra fields the gateway accepts and ignores if the
/// underlying model doesn't use them.
fn chat_completions_payload(model: &str, input: &str) -> Value {
    json!({
        "model": model,
        "messages": [{ "role": "user", "content": input }],
        "temperature": 0.3,
        "top_p": 0.95,
        "max_tokens": CHAT_COMPLETIONS_MAX_TOKENS,
        "chat_template_kwargs": { "enable_thinking": true },
        "reasoning_budget": CHAT_COMPLETIONS_REASONING_BUDGET,
    })
}

/// `finish_reason` from the first choice, when present — `"length"` means the
/// model hit `max_tokens` and was cut off mid-generation (the JSON is
/// probably truncated/invalid), as opposed to `"stop"` (finished naturally)
/// or a missing field entirely. Used to make a parse failure immediately
/// diagnosable in logs instead of just "failed to parse LLM JSON output".
fn chat_completions_finish_reason(response: &Value) -> Option<&str> {
    response
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("finish_reason"))
        .and_then(Value::as_str)
}

#[async_trait]
impl LlmProvider for ChatCompletionsProvider {
    async fn build_search_plan(
        &self,
        prompt: &PromptRecord,
        _question: &str,
    ) -> Result<LlmOutput<SearchQueryPlan>> {
        self.complete_json(prompt).await
    }

    async fn analyze_evidence(
        &self,
        prompt: &PromptRecord,
        _question: &str,
        _market: Option<&MarketCandidate>,
        _evidence: &[SearchResult],
    ) -> Result<LlmOutput<TradeDecision>> {
        let mut output: LlmOutput<TradeDecision> = self.complete_json(prompt).await?;
        sanitize_trade_decision(&mut output.parsed);
        Ok(output)
    }
}

/// One entry in an [`LlmProviderPool`]: a human-readable name (used in failover
/// logs) and the backend it wraps.
pub struct PooledBackend {
    pub name: String,
    pub provider: Arc<dyn LlmProvider>,
}

impl PooledBackend {
    pub fn new(name: impl Into<String>, provider: Arc<dyn LlmProvider>) -> Self {
        Self {
            name: name.into(),
            provider,
        }
    }
}

/// An ordered set of LLM backends tried in sequence: the first backend that
/// returns `Ok` wins; any error is logged and the next backend is tried. If
/// every backend fails the last error is returned. Place a never-failing backend
/// (e.g. [`HeuristicLlmProvider`]) last for a guaranteed terminal fallback.
pub struct LlmProviderPool {
    backends: Vec<PooledBackend>,
}

impl LlmProviderPool {
    pub fn new(backends: Vec<PooledBackend>) -> Result<Self> {
        if backends.is_empty() {
            bail!("LLM provider pool requires at least one backend");
        }
        Ok(Self { backends })
    }
}

#[async_trait]
impl LlmProvider for LlmProviderPool {
    async fn build_search_plan(
        &self,
        prompt: &PromptRecord,
        question: &str,
    ) -> Result<LlmOutput<SearchQueryPlan>> {
        let mut last_error = None;
        for backend in &self.backends {
            match backend.provider.build_search_plan(prompt, question).await {
                Ok(output) => return Ok(output),
                Err(error) => {
                    tracing::warn!(
                        backend = %backend.name,
                        error = %format!("{error:#}"),
                        "LLM backend failed building search plan; trying next backend"
                    );
                    last_error = Some(error);
                }
            }
        }
        Err(last_error.unwrap_or_else(|| anyhow!("no LLM backends configured")))
    }

    async fn analyze_evidence(
        &self,
        prompt: &PromptRecord,
        question: &str,
        market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
    ) -> Result<LlmOutput<TradeDecision>> {
        let mut last_error = None;
        for backend in &self.backends {
            match backend
                .provider
                .analyze_evidence(prompt, question, market, evidence)
                .await
            {
                Ok(output) => return Ok(output),
                Err(error) => {
                    tracing::warn!(
                        backend = %backend.name,
                        error = %format!("{error:#}"),
                        "LLM backend failed analyzing evidence; trying next backend"
                    );
                    last_error = Some(error);
                }
            }
        }
        Err(last_error.unwrap_or_else(|| anyhow!("no LLM backends configured")))
    }
}

fn extract_keywords(question: &str) -> Vec<String> {
    let stop_words = [
        "will", "the", "before", "after", "from", "with", "that", "this", "into", "over", "under",
        "what", "when", "where", "which", "would", "could", "should", "there", "their", "about",
        "release", "released",
    ];

    let mut keywords = question
        .split(|character: char| !character.is_alphanumeric())
        .map(str::trim)
        .filter(|word| word.len() >= 3)
        .filter(|word| !stop_words.contains(&word.to_lowercase().as_str()))
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    keywords.sort_by_key(|word| word.to_lowercase());
    keywords.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
    keywords.truncate(8);
    keywords
}

fn count_terms(text: &str, terms: &[&str]) -> usize {
    terms.iter().map(|term| text.matches(term).count()).sum()
}

fn evidence_items<'a>(items: impl Iterator<Item = &'a SearchResult>) -> Vec<EvidenceItem> {
    items
        .map(|item| EvidenceItem {
            source: item.source.clone(),
            title: item.title.clone(),
            url: item.url.clone(),
            summary: item.content.chars().take(240).collect(),
        })
        .collect()
}

fn extract_response_text(response: &Value) -> Option<String> {
    if let Some(output_text) = response.get("output_text").and_then(Value::as_str) {
        return Some(output_text.to_string());
    }

    if let Some(content) = response
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
    {
        return Some(content.to_string());
    }

    if let Some(content) = response
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("text"))
        .and_then(Value::as_str)
    {
        return Some(content.to_string());
    }

    let output = response.get("output")?.as_array()?;
    let mut pieces = Vec::new();

    for item in output {
        let Some(content) = item.get("content").and_then(Value::as_array) else {
            continue;
        };
        for content_item in content {
            if let Some(text) = content_item.get("text").and_then(Value::as_str) {
                pieces.push(text.to_string());
            }
        }
    }

    if pieces.is_empty() {
        None
    } else {
        Some(pieces.join("\n"))
    }
}

fn extract_json_object(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (start <= end).then(|| &text[start..=end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_extraction_keeps_entities() {
        let keywords = extract_keywords("Will OpenAI release GPT-6 before 2027?");

        assert!(keywords.contains(&"OpenAI".to_string()));
        assert!(keywords.contains(&"GPT".to_string()) || keywords.contains(&"GPT6".to_string()));
    }

    #[test]
    fn response_text_supports_output_text_shortcut() {
        let value = json!({"output_text":"{\"ok\":true}"});

        assert_eq!(
            extract_response_text(&value),
            Some("{\"ok\":true}".to_string())
        );
    }

    #[test]
    fn response_text_supports_chat_completion_shape() {
        let value = json!({
            "choices": [
                {
                    "message": {
                        "content": "{\"ok\":true}"
                    }
                }
            ]
        });

        assert_eq!(
            extract_response_text(&value),
            Some("{\"ok\":true}".to_string())
        );
    }

    #[test]
    fn openai_payload_includes_reasoning_effort_when_configured() {
        let payload = openai_responses_payload("gpt-5.5", "return json", Some(" high "), false);

        assert_eq!(payload["model"], "gpt-5.5");
        assert_eq!(payload["input"], "return json");
        assert_eq!(payload["reasoning"]["effort"], "high");
        assert!(payload.get("tools").is_none());
    }

    #[test]
    fn openai_payload_omits_blank_reasoning_effort() {
        let payload = openai_responses_payload("gpt-5.5", "return json", Some("   "), false);

        assert!(payload.get("reasoning").is_none());
    }

    #[test]
    fn openai_payload_adds_web_search_tool_when_enabled() {
        let payload = openai_responses_payload("gpt-5.4", "return json", None, true);

        assert_eq!(payload["tools"][0]["type"], "web_search");
        assert_eq!(payload["tool_choice"], "required");
    }

    #[test]
    fn detects_executed_web_search_from_usage_or_output_call() {
        let usage = json!({
            "tool_usage": { "web_search": { "num_requests": 1 } },
            "output": []
        });
        let output_call = json!({
            "tool_usage": { "web_search": { "num_requests": 0 } },
            "output": [{ "type": "web_search_call" }]
        });
        let stripped = json!({
            "model": "gpt-5.5",
            "tool_usage": { "web_search": { "num_requests": 0 } },
            "output": [{ "type": "message" }]
        });

        assert!(response_used_web_search(&usage));
        assert!(response_used_web_search(&output_call));
        assert!(!response_used_web_search(&stripped));
    }

    #[test]
    fn chat_completions_payload_has_messages_and_no_tools() {
        let payload = chat_completions_payload("nvidia/nemotron-3-ultra-550b-a55b", "return json");

        assert_eq!(payload["model"], "nvidia/nemotron-3-ultra-550b-a55b");
        assert_eq!(payload["messages"][0]["role"], "user");
        assert_eq!(payload["messages"][0]["content"], "return json");
        assert_eq!(payload["chat_template_kwargs"]["enable_thinking"], true);
        // Confirmed live: this endpoint 400s on a web_search tool — never add one.
        assert!(payload.get("tools").is_none());
        assert!(payload.get("tool_choice").is_none());
        // max_tokens must leave real headroom over reasoning_budget so a full
        // "thinking" pass never eats the entire budget and truncates the final
        // JSON answer (root cause of the 2026-07-27 "EOF while parsing a list"
        // production failures).
        assert_eq!(payload["max_tokens"], CHAT_COMPLETIONS_MAX_TOKENS);
        assert_eq!(payload["reasoning_budget"], CHAT_COMPLETIONS_REASONING_BUDGET);
        assert!(CHAT_COMPLETIONS_MAX_TOKENS > CHAT_COMPLETIONS_REASONING_BUDGET * 2);
    }

    #[test]
    fn finish_reason_flags_truncation() {
        let truncated = json!({ "choices": [{ "finish_reason": "length" }] });
        let complete = json!({ "choices": [{ "finish_reason": "stop" }] });
        let missing = json!({ "choices": [] });

        assert_eq!(chat_completions_finish_reason(&truncated), Some("length"));
        assert_eq!(chat_completions_finish_reason(&complete), Some("stop"));
        assert_eq!(chat_completions_finish_reason(&missing), None);
    }

    #[test]
    fn chat_completions_reuses_response_text_shape() {
        // extract_response_text's existing choices[0].message.content branch
        // (response_text_supports_chat_completion_shape above) is exactly the
        // shape ChatCompletionsProvider relies on — no separate parser needed.
        let value = json!({
            "choices": [{ "message": { "content": "{\"action\":\"no_trade\"}" } }]
        });

        assert_eq!(
            extract_response_text(&value),
            Some("{\"action\":\"no_trade\"}".to_string())
        );
    }

    #[test]
    fn anthropic_payload_includes_adaptive_thinking_and_effort() {
        let payload = anthropic_messages_payload("claude-opus-4-8", "return json", Some(" high "));

        assert_eq!(payload["model"], "claude-opus-4-8");
        assert_eq!(payload["max_tokens"], ANTHROPIC_MAX_TOKENS);
        assert_eq!(payload["messages"][0]["role"], "user");
        assert_eq!(payload["messages"][0]["content"], "return json");
        assert_eq!(payload["thinking"]["type"], "adaptive");
        assert_eq!(payload["output_config"]["effort"], "high");
    }

    #[test]
    fn anthropic_payload_omits_thinking_without_effort() {
        let payload = anthropic_messages_payload("claude-opus-4-8", "return json", Some("   "));

        assert!(payload.get("thinking").is_none());
        assert!(payload.get("output_config").is_none());
    }

    #[test]
    fn anthropic_text_reads_text_blocks_and_skips_thinking() {
        let value = json!({
            "content": [
                { "type": "thinking", "thinking": "" },
                { "type": "text", "text": "{\"ok\":true}" }
            ]
        });

        assert_eq!(
            extract_anthropic_text(&value),
            Some("{\"ok\":true}".to_string())
        );
    }

    #[test]
    fn anthropic_text_returns_none_when_no_text_block() {
        let value = json!({ "content": [{ "type": "thinking", "thinking": "" }] });

        assert_eq!(extract_anthropic_text(&value), None);
    }

    #[derive(Default)]
    struct AlwaysFailingProvider;

    #[async_trait]
    impl LlmProvider for AlwaysFailingProvider {
        async fn build_search_plan(
            &self,
            _prompt: &PromptRecord,
            _question: &str,
        ) -> Result<LlmOutput<SearchQueryPlan>> {
            bail!("primary backend is down")
        }

        async fn analyze_evidence(
            &self,
            _prompt: &PromptRecord,
            _question: &str,
            _market: Option<&MarketCandidate>,
            _evidence: &[SearchResult],
        ) -> Result<LlmOutput<TradeDecision>> {
            bail!("primary backend is down")
        }
    }

    #[tokio::test]
    async fn pool_fails_over_to_next_backend() {
        let pool = LlmProviderPool::new(vec![
            PooledBackend::new("failing", Arc::new(AlwaysFailingProvider)),
            PooledBackend::new("heuristic", Arc::new(HeuristicLlmProvider)),
        ])
        .expect("pool should build with backends");

        let prompt = PromptRecord {
            name: "search".to_string(),
            version: "v1".to_string(),
            rendered_text: "Will it rain tomorrow?".to_string(),
        };
        let output = pool
            .build_search_plan(&prompt, "Will it rain tomorrow?")
            .await
            .expect("pool should fall back to the heuristic backend");

        assert_eq!(output.raw["provider"], "heuristic");
    }

    #[test]
    fn pool_rejects_empty_backend_list() {
        assert!(LlmProviderPool::new(Vec::new()).is_err());
    }
}
