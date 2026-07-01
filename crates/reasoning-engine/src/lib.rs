use anyhow::Result;
use llm_core::LlmProvider;
use prompt_manager::PromptManager;
use serde_json::Value;
use shared_types::{MarketCandidate, PromptRecord, SearchQueryPlan, SearchResult, TradeDecision};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct ReasoningEngine {
    prompt_manager: PromptManager,
    llm_provider: Arc<dyn LlmProvider>,
}

impl ReasoningEngine {
    pub fn new(prompt_manager: PromptManager, llm_provider: Arc<dyn LlmProvider>) -> Self {
        Self {
            prompt_manager,
            llm_provider,
        }
    }

    pub async fn build_search_plan(
        &self,
        question: &str,
    ) -> Result<(SearchQueryPlan, PromptRecord, Value)> {
        let mut variables = BTreeMap::new();
        variables.insert("question".to_string(), question.to_string());
        let prompt = self.prompt_manager.render("extract_keywords", &variables)?;
        let output = self
            .llm_provider
            .build_search_plan(&prompt, question)
            .await?;

        Ok((output.parsed, prompt, output.raw))
    }

    pub async fn analyze_evidence(
        &self,
        question: &str,
        selected_market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
    ) -> Result<(TradeDecision, PromptRecord, Value)> {
        let mut variables = BTreeMap::new();
        variables.insert("question".to_string(), question.to_string());
        variables.insert(
            "market_question".to_string(),
            selected_market
                .map(|market| market.question.clone())
                .unwrap_or_else(|| "no selected market".to_string()),
        );
        variables.insert(
            "yes_price".to_string(),
            selected_market
                .and_then(|market| market.yes_price)
                .map(|price| price.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
        );
        variables.insert("evidence".to_string(), evidence_summary(evidence));

        let prompt = self
            .prompt_manager
            .render("analyze_search_evidence", &variables)?;
        let output = self
            .llm_provider
            .analyze_evidence(&prompt, question, selected_market, evidence)
            .await?;

        Ok((output.parsed, prompt, output.raw))
    }
}

fn evidence_summary(evidence: &[SearchResult]) -> String {
    evidence
        .iter()
        .take(20)
        .enumerate()
        .map(|(index, item)| {
            format!(
                "{}. [{}] {} ({})\n{}",
                index + 1,
                item.source,
                item.title,
                item.url,
                item.content
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_summary_limits_items() {
        let evidence = (0..25)
            .map(|index| SearchResult {
                title: format!("title {index}"),
                content: "content".to_string(),
                url: format!("https://example.com/{index}"),
                source: "test".to_string(),
                author: None,
                published_at: None,
                score: 1.0,
            })
            .collect::<Vec<_>>();

        let summary = evidence_summary(&evidence);

        assert!(summary.contains("20."));
        assert!(!summary.contains("21."));
    }
}
