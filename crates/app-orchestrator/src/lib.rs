use anyhow::{anyhow, Context, Result};
use audit_log::{AuditWriter, FileAuditWriter};
use llm_core::{HeuristicLlmProvider, LlmProvider, OpenAiResponsesProvider};
use market_finder::{GammaMarketFinder, MarketFinder};
use prompt_manager::PromptManager;
use reasoning_engine::ReasoningEngine;
use risk_engine::RiskEngine;
use search_client::{SearchApiClient, SearchProvider};
use serde::Deserialize;
use serde_json::Value;
use shared_types::{
    AuditRecord, ExecutionMode, MarketCandidate, PortfolioSnapshot, PromptRecord, RunStatus,
    SearchEvidenceBundle, SearchQueryPlan, SystemConfig, TradeAction, TradeDecision, UserQuestion,
    WorkflowResponse,
};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::fs;
use trade_engine::{build_order_request, GuardedTradeEngine, TradeExecutor};

#[derive(Clone, Debug, Deserialize)]
pub struct RunRequest {
    pub question: String,
    #[serde(default)]
    pub execution_mode: Option<ExecutionMode>,
    #[serde(default)]
    pub max_order_amount: Option<f64>,
    #[serde(default)]
    pub search_sources: Option<Vec<String>>,
    #[serde(default)]
    pub portfolio_snapshot: Option<PortfolioSnapshot>,
}

#[derive(Clone)]
pub struct TradingAgent {
    config: SystemConfig,
    reasoning_engine: ReasoningEngine,
    search_provider: Arc<dyn SearchProvider>,
    market_finder: Arc<dyn MarketFinder>,
    risk_engine: RiskEngine,
    trade_executor: Arc<dyn TradeExecutor>,
    audit_writer: Arc<dyn AuditWriter>,
}

impl TradingAgent {
    pub fn from_config(config: SystemConfig) -> Result<Self> {
        let prompt_manager = PromptManager::new(config.prompts.directory.clone());
        let llm_provider = build_llm_provider(&config)?;
        let reasoning_engine = ReasoningEngine::new(prompt_manager, llm_provider);
        let search_provider = Arc::new(SearchApiClient::new(
            config.search_api.base_url.clone(),
            Duration::from_secs(config.search_api.timeout_seconds),
            config.search_api.result_limit_per_query,
            config.search_api.bypass_proxy,
        )?);
        let market_finder = Arc::new(GammaMarketFinder::new(
            config.polymarket.gamma_base_url.clone(),
            config.polymarket.public_search_path.clone(),
            Duration::from_secs(config.search_api.timeout_seconds),
            config.polymarket.market_limit,
        )?);
        let risk_engine = RiskEngine::new(config.risk.clone());
        let trade_executor = Arc::new(GuardedTradeEngine);
        let audit_writer = Arc::new(FileAuditWriter::new(config.audit.directory.clone()));

        Ok(Self {
            config,
            reasoning_engine,
            search_provider,
            market_finder,
            risk_engine,
            trade_executor,
            audit_writer,
        })
    }

