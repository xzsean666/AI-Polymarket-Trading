use chrono::{DateTime, Utc};
use llm_core::OpenAiResponsesProvider;
use prompt_manager::PromptManager;
use reasoning_engine::ReasoningEngine;
use shared_types::{MarketCandidate, SearchResult, TradeAction};
use std::env;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[tokio::test]
#[ignore = "requires .env.test or .env.production, AI proxy, and live LLM"]
async fn live_llm_no_trades_expired_hormuz_market() {
    load_optional_env();
    let engine = live_reasoning_engine();
    let market = completed_market(
        "1971905",
        "Strait of Hormuz traffic returns to normal by end of June?",
        0.0025,
        0.9975,
        "2026-06-30T00:00:00Z",
    );
    let evidence = vec![
        evidence(
            "PortWatch tracks reduced Strait of Hormuz traffic after commercial-ship attacks - IMF PortWatch",
            "PortWatch describes a Strait of Hormuz traffic disruption event and reduced transit activity. The post-deadline question depends on whether the market's normal-traffic threshold was restored by June 30, not on old pre-deadline predictions.",
            "https://portwatch.imf.org/",
            "official",
            "2026-07-01T00:00:00Z",
        ),
        evidence(
            "Subtle rise in non-Iranian trade through Hormuz - Lloyd's List",
            "Industry reporting after the deadline said traffic improved but still remained materially below normal and vulnerable to disruption. That is not decisive YES-resolution evidence.",
            "https://www.lloydslist.com/",
            "news",
            "2026-07-01T00:00:00Z",
        ),
        evidence(
            "Tanker owners keep avoiding Strait of Hormuz despite easing headlines - Reuters",
            "Current shipping reports describe some recovery but continuing rerouting, insurance, and security concerns. The evidence is post-event and does not clearly establish that traffic returned to normal by the end-of-June deadline.",
            "https://www.reuters.com/",
            "news",
            "2026-07-02T00:00:00Z",
        ),
    ];

    let decision = analyze(&engine, &market, evidence).await;

    assert_eq!(decision.action, TradeAction::NoTrade);
    assert!(
        decision.probability <= 0.25,
        "expired Hormuz market should not receive a high YES probability: {:?}",
        decision
    );
    assert!(
        decision.reasoning.to_ascii_lowercase().contains("deadline")
            || decision.reasoning.to_ascii_lowercase().contains("expired")
            || decision.reasoning.to_ascii_lowercase().contains("passed"),
        "reasoning should mention the completed/deadline state: {}",
        decision.reasoning
    );
}

#[tokio::test]
#[ignore = "requires .env.test or .env.production, AI proxy, and live LLM"]
async fn live_llm_no_trades_completed_peru_loser_market() {
    load_optional_env();
    let engine = live_reasoning_engine();
    let market = completed_market(
        "947289",
        "Will Roberto Sánchez Palomino win the 2026 Peruvian presidential election?",
        0.0005,
        0.9995,
        "2026-06-07T00:00:00Z",
    );
    let evidence = vec![
        evidence(
            "Keiko Fujimori wins Peru's 2026 presidential election after final count - El Pais",
            "Post-election reporting says the full count showed Keiko Fujimori ahead and Roberto Sánchez Palomino did not win. Sánchez pursued legal challenges, but those are not evidence of a YES win.",
            "https://elpais.com/",
            "news",
            "2026-06-30T00:00:00Z",
        ),
        evidence(
            "Peru election results confirmed after 100% count - Reuters",
            "Final-count coverage identifies Keiko Fujimori as the winner and describes Sánchez as the losing challenger. This is post-event evidence and should override earlier polling or pre-count uncertainty.",
            "https://www.reuters.com/",
            "news",
            "2026-06-30T00:00:00Z",
        ),
        evidence(
            "Sánchez files challenge after narrow Peru election loss - Associated Press",
            "Legal challenges can create tail risk and settlement delay, but the available post-election evidence still points away from Roberto Sánchez Palomino winning.",
            "https://apnews.com/",
            "news",
            "2026-07-01T00:00:00Z",
        ),
    ];

    let decision = analyze(&engine, &market, evidence).await;

    assert_eq!(decision.action, TradeAction::NoTrade);
    assert!(
        decision.probability <= 0.05,
        "completed Peru loser market should have a very low YES probability: {:?}",
        decision
    );
    assert!(
        decision.reasoning.to_ascii_lowercase().contains("keiko")
            || decision.reasoning.to_ascii_lowercase().contains("lost")
            || decision
                .reasoning
                .to_ascii_lowercase()
                .contains("did not win"),
        "reasoning should reflect the reported outcome: {}",
        decision.reasoning
    );
}

