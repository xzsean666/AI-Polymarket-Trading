use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};
use shared_types::{
    EvidenceItem, MarketCandidate, PromptRecord, SearchQueryPlan, SearchResult, TradeAction,
    TradeDecision,
};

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
    api_key: String,
}

impl OpenAiResponsesProvider {
    pub fn new(
        base_url: impl Into<String>,
        model: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self {
            client: Client::new(),
            base_url: base_url.into(),
            model: model.into(),
            api_key: api_key.into(),
        }
    }

    async fn complete_json<T>(&self, prompt: &PromptRecord) -> Result<LlmOutput<T>>
    where
        T: serde::de::DeserializeOwned,
    {
        let response: Value = self
            .client
            .post(&self.base_url)
            .bearer_auth(&self.api_key)
            .json(&json!({
                "model": self.model,
                "input": prompt.rendered_text,
            }))
            .send()
            .await
            .context("failed to call OpenAI Responses API")?
            .error_for_status()
            .context("OpenAI Responses API returned an error status")?
            .json()
            .await
            .context("failed to decode OpenAI response JSON")?;

        let text = extract_response_text(&response)
            .ok_or_else(|| anyhow!("OpenAI response did not include output text"))?;
        let json_text = extract_json_object(&text).unwrap_or(text.as_str());
        let parsed = serde_json::from_str(json_text).context("failed to parse LLM JSON output")?;

        Ok(LlmOutput {
            parsed,
            raw: response,
        })
    }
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
        self.complete_json(prompt).await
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
}