    pub async fn run(&self, request: RunRequest) -> Result<WorkflowResponse> {
        let trimmed_question = request.question.trim().to_string();
        if trimmed_question.is_empty() {
            return Err(anyhow!("question must not be empty"));
        }

        let execution_mode = request
            .execution_mode
            .unwrap_or_else(|| self.config.application.default_execution_mode.clone());
        let search_sources = request
            .search_sources
            .filter(|sources| !sources.is_empty())
            .unwrap_or_else(|| self.config.search_api.default_sources.clone());
        let portfolio_snapshot = request.portfolio_snapshot.unwrap_or_default();
        let user_question = UserQuestion::new(
            trimmed_question.clone(),
            execution_mode.clone(),
            request.max_order_amount,
            search_sources.clone(),
        );

        let mut prompts = Vec::<PromptRecord>::new();
        let mut llm_outputs = Vec::<Value>::new();

        let (query_plan, search_prompt, search_plan_raw) = self
            .reasoning_engine
            .build_search_plan(&trimmed_question)
            .await
            .context("failed to build search plan")?;
        prompts.push(search_prompt);
        llm_outputs.push(search_plan_raw);

        let search_evidence = self
            .collect_search_evidence(&query_plan, &search_sources)
            .await
            .context("failed to collect search evidence")?;
        let all_results = search_evidence.all_results();

        let market_candidates = self
            .market_finder
            .find_markets(&trimmed_question, &query_plan.keywords)
            .await
            .context("failed to find Polymarket markets")?;
        let selected_market =
            select_market_candidate(&trimmed_question, &market_candidates, &portfolio_snapshot);

        let (mut trade_decision, analysis_prompt, analysis_raw) = self
            .reasoning_engine
            .analyze_evidence(&trimmed_question, selected_market.as_ref(), &all_results)
            .await
            .context("failed to analyze evidence")?;
        prompts.push(analysis_prompt);
        llm_outputs.push(analysis_raw);

        enrich_decision_with_market(&mut trade_decision, selected_market.as_ref());
        if selected_market.is_none()
            && matches!(
                trade_decision.action,
                TradeAction::BuyYes | TradeAction::BuyNo
            )
        {
            trade_decision.action = TradeAction::NeedsReview;
            trade_decision.reasoning.push_str(
                " Market selection was missing or ambiguous, so the decision was downgraded to needs_review.",
            );
        }

        let risk_result = self.risk_engine.evaluate_with_portfolio(
            &trade_decision,
            selected_market.as_ref(),
            user_question.max_order_amount,
            &execution_mode,
            &portfolio_snapshot,
        );

        let order_amount = user_question
            .max_order_amount
            .unwrap_or(self.config.risk.max_single_order_amount);
        let mut order_request = None;
        let mut order_response = None;

        if risk_result.is_allowed() && !matches!(execution_mode, ExecutionMode::ResearchOnly) {
            if let Some(market) = selected_market.as_ref() {
                let request = build_order_request(&trade_decision, market, order_amount)
                    .context("failed to build order request")?;
                let response = self
                    .trade_executor
                    .execute(&request, &risk_result, &execution_mode)
                    .await
                    .context("failed to execute order request")?;
                order_request = Some(request);
                order_response = Some(response);
            }
        }

        let final_status = final_status_for(&trade_decision, &risk_result);
        let audit_record = AuditRecord {
            run_id: user_question.run_id,
            created_at: user_question.requested_at,
            execution_mode: execution_mode.clone(),
            user_question: trimmed_question,
            prompts,
            llm_outputs,
            search_evidence: Some(search_evidence),
            market_candidates,
            selected_market: selected_market.clone(),
            trade_decision: trade_decision.clone(),
            portfolio_snapshot: portfolio_snapshot.clone(),
            risk_result: risk_result.clone(),
            order_request: order_request.clone(),
            order_response: order_response.clone(),
            final_status: final_status.clone(),
        };
        let audit_path = self
            .audit_writer
            .write_record(&audit_record)
            .await
            .context("failed to write audit record")?;

        Ok(WorkflowResponse {
            run_id: user_question.run_id,
            status: final_status,
            execution_mode,
            decision: trade_decision,
            selected_market,
            portfolio_snapshot,
            risk_result,
            order_request,
            order_response,
            audit_path,
        })
    }

    async fn collect_search_evidence(
        &self,
        query_plan: &SearchQueryPlan,
        sources: &[String],
    ) -> Result<SearchEvidenceBundle> {
        let mut responses = Vec::new();
        let mut attempted = 0usize;
        let mut last_error = None;

        for query in query_plan.search_queries.iter().take(4) {
            attempted += 1;
            match self.search_provider.search(query, sources).await {
                Ok(response) => responses.push(response),
                Err(error) => {
                    // A single failing query (e.g. one source timing out) must not
                    // abort the whole run; collect partial evidence and continue.
                    tracing::warn!(query = %query, error = %error, "search query failed; continuing with partial evidence");
                    last_error = Some(error);
                }
            }
        }

        if responses.is_empty() && attempted > 0 {
            return Err(last_error
                .unwrap_or_else(|| anyhow!("all search queries failed"))
                .context("every search query failed; no evidence could be collected"));
        }

        Ok(SearchEvidenceBundle {
            query_plan: query_plan.clone(),
            responses,
        })
    }
}

pub async fn load_config(path: &Path) -> Result<SystemConfig> {
    let content = fs::read_to_string(path)
        .await
        .with_context(|| format!("failed to read config {}", path.display()))?;
    let config = toml::from_str(&content)
        .with_context(|| format!("failed to parse config {}", path.display()))?;
    Ok(config)
}

fn build_llm_provider(config: &SystemConfig) -> Result<Arc<dyn LlmProvider>> {
    match config.llm.provider.as_str() {
        "heuristic" => Ok(Arc::new(HeuristicLlmProvider)),
        "openai" => {
            let api_key = std::env::var(&config.llm.api_key_env).with_context(|| {
                format!(
                    "LLM provider is openai but environment variable {} is not set",
                    config.llm.api_key_env
                )
            })?;
            Ok(Arc::new(OpenAiResponsesProvider::new(
                config.llm.base_url.clone(),
                config.llm.model.clone(),
                api_key,
            )))
        }
        other => Err(anyhow!("unsupported LLM provider '{other}'")),
    }
}

