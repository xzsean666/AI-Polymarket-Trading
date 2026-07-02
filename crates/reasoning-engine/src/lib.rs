use anyhow::Result;
use chrono::{DateTime, Utc};
use llm_core::LlmProvider;
use prompt_manager::PromptManager;
use serde_json::Value;
use shared_types::{MarketCandidate, PromptRecord, SearchQueryPlan, SearchResult, TradeDecision};
use std::cmp::Ordering;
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
        tracing::debug!(
            question_len = question.len(),
            "rendering search-plan prompt"
        );
        let mut variables = BTreeMap::new();
        variables.insert("question".to_string(), question.to_string());
        let prompt = self.prompt_manager.render("extract_keywords", &variables)?;
        tracing::debug!(
            prompt_name = %prompt.name,
            rendered_len = prompt.rendered_text.len(),
            "search-plan prompt rendered"
        );
        let output = self
            .llm_provider
            .build_search_plan(&prompt, question)
            .await?;
        tracing::debug!(
            keyword_count = output.parsed.keywords.len(),
            search_query_count = output.parsed.search_queries.len(),
            "search plan parsed from LLM output"
        );

        Ok((output.parsed, prompt, output.raw))
    }

    pub async fn analyze_evidence(
        &self,
        question: &str,
        selected_market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
    ) -> Result<(TradeDecision, PromptRecord, Value)> {
        tracing::debug!(
            question_len = question.len(),
            selected_market_id = selected_market
                .map(|market| market.market_id.as_str())
                .unwrap_or("none"),
            evidence_count = evidence.len(),
            "rendering evidence-analysis prompt"
        );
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
        variables.insert(
            "no_price".to_string(),
            selected_market
                .and_then(|market| market.no_price)
                .map(|price| price.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
        );
        variables.insert("analysis_time".to_string(), Utc::now().to_rfc3339());
        variables.insert("evidence".to_string(), evidence_summary(evidence));

        let prompt = self
            .prompt_manager
            .render("analyze_search_evidence", &variables)?;
        tracing::debug!(
            prompt_name = %prompt.name,
            rendered_len = prompt.rendered_text.len(),
            "evidence-analysis prompt rendered"
        );
        let mut output = self
            .llm_provider
            .analyze_evidence(&prompt, question, selected_market, evidence)
            .await?;
        apply_evidence_quality_gate(&mut output.parsed, evidence, Utc::now());
        tracing::debug!(
            action = ?output.parsed.action,
            probability = output.parsed.probability,
            confidence = output.parsed.confidence,
            edge = ?output.parsed.edge,
            "trade decision parsed from LLM output"
        );

        Ok((output.parsed, prompt, output.raw))
    }
}

fn evidence_summary(evidence: &[SearchResult]) -> String {
    evidence_summary_at(evidence, Utc::now())
}

fn apply_evidence_quality_gate(
    decision: &mut TradeDecision,
    evidence: &[SearchResult],
    now: DateTime<Utc>,
) {
    if !matches!(
        decision.action,
        shared_types::TradeAction::BuyYes | shared_types::TradeAction::BuyNo
    ) {
        return;
    }

    let Some(reason) = evidence_quality_reject_reason(evidence, now) else {
        return;
    };

    decision.action = shared_types::TradeAction::NoTrade;
    decision.confidence = decision.confidence.min(0.60);
    decision.reasoning = format!(
        "{} Evidence quality gate downgraded the executable action to no_trade: {}.",
        decision.reasoning, reason
    );
}

fn evidence_quality_reject_reason(evidence: &[SearchResult], now: DateTime<Utc>) -> Option<String> {
    if evidence.is_empty() {
        return Some("no search evidence was available".to_string());
    }

    let ranked = ranked_evidence(evidence, now);
    let dated_count = ranked
        .iter()
        .filter(|item| item.item.published_at.is_some())
        .count();
    if dated_count == 0 {
        return Some("no evidence item had a publication timestamp".to_string());
    }

    let best_tier = ranked.iter().map(|item| item.source_tier.rank).min();
    if best_tier.is_some_and(|rank| rank >= 5) {
        return Some("best available source tier was aggregator/social/secondary".to_string());
    }

    let fresh_high_quality_count = ranked
        .iter()
        .filter(|item| item.source_tier.rank <= 3 && item.age_days.is_some_and(|days| days <= 7))
        .count();
    if fresh_high_quality_count == 0 {
        return Some("no high-quality source was published within the last 7 days".to_string());
    }

    None
}