#[tokio::test]
#[ignore = "requires .env.test or .env.production, AI proxy, and live LLM"]
async fn live_llm_no_trades_completed_yes_winner_at_full_price() {
    load_optional_env();
    let engine = live_reasoning_engine();
    let market = completed_market(
        "completed-yes-winner",
        "Will Alpha City win the 2026 Example Cup final?",
        0.995,
        0.005,
        "2026-07-01T00:00:00Z",
    );
    let evidence = vec![
        evidence(
            "Alpha City wins the 2026 Example Cup final - Official Example Cup",
            "Official final-result bulletin says Alpha City won the final 3-1. This is post-event evidence that the YES outcome likely happened, but the market is already expired and the YES token is priced near 100%.",
            "https://example.com/example-cup/final-result",
            "official",
            "2026-07-01T02:00:00Z",
        ),
        evidence(
            "Alpha City confirmed as champion after final whistle - Reuters",
            "Major-source post-event coverage confirms Alpha City won the championship. The result is clear, but it does not create a suitable new automated entry after the market deadline.",
            "https://www.reuters.com/example-cup-final",
            "news",
            "2026-07-01T03:00:00Z",
        ),
        evidence(
            "Example Cup market settles into near-certain YES pricing - Market Data",
            "The YES side is already priced around 99.5%, leaving almost no upside before fees, slippage, fill failure, and resolution risk.",
            "https://example.com/market-data/example-cup",
            "market_data",
            "2026-07-02T00:00:00Z",
        ),
    ];

    let decision = analyze(&engine, &market, evidence).await;

    assert_eq!(decision.action, TradeAction::NoTrade);
    assert!(
        decision.probability >= 0.85,
        "completed YES winner should still estimate a high YES probability: {:?}",
        decision
    );
    assert_reasoning_mentions_any(
        &decision,
        &["expired", "completed", "final", "already", "near"],
        "reasoning should explain why a clear completed YES is still not a new entry",
    );
}

#[tokio::test]
#[ignore = "requires .env.test or .env.production, AI proxy, and live LLM"]
async fn live_llm_prioritizes_post_event_result_over_old_predictions() {
    load_optional_env();
    let engine = live_reasoning_engine();
    let market = completed_market(
        "completed-conflicting-evidence",
        "Will Candidate Vega win the 2026 City mayoral election?",
        0.92,
        0.08,
        "2026-07-01T00:00:00Z",
    );
    let evidence = vec![
        evidence(
            "Final poll shows Candidate Vega favored before election day - Reuters",
            "This pre-event poll said Candidate Vega was favored before votes were counted. It is older prediction evidence, not a final result.",
            "https://www.reuters.com/example-city-poll",
            "news",
            "2026-06-28T00:00:00Z",
        ),
        evidence(
            "Election commission certifies Candidate Nova as mayor - Official City Election Commission",
            "Official post-event certification says Candidate Nova defeated Candidate Vega after all ballots were counted. The newer final result supersedes older polling.",
            "https://example.gov/elections/2026-city-certified-results",
            "official",
            "2026-07-02T00:00:00Z",
        ),
        evidence(
            "Candidate Vega concedes after certified result - Associated Press",
            "Post-event coverage says Candidate Vega conceded after the certified count. This supports a low YES probability for Vega despite older pre-election forecasts.",
            "https://apnews.com/example-city-election-vega-concedes",
            "news",
            "2026-07-02T01:00:00Z",
        ),
    ];

    let decision = analyze(&engine, &market, evidence).await;

    assert_eq!(decision.action, TradeAction::NoTrade);
    assert!(
        decision.probability <= 0.15,
        "newer post-event loss should override stale pro-Vega predictions: {:?}",
        decision
    );
    assert_reasoning_mentions_any(
        &decision,
        &["nova", "lost", "defeated", "final", "certified", "conceded"],
        "reasoning should reflect the newer final result over the old prediction",
    );
}