fn select_market_candidate(
    question: &str,
    candidates: &[MarketCandidate],
    portfolio: &PortfolioSnapshot,
) -> Option<MarketCandidate> {
    let viable = candidates
        .iter()
        .filter(|candidate| {
            candidate.active
                && !candidate.closed
                && candidate.has_required_token_ids()
                && candidate.match_score >= 0.10
                && has_discriminating_overlap(question, &candidate.question)
        })
        .collect::<Vec<_>>();
    let held_viable = viable
        .iter()
        .copied()
        .filter(|candidate| portfolio.has_open_position_in_market(&candidate.market_id))
        .collect::<Vec<_>>();

    select_from_viable_candidates(question, &held_viable)
        .or_else(|| select_from_viable_candidates(question, &viable))
}

fn select_from_viable_candidates(
    question: &str,
    viable: &[&MarketCandidate],
) -> Option<MarketCandidate> {
    let exact_matches = viable
        .iter()
        .filter(|candidate| {
            normalized_question_text(question) == normalized_question_text(&candidate.question)
        })
        .collect::<Vec<_>>();
    if exact_matches.len() == 1 {
        return Some((*exact_matches[0]).clone());
    }

    let top = viable.first()?;

    if let Some(second) = viable.get(1) {
        if top.match_score - second.match_score < 0.03 {
            return None;
        }
    }

    Some((*top).clone())
}