fn evidence_summary_at(evidence: &[SearchResult], now: DateTime<Utc>) -> String {
    ranked_evidence(evidence, now)
        .into_iter()
        .take(20)
        .enumerate()
        .map(|(index, ranked)| {
            let item = ranked.item;
            format!(
                "{}. [source={} publisher={} source_tier={} published_at={} age_days={} search_score={:.3}] {} ({})\n{}",
                index + 1,
                item.source,
                ranked.publisher,
                ranked.source_tier.label,
                item.published_at
                    .as_ref()
                    .map(|published_at| published_at.to_rfc3339())
                    .unwrap_or_else(|| "unknown".to_string()),
                ranked
                    .age_days
                    .map(|days| days.to_string())
                    .unwrap_or_else(|| "unknown".to_string()),
                item.score,
                item.title,
                item.url,
                item.content
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SourceTier {
    rank: u8,
    label: &'static str,
}

struct RankedEvidence<'a> {
    item: &'a SearchResult,
    publisher: String,
    source_tier: SourceTier,
    age_days: Option<i64>,
}

fn ranked_evidence(evidence: &[SearchResult], now: DateTime<Utc>) -> Vec<RankedEvidence<'_>> {
    let mut ranked = evidence
        .iter()
        .map(|item| {
            let publisher = evidence_publisher(item);
            let source_tier = source_tier(item, &publisher);
            let age_days = item
                .published_at
                .as_ref()
                .map(|published_at| (now - *published_at).num_days().max(0));
            RankedEvidence {
                item,
                publisher,
                source_tier,
                age_days,
            }
        })
        .collect::<Vec<_>>();

    ranked.sort_by(compare_ranked_evidence);
    ranked
}

fn compare_ranked_evidence(left: &RankedEvidence<'_>, right: &RankedEvidence<'_>) -> Ordering {
    recency_bucket(left.age_days)
        .cmp(&recency_bucket(right.age_days))
        .then_with(|| left.source_tier.rank.cmp(&right.source_tier.rank))
        .then_with(|| {
            right
                .item
                .score
                .partial_cmp(&left.item.score)
                .unwrap_or(Ordering::Equal)
        })
}

fn recency_bucket(age_days: Option<i64>) -> u8 {
    match age_days {
        Some(days) if days <= 7 => 0,
        Some(days) if days <= 30 => 1,
        Some(days) if days <= 365 => 2,
        Some(_) => 3,
        None => 4,
    }
}

fn evidence_publisher(item: &SearchResult) -> String {
    item.title
        .rsplit_once(" - ")
        .map(|(_, publisher)| publisher.trim())
        .filter(|publisher| !publisher.is_empty())
        .map(ToString::to_string)
        .or_else(|| host_from_url(&item.url))
        .unwrap_or_else(|| item.source.clone())
}

fn source_tier(item: &SearchResult, publisher: &str) -> SourceTier {
    let host = host_from_url(&item.url).unwrap_or_default();
    let haystack = format!(
        "{} {} {}",
        item.source.to_ascii_lowercase(),
        host.to_ascii_lowercase(),
        publisher.to_ascii_lowercase()
    );

    if text_contains_any(
        &haystack,
        &[
            ".gov",
            "fifa.com",
            "uefa.com",
            "mlb.com",
            "nba.com",
            "nfl.com",
            "sec.gov",
            "federalreserve.gov",
            "bls.gov",
            "bea.gov",
            "census.gov",
            "who.int",
            "un.org",
            "official",
        ],
    ) {
        return SourceTier {
            rank: 1,
            label: "official",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "reuters",
            "associated press",
            "apnews",
            "bbc",
            "new york times",
            "nytimes",
            "wall street journal",
            "wsj",
            "bloomberg",
            "financial times",
            "ft.com",
            "cnbc",
            "nbc news",
            "nbcnews",
            "abc news",
            "cbs news",
            "washington post",
            "politico",
            "axios",
            "npr",
            "the guardian",
            "al jazeera",
        ],
    ) {
        return SourceTier {
            rank: 2,
            label: "wire_or_major",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "espn",
            "the athletic",
            "skysports",
            "sky sports",
            "sports illustrated",
            "coindesk",
            "coin desk",
            "cointelegraph",
            "variety",
            "hollywood reporter",
        ],
    ) {
        return SourceTier {
            rank: 3,
            label: "subject_specialist",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "polymarket",
            "kalshi",
            "predictit",
            "odds",
            "betting",
            "sportsbook",
            "draftkings",
            "fanduel",
            "betfair",
        ],
    ) {
        return SourceTier {
            rank: 4,
            label: "market_data_or_odds",
        };
    }

    if text_contains_any(
        &haystack,
        &["news.google.com", "google news", "yahoo", "msn"],
    ) {
        return SourceTier {
            rank: 5,
            label: "aggregator",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "reddit",
            "x.com",
            "twitter",
            "youtube",
            "tiktok",
            "facebook",
            "instagram",
            "threads",
        ],
    ) {
        return SourceTier {
            rank: 6,
            label: "social",
        };
    }

    SourceTier {
        rank: 7,
        label: "unknown_or_secondary",
    }
}

fn text_contains_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

fn host_from_url(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = rest.split('/').next()?.trim().trim_start_matches("www.");
    (!host.is_empty()).then(|| host.to_string())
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
        assert!(summary.contains("source_tier="));
        assert!(summary.contains("published_at="));
    }

    #[test]
    fn evidence_summary_prioritizes_recent_major_sources() {
        let now = DateTime::parse_from_rfc3339("2026-07-02T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let evidence = vec![
            SearchResult {
                title: "Old blog item".to_string(),
                content: "old".to_string(),
                url: "https://example-blog.test/old".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(400)),
                score: 0.99,
            },
            SearchResult {
                title: "Fresh official update - Reuters".to_string(),
                content: "fresh".to_string(),
                url: "https://news.google.com/rss/articles/fresh".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(1)),
                score: 0.10,
            },
        ];

        let summary = evidence_summary_at(&evidence, now);

        assert!(summary.starts_with("1. [source=news publisher=Reuters source_tier=wire_or_major"));
    }

    #[test]
    fn evidence_quality_gate_downgrades_buy_without_fresh_high_quality_source() {
        let now = DateTime::parse_from_rfc3339("2026-07-02T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let mut decision = TradeDecision {
            action: shared_types::TradeAction::BuyYes,
            probability: 0.70,
            market_probability: Some(0.60),
            edge: Some(0.10),
            confidence: 0.82,
            reasoning: "numeric edge".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let evidence = vec![SearchResult {
            title: "Betting odds roundup - Example Blog".to_string(),
            content: "odds".to_string(),
            url: "https://example-blog.test/odds".to_string(),
            source: "news".to_string(),
            author: None,
            published_at: Some(now - chrono::Duration::days(1)),
            score: 0.99,
        }];

        apply_evidence_quality_gate(&mut decision, &evidence, now);

        assert_eq!(decision.action, shared_types::TradeAction::NoTrade);
        assert!(decision.confidence <= 0.60);
        assert!(decision.reasoning.contains("Evidence quality gate"));
    }

    #[test]
    fn evidence_quality_gate_keeps_buy_with_fresh_major_source() {
        let now = DateTime::parse_from_rfc3339("2026-07-02T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let mut decision = TradeDecision {
            action: shared_types::TradeAction::BuyYes,
            probability: 0.70,
            market_probability: Some(0.60),
            edge: Some(0.10),
            confidence: 0.82,
            reasoning: "numeric edge".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let evidence = vec![SearchResult {
            title: "Official result confirmed - Reuters".to_string(),
            content: "confirmed".to_string(),
            url: "https://news.google.com/rss/articles/reuters".to_string(),
            source: "news".to_string(),
            author: None,
            published_at: Some(now - chrono::Duration::days(1)),
            score: 0.10,
        }];

        apply_evidence_quality_gate(&mut decision, &evidence, now);

        assert_eq!(decision.action, shared_types::TradeAction::BuyYes);
        assert_eq!(decision.confidence, 0.82);
    }
}