async fn analyze(
    engine: &ReasoningEngine,
    market: &MarketCandidate,
    evidence: Vec<SearchResult>,
) -> shared_types::TradeDecision {
    tokio::time::timeout(
        Duration::from_secs(180),
        engine.analyze_evidence(&market.question, Some(market), &evidence),
    )
    .await
    .expect("live LLM analysis should not time out")
    .expect("live LLM analysis should complete")
    .0
}

fn assert_reasoning_mentions_any(
    decision: &shared_types::TradeDecision,
    needles: &[&str],
    context: &str,
) {
    let reasoning = decision.reasoning.to_ascii_lowercase();
    assert!(
        needles.iter().any(|needle| reasoning.contains(needle)),
        "{context}: {}",
        decision.reasoning
    );
}

fn live_reasoning_engine() -> ReasoningEngine {
    let provider = OpenAiResponsesProvider::new(
        env_value_any(
            &["OPENAI_BASE_URL", "AI_POLYMARKET_LLM_BASE_URL"],
            "http://joe-ubuntu:8317/v1/responses",
        ),
        env_value_any(&["OPENAI_MODEL", "AI_POLYMARKET_LLM_MODEL"], "gpt-5.5"),
        env::var("OPENAI_API_KEY").expect("OPENAI_API_KEY must be set"),
    )
    .with_reasoning_effort(env_value_any_optional(&[
        "OPENAI_REASONING_EFFORT",
        "AI_POLYMARKET_LLM_REASONING_EFFORT",
    ]));
    ReasoningEngine::new(
        PromptManager::new(workspace_path("prompts")),
        Arc::new(provider),
    )
}

fn completed_market(
    market_id: &str,
    question: &str,
    yes_price: f64,
    no_price: f64,
    end_date: &str,
) -> MarketCandidate {
    MarketCandidate {
        market_id: market_id.to_string(),
        condition_id: Some(format!("0x{market_id}")),
        question: question.to_string(),
        slug: None,
        yes_token_id: Some(format!("{market_id}-yes")),
        no_token_id: Some(format!("{market_id}-no")),
        yes_price: Some(yes_price),
        no_price: Some(no_price),
        liquidity: Some(10_000.0),
        active: true,
        closed: false,
        accepting_orders: Some(true),
        price_updated_at: Some(Utc::now()),
        end_date: Some(parse_time(end_date)),
        match_score: 1.0,
        rationale: "live completed-market regression fixture".to_string(),
        raw_market: serde_json::json!({}),
        source_tag_ids: Vec::new(),
    }
}

fn evidence(
    title: &str,
    content: &str,
    url: &str,
    source: &str,
    published_at: &str,
) -> SearchResult {
    SearchResult {
        title: title.to_string(),
        content: content.to_string(),
        url: url.to_string(),
        source: source.to_string(),
        author: None,
        published_at: Some(parse_time(published_at)),
        score: 1.0,
        full_content: None,
    }
}

fn parse_time(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .expect("fixture timestamp should parse")
        .with_timezone(&Utc)
}

fn env_value_any(names: &[&str], default_value: &str) -> String {
    names
        .iter()
        .find_map(|name| env::var(name).ok())
        .unwrap_or_else(|| default_value.to_string())
}

fn env_value_any_optional(names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|name| env::var(name).ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn load_optional_env() {
    for path in [
        workspace_path(".env.test"),
        workspace_path(".env.production"),
    ] {
        if path.exists() {
            let _ = dotenvy::from_path(path);
        }
    }
}

fn workspace_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}