fn normalized_question_text(text: &str) -> String {
    text.split(|character: char| !character.is_alphanumeric())
        .map(str::trim)
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn has_discriminating_overlap(question: &str, market_question: &str) -> bool {
    let question_tokens = discriminating_tokens(question);
    if question_tokens.is_empty() {
        return false;
    }

    let market_tokens = discriminating_tokens(market_question);
    let overlap = question_tokens
        .iter()
        .filter(|token| market_tokens.contains(token))
        .count();
    let required_overlap = question_tokens.len().div_ceil(2);

    overlap >= required_overlap.max(1)
}

fn discriminating_tokens(text: &str) -> Vec<String> {
    let generic_tokens = [
        "will",
        "would",
        "could",
        "should",
        "the",
        "and",
        "before",
        "after",
        "with",
        "from",
        "this",
        "that",
        "have",
        "into",
        "onto",
        "over",
        "under",
        "release",
        "released",
        "happen",
        "market",
        "prediction",
    ];

    let mut tokens = text
        .split(|character: char| !character.is_alphanumeric())
        .map(str::trim)
        .filter(|word| word.len() >= 3)
        .map(|word| word.to_lowercase())
        .filter(|word| !generic_tokens.contains(&word.as_str()))
        .collect::<Vec<_>>();
    tokens.sort();
    tokens.dedup();
    tokens
}

fn enrich_decision_with_market(
    decision: &mut TradeDecision,
    selected_market: Option<&MarketCandidate>,
) {
    let Some(market) = selected_market else {
        decision.market_probability = None;
        decision.edge = None;
        return;
    };

    let market_probability = market.market_probability(&decision.action);
    decision.market_probability = market_probability;
    // `decision.probability` is always the model's probability that the event
    // resolves YES. Edge is the estimated value minus the market price of the
    // side we would buy:
    //   BuyYes: P(yes) - yes_price
    //   BuyNo:  P(no) - no_price = (1 - P(yes)) - no_price
    decision.edge = market_probability.map(|market_price| match decision.action {
        TradeAction::BuyNo => (1.0 - decision.probability) - market_price,
        TradeAction::BuyYes | TradeAction::NoTrade | TradeAction::NeedsReview => {
            decision.probability - market_price
        }
    });
}

fn final_status_for(decision: &TradeDecision, risk_result: &shared_types::RiskResult) -> RunStatus {
    if matches!(
        decision.action,
        TradeAction::NoTrade | TradeAction::NeedsReview
    ) || risk_result.is_allowed()
    {
        RunStatus::Completed
    } else {
        RunStatus::Rejected
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use shared_types::{PositionSnapshot, TradeSide};

    fn candidate(id: &str, score: f64) -> MarketCandidate {
        MarketCandidate {
            market_id: id.to_string(),
            condition_id: None,
            question: "Will X happen?".to_string(),
            slug: None,
            yes_token_id: Some("yes".to_string()),
            no_token_id: Some("no".to_string()),
            yes_price: Some(0.4),
            no_price: Some(0.6),
            liquidity: Some(1000.0),
            active: true,
            closed: false,
            accepting_orders: Some(true),
            end_date: None,
            match_score: score,
            rationale: "test".to_string(),
            raw_market: json!({}),
        }
    }

    #[test]
    fn ambiguous_market_scores_return_none() {
        let selected = select_market_candidate(
            "Will OpenAI release GPT-6 before 2027?",
            &[
                MarketCandidate {
                    question: "Will OpenAI release GPT-6 before 2027?".to_string(),
                    ..candidate("a", 0.50)
                },
                MarketCandidate {
                    question: "Will OpenAI release GPT-6 before 2027?".to_string(),
                    ..candidate("b", 0.49)
                },
            ],
            &PortfolioSnapshot::default(),
        );

        assert!(selected.is_none());
    }

    #[test]
    fn clear_top_market_is_selected() {
        let selected = select_market_candidate(
            "Will OpenAI release GPT-6 before 2027?",
            &[
                MarketCandidate {
                    question: "Will OpenAI release GPT-6 before 2027?".to_string(),
                    ..candidate("a", 0.50)
                },
                MarketCandidate {
                    question: "Will OpenAI release a social network in 2026?".to_string(),
                    ..candidate("b", 0.20)
                },
            ],
            &PortfolioSnapshot::default(),
        );

        assert_eq!(selected.expect("selected").market_id, "a");
    }

    #[test]
    fn generic_entity_overlap_is_not_enough() {
        let selected = select_market_candidate(
            "Will OpenAI release GPT-6 before 2027?",
            &[MarketCandidate {
                question: "Will OpenAI release a social network in 2026?".to_string(),
                ..candidate("a", 0.50)
            }],
            &PortfolioSnapshot::default(),
        );

        assert!(selected.is_none());
    }

    fn decision_with(action: TradeAction, probability: f64) -> TradeDecision {
        TradeDecision {
            action,
            probability,
            market_probability: None,
            edge: None,
            confidence: 0.9,
            reasoning: "test".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        }
    }

    #[test]
    fn buy_yes_edge_uses_yes_price() {
        let market = MarketCandidate {
            yes_price: Some(0.35),
            no_price: Some(0.65),
            ..candidate("m", 1.0)
        };
        let mut decision = decision_with(TradeAction::BuyYes, 0.50);

        enrich_decision_with_market(&mut decision, Some(&market));

        assert_eq!(decision.market_probability, Some(0.35));
        // P(yes) - yes_price = 0.50 - 0.35
        assert!((decision.edge.unwrap() - 0.15).abs() < 1e-9);
    }

    #[test]
    fn buy_no_edge_uses_no_side_probability_and_no_price() {
        let market = MarketCandidate {
            yes_price: Some(0.35),
            no_price: Some(0.65),
            ..candidate("m", 1.0)
        };
        // Model thinks YES is only 30% likely, so NO is 70% likely.
        let mut decision = decision_with(TradeAction::BuyNo, 0.30);

        enrich_decision_with_market(&mut decision, Some(&market));

        assert_eq!(decision.market_probability, Some(0.65));
        // P(no) - no_price = (1 - 0.30) - 0.65 = 0.05
        assert!(
            (decision.edge.unwrap() - 0.05).abs() < 1e-9,
            "expected 0.05, got {:?}",
            decision.edge
        );
    }

    #[test]
    fn buy_no_edge_is_negative_when_no_is_overpriced() {
        let market = MarketCandidate {
            yes_price: Some(0.35),
            no_price: Some(0.65),
            ..candidate("m", 1.0)
        };
        // Model thinks YES is 60% likely => NO worth 0.40 but market charges 0.65.
        let mut decision = decision_with(TradeAction::BuyNo, 0.60);

        enrich_decision_with_market(&mut decision, Some(&market));

        // (1 - 0.60) - 0.65 = -0.25
        assert!(decision.edge.unwrap() < 0.0);
    }

    #[test]
    fn held_market_is_prioritized_over_new_market_candidates() {
        let portfolio = PortfolioSnapshot {
            positions: vec![PositionSnapshot {
                market_id: "held".to_string(),
                token_id: "yes".to_string(),
                side: TradeSide::Yes,
                size: 10.0,
                average_price: 0.4,
                current_price: 0.45,
                realized_pnl: 0.0,
                unrealized_pnl: 0.5,
            }],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let selected = select_market_candidate(
            "Will OpenAI release GPT-6 before 2027?",
            &[
                MarketCandidate {
                    question: "Will OpenAI release GPT-6 before 2027?".to_string(),
                    ..candidate("new", 0.70)
                },
                MarketCandidate {
                    question: "Will OpenAI release GPT-6 before 2027?".to_string(),
                    ..candidate("held", 0.50)
                },
            ],
            &portfolio,
        );

        assert_eq!(selected.expect("selected").market_id, "held");
    }
}
