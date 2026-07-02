use account_client::{AccountStateProvider, PolymarketDataAccountClient};
use anyhow::{anyhow, Context, Result};
use audit_log::{AuditWriter, FileAuditWriter, FileTradingRecordStore};
use chrono::{DateTime, Utc};
use llm_core::{HeuristicLlmProvider, LlmProvider, OpenAiResponsesProvider};
use market_finder::{GammaMarketFinder, MarketFinder};
use prompt_manager::PromptManager;
use reasoning_engine::ReasoningEngine;
use risk_engine::RiskEngine;
use search_client::{SearchApiClient, SearchProvider};
use serde::Deserialize;
use serde_json::Value;
use shared_types::{
    AccountIdentity, AccountLog, AccountPnlSeries, AccountPositionSnapshot, AccountSnapshot,
    AiDecisionTrace, AiTradingRecord, AuditRecord, EvidenceSourceCount, ExecutionMode,
    MarketCandidate, OrderResponse, OrderStatus, PortfolioSnapshot, PositionAiAttribution,
    PositionOutcomeRecord, PositionOutcomeSeries, PromptRecord, PromptVersionSummary, RunStatus,
    SearchEvidenceBundle, SearchQueryPlan, SystemConfig, TradeAction, TradeDecision, TradeSide,
    TradingRecordList, UserQuestion, WorkflowResponse,
};
use std::collections::BTreeMap;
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
    account_provider: Arc<dyn AccountStateProvider>,
    trading_record_store: FileTradingRecordStore,
}

impl TradingAgent {
    pub fn from_config(config: SystemConfig) -> Result<Self> {
        tracing::debug!(
            debug_mode = config.observability.debug_mode,
            llm_provider = %config.llm.provider,
            search_api_base_url = %config.search_api.base_url,
            gamma_base_url = %config.polymarket.gamma_base_url,
            audit_directory = %config.audit.directory.display(),
            account_user_address = ?config.account.user_address,
            account_funder_address = ?config.account.funder_address,
            account_sync_positions_on_run = config.account.sync_positions_on_run,
            account_trading_records_directory = %config.account.trading_records_directory.display(),
            max_single_order_amount = config.risk.max_single_order_amount,
            max_market_exposure = config.risk.max_market_exposure,
            max_total_exposure = config.risk.max_total_exposure,
            max_open_markets = config.risk.max_open_markets,
            allow_live_trading = config.risk.allow_live_trading,
            "building trading agent from config"
        );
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
        let account_provider = Arc::new(PolymarketDataAccountClient::new(
            config.account.data_api_base_url.clone(),
            Duration::from_secs(config.account.timeout_seconds),
            config.search_api.bypass_proxy,
        )?);
        let trading_record_store =
            FileTradingRecordStore::new(config.account.trading_records_directory.clone());

        Ok(Self {
            config,
            reasoning_engine,
            search_provider,
            market_finder,
            risk_engine,
            trade_executor,
            audit_writer,
            account_provider,
            trading_record_store,
        })
    }

    pub async fn load_account_snapshot(&self) -> Result<AccountSnapshot> {
        let identity = self.account_identity();
        self.account_provider
            .load_account_snapshot(
                &identity,
                self.config.account.position_size_threshold,
                self.config.account.max_positions_per_sync,
                self.config.account.max_trades_per_sync,
            )
            .await
    }

    pub async fn sync_account_snapshot(&self) -> Result<AccountSnapshot> {
        let snapshot = self.load_account_snapshot().await?;
        self.trading_record_store
            .append_pnl_snapshot(&snapshot.pnl_snapshot)
            .await
            .context("failed to append account PnL trend snapshot")?;
        let records = self
            .trading_record_store
            .list_trading_records(
                &snapshot.identity,
                self.config
                    .account
                    .max_trades_per_sync
                    .max(self.config.account.max_positions_per_sync)
                    .max(1_000),
            )
            .await
            .context("failed to load AI trading records for position outcome attribution")?;
        let position_outcomes = build_position_outcome_records(&snapshot, &records.records);
        self.trading_record_store
            .append_position_outcomes(&snapshot.identity, &position_outcomes)
            .await
            .context("failed to append position outcome records")?;
        Ok(snapshot)
    }

    pub async fn list_trading_records(&self, limit: usize) -> Result<TradingRecordList> {
        self.trading_record_store
            .list_trading_records(&self.account_identity(), limit)
            .await
    }

    pub async fn list_pnl_trend(&self, limit: usize) -> Result<AccountPnlSeries> {
        self.trading_record_store
            .list_pnl_trend(&self.account_identity(), limit)
            .await
    }

    pub async fn list_position_outcomes(&self, limit: usize) -> Result<PositionOutcomeSeries> {
        self.trading_record_store
            .list_position_outcomes(&self.account_identity(), limit)
            .await
    }

    pub async fn list_account_log(&self, limit: usize) -> Result<AccountLog> {
        self.trading_record_store.list_account_log(limit).await
    }

    pub async fn run(&self, request: RunRequest) -> Result<WorkflowResponse> {
        let trimmed_question = request.question.trim().to_string();
        if trimmed_question.is_empty() {
            tracing::warn!("run request rejected because question is empty");
            return Err(anyhow!("question must not be empty"));
        }

        let execution_mode = request
            .execution_mode
            .unwrap_or_else(|| self.config.application.default_execution_mode.clone());
        let search_sources = request
            .search_sources
            .filter(|sources| !sources.is_empty())
            .unwrap_or_else(|| self.config.search_api.default_sources.clone());
        let account_snapshot = self
            .load_account_snapshot_for_run(&execution_mode)
            .await
            .context("failed to load configured account snapshot")?;
        let mut portfolio_snapshot = account_snapshot
            .as_ref()
            .map(|snapshot| snapshot.portfolio_snapshot.clone())
            .or(request.portfolio_snapshot)
            .unwrap_or_default();
        if let Err(error) = self
            .enrich_portfolio_with_ai_entry_signals(&mut portfolio_snapshot)
            .await
        {
            if matches!(execution_mode, ExecutionMode::LiveTrade) {
                return Err(error).context("failed to enrich portfolio from AI trading records");
            }
            tracing::warn!(
                error = %error,
                "failed to enrich portfolio from AI trading records; continuing with cost-based risk checks"
            );
        }
        let user_question = UserQuestion::new(
            trimmed_question.clone(),
            execution_mode.clone(),
            request.max_order_amount,
            search_sources.clone(),
        );
        let run_id = user_question.run_id.to_string();
        self.log_workflow_step(&run_id, "01_resolve_request", "completed");
        tracing::debug!(
            run_id = %run_id,
            execution_mode = ?execution_mode,
            question_len = trimmed_question.len(),
            max_order_amount = ?user_question.max_order_amount,
            search_sources = ?search_sources,
            portfolio_positions = portfolio_snapshot.positions.len(),
            portfolio_total_exposure = portfolio_snapshot.effective_total_exposure(),
            portfolio_open_markets = portfolio_snapshot.open_market_count(),
            account_snapshot_loaded = account_snapshot.is_some(),
            "workflow request resolved"
        );

        let mut prompts = Vec::<PromptRecord>::new();
        let mut llm_outputs = Vec::<Value>::new();

        self.log_workflow_step(&run_id, "02_build_search_plan", "started");
        let (query_plan, search_prompt, search_plan_raw) = self
            .reasoning_engine
            .build_search_plan(&trimmed_question)
            .await
            .context("failed to build search plan")?;
        prompts.push(search_prompt);
        llm_outputs.push(search_plan_raw);
        self.log_workflow_step(&run_id, "02_build_search_plan", "completed");
        tracing::debug!(
            run_id = %run_id,
            keywords = ?query_plan.keywords,
            search_queries = ?query_plan.search_queries,
            "search plan built"
        );

        self.log_workflow_step(&run_id, "03_collect_search_evidence", "started");
        let search_evidence = self
            .collect_search_evidence(&run_id, &query_plan, &search_sources)
            .await
            .context("failed to collect search evidence")?;
        let all_results = search_evidence.all_results();
        self.log_workflow_step(&run_id, "03_collect_search_evidence", "completed");
        tracing::debug!(
            run_id = %run_id,
            response_count = search_evidence.responses.len(),
            deduped_result_count = all_results.len(),
            "search evidence collected"
        );

        self.log_workflow_step(&run_id, "04_find_markets", "started");
        let market_candidates = self
            .market_finder
            .find_markets(&trimmed_question, &query_plan.keywords)
            .await
            .context("failed to find Polymarket markets")?;
        self.log_workflow_step(&run_id, "04_find_markets", "completed");
        tracing::debug!(
            run_id = %run_id,
            candidate_count = market_candidates.len(),
            top_market_id = market_candidates.first().map(|candidate| candidate.market_id.as_str()).unwrap_or("none"),
            top_match_score = market_candidates.first().map(|candidate| candidate.match_score),
            "market candidates collected"
        );

        self.log_workflow_step(&run_id, "05_select_market", "started");
        let selected_market =
            select_market_candidate(&trimmed_question, &market_candidates, &portfolio_snapshot);
        self.log_workflow_step(&run_id, "05_select_market", "completed");
        if let Some(market) = selected_market.as_ref() {
            tracing::debug!(
                run_id = %run_id,
                market_id = %market.market_id,
                question = %market.question,
                yes_price = ?market.yes_price,
                no_price = ?market.no_price,
                liquidity = ?market.liquidity,
                match_score = market.match_score,
                active = market.active,
                closed = market.closed,
                accepting_orders = ?market.accepting_orders,
                "market selected"
            );
        } else {
            tracing::debug!(
                run_id = %run_id,
                candidate_count = market_candidates.len(),
                "no market selected"
            );
        }

        self.log_workflow_step(&run_id, "06_analyze_evidence", "started");
        let (mut trade_decision, analysis_prompt, analysis_raw) = self
            .reasoning_engine
            .analyze_evidence(&trimmed_question, selected_market.as_ref(), &all_results)
            .await
            .context("failed to analyze evidence")?;
        prompts.push(analysis_prompt);
        llm_outputs.push(analysis_raw);
        self.log_workflow_step(&run_id, "06_analyze_evidence", "completed");
        tracing::debug!(
            run_id = %run_id,
            action = ?trade_decision.action,
            probability = trade_decision.probability,
            market_probability = ?trade_decision.market_probability,
            edge = ?trade_decision.edge,
            confidence = trade_decision.confidence,
            supporting_evidence_count = trade_decision.supporting_evidence.len(),
            opposing_evidence_count = trade_decision.opposing_evidence.len(),
            "trade decision produced"
        );

        self.log_workflow_step(&run_id, "07_enrich_decision", "started");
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
            tracing::debug!(
                run_id = %run_id,
                action = ?trade_decision.action,
                "trade decision downgraded because no market was selected"
            );
        }
        self.log_workflow_step(&run_id, "07_enrich_decision", "completed");
        tracing::debug!(
            run_id = %run_id,
            action = ?trade_decision.action,
            market_probability = ?trade_decision.market_probability,
            edge = ?trade_decision.edge,
            "trade decision enriched with market data"
        );

        self.log_workflow_step(&run_id, "08_evaluate_risk", "started");
        let risk_result = self.risk_engine.evaluate_with_portfolio(
            &trade_decision,
            selected_market.as_ref(),
            user_question.max_order_amount,
            &execution_mode,
            &portfolio_snapshot,
        );
        self.log_workflow_step(&run_id, "08_evaluate_risk", "completed");
        tracing::debug!(
            run_id = %run_id,
            risk_decision = ?risk_result.decision,
            reason_code = %risk_result.reason_code,
            explanation = %risk_result.explanation,
            "risk evaluation completed"
        );

        let order_amount = user_question
            .max_order_amount
            .unwrap_or(self.config.risk.max_single_order_amount);
        let mut order_request = None;
        let mut order_response = None;

        self.log_workflow_step(&run_id, "09_build_and_execute_order", "started");
        if risk_result.is_allowed() && !matches!(execution_mode, ExecutionMode::ResearchOnly) {
            if let Some(market) = selected_market.as_ref() {
                let request = build_order_request(&trade_decision, market, order_amount)
                    .context("failed to build order request")?;
                tracing::debug!(
                    run_id = %run_id,
                    market_id = %request.market_id,
                    side = ?request.side,
                    order_type = ?request.order_type,
                    price = request.price,
                    amount = request.amount,
                    "order request built"
                );
                let response = self
                    .trade_executor
                    .execute(&request, &risk_result, &execution_mode)
                    .await
                    .context("failed to execute order request")?;
                tracing::debug!(
                    run_id = %run_id,
                    order_status = ?response.status,
                    message = %response.message,
                    exchange_order_id = ?response.exchange_order_id,
                    "order execution completed"
                );
                order_request = Some(request);
                order_response = Some(response);
            }
        } else {
            tracing::debug!(
                run_id = %run_id,
                risk_allowed = risk_result.is_allowed(),
                execution_mode = ?execution_mode,
                "order step skipped"
            );
        }
        self.log_workflow_step(&run_id, "09_build_and_execute_order", "completed");

        let final_status = final_status_for(&trade_decision, &risk_result, order_response.as_ref());
        tracing::debug!(
            run_id = %run_id,
            final_status = ?final_status,
            "workflow final status resolved"
        );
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
            account_snapshot: account_snapshot.clone(),
            portfolio_snapshot: portfolio_snapshot.clone(),
            risk_result: risk_result.clone(),
            order_request: order_request.clone(),
            order_response: order_response.clone(),
            final_status: final_status.clone(),
        };
        self.log_workflow_step(&run_id, "10_write_audit", "started");
        let audit_path = self
            .audit_writer
            .write_record(&audit_record)
            .await
            .context("failed to write audit record")?;
        self.log_workflow_step(&run_id, "10_write_audit", "completed");
        tracing::debug!(
            run_id = %run_id,
            audit_path = %audit_path,
            "audit record written"
        );
        let trading_record =
            build_ai_trading_record(&audit_record, self.account_identity(), audit_path.clone());
        let trading_record_path = self
            .trading_record_store
            .append_trading_record(&trading_record)
            .await
            .context("failed to append AI trading record")?;
        if let Some(snapshot) = account_snapshot.as_ref() {
            self.trading_record_store
                .append_pnl_snapshot(&snapshot.pnl_snapshot)
                .await
                .context("failed to append account PnL trend snapshot")?;
            let records = self
                .trading_record_store
                .list_trading_records(
                    &snapshot.identity,
                    self.config
                        .account
                        .max_trades_per_sync
                        .max(self.config.account.max_positions_per_sync)
                        .max(1_000),
                )
                .await
                .context("failed to load AI trading records for position outcome attribution")?;
            let position_outcomes = build_position_outcome_records(snapshot, &records.records);
            self.trading_record_store
                .append_position_outcomes(&snapshot.identity, &position_outcomes)
                .await
                .context("failed to append position outcome records")?;
        }
        tracing::debug!(
            run_id = %run_id,
            trading_record_path = %trading_record_path,
            "AI trading record written"
        );
        self.log_workflow_step(&run_id, "11_return_response", "completed");
        tracing::info!(
            run_id = %run_id,
            status = ?final_status,
            execution_mode = ?execution_mode,
            risk_reason = %risk_result.reason_code,
            audit_path = %audit_path,
            trading_record_path = %trading_record_path,
            "workflow completed"
        );

        Ok(WorkflowResponse {
            run_id: user_question.run_id,
            status: final_status,
            execution_mode,
            decision: trade_decision,
            selected_market,
            account_snapshot,
            portfolio_snapshot,
            risk_result,
            order_request,
            order_response,
            audit_path,
            trading_record_path: Some(trading_record_path),
        })
    }

    async fn load_account_snapshot_for_run(
        &self,
        execution_mode: &ExecutionMode,
    ) -> Result<Option<AccountSnapshot>> {
        let identity = self.account_identity();
        if !self.config.account.sync_positions_on_run || !identity.is_configured() {
            return Ok(None);
        }

        match self.load_account_snapshot().await {
            Ok(snapshot) => Ok(Some(snapshot)),
            Err(error) if matches!(execution_mode, ExecutionMode::LiveTrade) => Err(error),
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "account snapshot sync failed outside live mode; continuing without account snapshot"
                );
                Ok(None)
            }
        }
    }

    async fn enrich_portfolio_with_ai_entry_signals(
        &self,
        portfolio: &mut PortfolioSnapshot,
    ) -> Result<()> {
        if portfolio.positions.is_empty() {
            return Ok(());
        }

        let identity = self.account_identity();
        if !identity.is_configured() {
            return Ok(());
        }

        let limit = self
            .config
            .account
            .max_trades_per_sync
            .max(self.config.account.max_positions_per_sync)
            .max(1_000);
        let records = self
            .trading_record_store
            .list_trading_records(&identity, limit)
            .await?;
        let applied_count = apply_ai_entry_signals(portfolio, &records.records);
        if applied_count > 0 {
            tracing::debug!(
                applied_count = applied_count,
                "portfolio positions enriched with accepted AI entry signals"
            );
        }
        Ok(())
    }

    fn account_identity(&self) -> AccountIdentity {
        AccountIdentity {
            user_address: self.config.account.user_address.clone(),
            funder_address: self.config.account.funder_address.clone(),
        }
    }

    async fn collect_search_evidence(
        &self,
        run_id: &str,
        query_plan: &SearchQueryPlan,
        sources: &[String],
    ) -> Result<SearchEvidenceBundle> {
        let mut responses = Vec::new();
        let mut attempted = 0usize;
        let mut last_error = None;

        for query in query_plan.search_queries.iter().take(4) {
            attempted += 1;
            tracing::debug!(
                run_id = %run_id,
                query_index = attempted,
                query = %query,
                sources = ?sources,
                "search query attempt started"
            );
            match self.search_provider.search(query, sources).await {
                Ok(response) => {
                    tracing::debug!(
                        run_id = %run_id,
                        query_index = attempted,
                        query = %query,
                        result_count = response.results.len(),
                        total_results = response.total_results,
                        source_statuses = ?response.source_statuses,
                        "search query attempt completed"
                    );
                    responses.push(response);
                }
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

    fn log_workflow_step(&self, run_id: &str, step: &'static str, status: &'static str) {
        if self.config.observability.debug_mode {
            tracing::info!(
                run_id = %run_id,
                step = step,
                status = status,
                "workflow step"
            );
        }
    }
}

pub async fn load_config(path: &Path) -> Result<SystemConfig> {
    let content = fs::read_to_string(path)
        .await
        .with_context(|| format!("failed to read config {}", path.display()))?;
    let mut config: SystemConfig = toml::from_str(&content)
        .with_context(|| format!("failed to parse config {}", path.display()))?;
    apply_env_overrides(&mut config);
    Ok(config)
}

fn apply_env_overrides(config: &mut SystemConfig) {
    if let Some(base_url) = first_env_value(&["OPENAI_BASE_URL", "AI_POLYMARKET_LLM_BASE_URL"]) {
        config.llm.base_url = base_url;
    }
    if let Some(model) = first_env_value(&["OPENAI_MODEL", "AI_POLYMARKET_LLM_MODEL"]) {
        config.llm.model = model;
    }
    if let Some(base_url) = env_value("AI_POLYMARKET_SEARCH_API_BASE_URL") {
        config.search_api.base_url = base_url;
    }
    if let Some(base_url) = env_value("AI_POLYMARKET_GAMMA_BASE_URL") {
        config.polymarket.gamma_base_url = base_url;
    }
    if let Some(debug_mode) = bool_env_value("AI_POLYMARKET_DEBUG") {
        config.observability.debug_mode = debug_mode;
    }
    if let Some(address) = first_env_value(&["POLYMARKET_USER_ADDRESS", "POLYMARKET_ADDRESS"]) {
        config.account.user_address = Some(address);
    }
    if let Some(address) = env_value("POLYMARKET_FUNDER") {
        config.account.funder_address = Some(address);
    }
    if let Some(base_url) = env_value("AI_POLYMARKET_DATA_API_BASE_URL") {
        config.account.data_api_base_url = base_url;
    }
    if let Some(sync_positions) = bool_env_value("AI_POLYMARKET_SYNC_ACCOUNT_ON_RUN") {
        config.account.sync_positions_on_run = sync_positions;
    }
    if let Some(directory) = env_value("AI_POLYMARKET_TRADING_RECORDS_DIR") {
        config.account.trading_records_directory = directory.into();
    }
    if let Some(value) = f64_env_value("AI_POLYMARKET_MIN_HELD_SIDE_PROBABILITY") {
        config.risk.min_held_side_probability = value;
    }
    if let Some(value) = f64_env_value("AI_POLYMARKET_MIN_HELD_POSITION_EDGE") {
        config.risk.min_held_position_edge = value;
    }
    if let Some(value) = f64_env_value("AI_POLYMARKET_MAX_PROBABILITY_DETERIORATION") {
        config.risk.max_probability_deterioration = value;
    }
}

fn first_env_value(names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| env_value(name))
}

fn env_value(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn bool_env_value(name: &str) -> Option<bool> {
    env_value(name).and_then(|value| match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    })
}

fn f64_env_value(name: &str) -> Option<f64> {
    env_value(name).and_then(|value| value.parse::<f64>().ok())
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
        .filter(|candidate| portfolio_has_market_candidate(portfolio, candidate))
        .collect::<Vec<_>>();

    select_from_viable_candidates(question, &held_viable)
        .or_else(|| select_from_viable_candidates(question, &viable))
}

fn portfolio_has_market_candidate(
    portfolio: &PortfolioSnapshot,
    candidate: &MarketCandidate,
) -> bool {
    portfolio.positions.iter().any(|position| {
        position.is_open()
            && (position.market_id == candidate.market_id
                || candidate
                    .condition_id
                    .as_deref()
                    .is_some_and(|condition_id| position.market_id == condition_id))
    })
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

fn apply_ai_entry_signals(portfolio: &mut PortfolioSnapshot, records: &[AiTradingRecord]) -> usize {
    let mut applied_count = 0usize;
    for record in records {
        applied_count += apply_ai_entry_signal(portfolio, record);
    }
    applied_count
}

fn apply_ai_entry_signal(portfolio: &mut PortfolioSnapshot, record: &AiTradingRecord) -> usize {
    if record.status != RunStatus::Completed {
        return 0;
    }

    let Some(order_request) = record.order_request.as_ref() else {
        return 0;
    };
    let accepted = record
        .order_response
        .as_ref()
        .is_some_and(|response| response.status == OrderStatus::Accepted);
    if !accepted {
        return 0;
    }

    let Some(entry_held_side_probability) =
        held_side_probability_for(&order_request.side, record.decision.probability)
    else {
        return 0;
    };
    let market_ids = record_market_ids(record, &order_request.market_id);
    let mut applied_count = 0usize;

    for position in portfolio.positions.iter_mut().filter(|position| {
        position.is_open()
            && position.side == order_request.side
            && (position.token_id == order_request.token_id
                || market_ids.contains(&position.market_id))
    }) {
        position.entry_held_side_probability = Some(entry_held_side_probability);
        position.entry_edge = record.decision.edge;
        position.entry_decision_run_id = Some(record.run_id);
        applied_count += 1;
    }

    applied_count
}

fn record_market_ids(record: &AiTradingRecord, order_market_id: &str) -> Vec<String> {
    let mut ids = Vec::<String>::new();
    push_unique_non_empty(&mut ids, record.selected_condition_id.as_deref());
    push_unique_non_empty(&mut ids, record.selected_market_id.as_deref());
    push_unique_non_empty(&mut ids, Some(order_market_id));
    ids
}

fn push_unique_non_empty(values: &mut Vec<String>, value: Option<&str>) {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };
    if !values.iter().any(|existing| existing == value) {
        values.push(value.to_string());
    }
}

fn held_side_probability_for(side: &TradeSide, yes_probability: f64) -> Option<f64> {
    if !yes_probability.is_finite() || !(0.0..=1.0).contains(&yes_probability) {
        return None;
    }

    Some(match side {
        TradeSide::Yes => yes_probability,
        TradeSide::No => 1.0 - yes_probability,
    })
}

fn final_status_for(
    decision: &TradeDecision,
    risk_result: &shared_types::RiskResult,
    order_response: Option<&OrderResponse>,
) -> RunStatus {
    if order_response.is_some_and(|response| {
        response.status == OrderStatus::Rejected || response.status == OrderStatus::Failed
    }) {
        return RunStatus::Rejected;
    }

    if matches!(
        risk_result.reason_code.as_str(),
        "position_probability_stop_loss" | "stop_loss_required"
    ) {
        return RunStatus::Rejected;
    }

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

fn build_ai_trading_record(
    audit_record: &AuditRecord,
    account: AccountIdentity,
    audit_path: String,
) -> AiTradingRecord {
    let decision_trace = build_ai_decision_trace(audit_record);
    AiTradingRecord {
        run_id: audit_record.run_id,
        created_at: audit_record.created_at,
        account,
        execution_mode: audit_record.execution_mode.clone(),
        status: audit_record.final_status.clone(),
        user_question: audit_record.user_question.clone(),
        selected_market_id: audit_record
            .selected_market
            .as_ref()
            .map(|market| market.market_id.clone()),
        selected_condition_id: audit_record
            .selected_market
            .as_ref()
            .and_then(|market| market.condition_id.clone()),
        selected_market_question: audit_record
            .selected_market
            .as_ref()
            .map(|market| market.question.clone()),
        decision: audit_record.trade_decision.clone(),
        risk_result: audit_record.risk_result.clone(),
        portfolio_snapshot: audit_record.portfolio_snapshot.clone(),
        order_request: audit_record.order_request.clone(),
        order_response: audit_record.order_response.clone(),
        audit_path,
        decision_trace: Some(decision_trace),
    }
}

fn build_ai_decision_trace(audit_record: &AuditRecord) -> AiDecisionTrace {
    let prompt_versions = audit_record
        .prompts
        .iter()
        .map(|prompt| PromptVersionSummary {
            name: prompt.name.clone(),
            version: prompt.version.clone(),
        })
        .collect::<Vec<_>>();
    let (search_keywords, search_queries, evidence_count, evidence_source_counts, oldest, newest) =
        audit_record
            .search_evidence
            .as_ref()
            .map(search_trace)
            .unwrap_or_default();
    let analysis_json = audit_record
        .llm_outputs
        .get(1)
        .and_then(extract_response_json_object);

    AiDecisionTrace {
        prompt_versions,
        llm_output_count: audit_record.llm_outputs.len(),
        search_keywords,
        search_queries,
        evidence_count,
        evidence_source_counts,
        oldest_evidence_at: oldest,
        newest_evidence_at: newest,
        timeline_summary: analysis_json
            .as_ref()
            .and_then(|value| value.get("timeline_summary"))
            .and_then(Value::as_str)
            .map(ToString::to_string),
        source_quality: analysis_json
            .as_ref()
            .and_then(|value| value.get("source_quality"))
            .and_then(Value::as_str)
            .map(ToString::to_string),
        confidence_cap_reason: analysis_json
            .as_ref()
            .and_then(|value| value.get("confidence_cap_reason"))
            .and_then(Value::as_str)
            .map(ToString::to_string),
    }
}

type SearchTrace = (
    Vec<String>,
    Vec<String>,
    usize,
    Vec<EvidenceSourceCount>,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
);

fn search_trace(search_evidence: &SearchEvidenceBundle) -> SearchTrace {
    let all_results = search_evidence.all_results();
    let mut source_counts = BTreeMap::<String, usize>::new();
    let mut oldest = None::<DateTime<Utc>>;
    let mut newest = None::<DateTime<Utc>>;

    for result in &all_results {
        *source_counts.entry(result.source.clone()).or_insert(0) += 1;
        if let Some(published_at) = result.published_at {
            oldest = Some(
                oldest
                    .map(|value| value.min(published_at))
                    .unwrap_or(published_at),
            );
            newest = Some(
                newest
                    .map(|value| value.max(published_at))
                    .unwrap_or(published_at),
            );
        }
    }

    (
        search_evidence.query_plan.keywords.clone(),
        search_evidence.query_plan.search_queries.clone(),
        all_results.len(),
        source_counts
            .into_iter()
            .map(|(source, count)| EvidenceSourceCount { source, count })
            .collect(),
        oldest,
        newest,
    )
}

fn extract_response_json_object(response: &Value) -> Option<Value> {
    let text = extract_response_text(response)?;
    let json_text = extract_json_object_text(&text).unwrap_or(text.as_str());
    serde_json::from_str::<Value>(json_text).ok()
}

fn extract_response_text(response: &Value) -> Option<String> {
    if let Some(text) = response.get("output_text").and_then(Value::as_str) {
        return Some(text.to_string());
    }
    if let Some(text) = response
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
    {
        return Some(text.to_string());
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
    (!pieces.is_empty()).then(|| pieces.join("\n"))
}

fn extract_json_object_text(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (start <= end).then(|| &text[start..=end])
}

fn build_position_outcome_records(
    snapshot: &AccountSnapshot,
    ai_records: &[AiTradingRecord],
) -> Vec<PositionOutcomeRecord> {
    snapshot
        .positions
        .iter()
        .map(|position| build_position_outcome_record(snapshot, position, ai_records))
        .collect()
}

fn build_position_outcome_record(
    snapshot: &AccountSnapshot,
    position: &AccountPositionSnapshot,
    ai_records: &[AiTradingRecord],
) -> PositionOutcomeRecord {
    let side = side_from_account_position(position);
    let total_pnl = position.realized_pnl + position.cash_pnl;
    let is_loss = total_pnl < 0.0;
    let matched_record = side
        .as_ref()
        .and_then(|side| accepted_ai_record_for_position(position, side, ai_records));
    let ai_attribution = matched_record.map(position_ai_attribution);
    let loss_reason = is_loss.then(|| loss_reason_for_position(position, ai_attribution.as_ref()));
    let learning_notes = learning_notes_for_position(position, is_loss, ai_attribution.as_ref());

    PositionOutcomeRecord {
        observed_at: snapshot.fetched_at,
        account: snapshot.identity.clone(),
        condition_id: position.condition_id.clone(),
        token_id: position.asset.clone(),
        side,
        title: position.title.clone(),
        slug: position.slug.clone(),
        size: position.size,
        average_price: position.average_price,
        current_price: position.current_price,
        initial_value: position.initial_value,
        current_value: position.current_value,
        realized_pnl: position.realized_pnl,
        cash_pnl: position.cash_pnl,
        total_pnl,
        percent_pnl: position.percent_pnl,
        is_loss,
        loss_reason,
        ai_attribution,
        learning_notes,
    }
}

fn side_from_account_position(position: &AccountPositionSnapshot) -> Option<TradeSide> {
    if let Some(outcome) = position.outcome.as_deref() {
        if outcome.eq_ignore_ascii_case("yes") {
            return Some(TradeSide::Yes);
        }
        if outcome.eq_ignore_ascii_case("no") {
            return Some(TradeSide::No);
        }
    }

    match position.outcome_index {
        Some(0) => Some(TradeSide::Yes),
        Some(1) => Some(TradeSide::No),
        _ => None,
    }
}

fn accepted_ai_record_for_position<'a>(
    position: &AccountPositionSnapshot,
    side: &TradeSide,
    records: &'a [AiTradingRecord],
) -> Option<&'a AiTradingRecord> {
    records.iter().rev().find(|record| {
        if record.status != RunStatus::Completed {
            return false;
        }
        let Some(order_request) = record.order_request.as_ref() else {
            return false;
        };
        if &order_request.side != side {
            return false;
        }
        let accepted = record
            .order_response
            .as_ref()
            .is_some_and(|response| response.status == OrderStatus::Accepted);
        if !accepted {
            return false;
        }
        if position
            .asset
            .as_deref()
            .is_some_and(|asset| asset == order_request.token_id)
        {
            return true;
        }

        let market_ids = record_market_ids(record, &order_request.market_id);
        position
            .condition_id
            .as_deref()
            .is_some_and(|condition_id| market_ids.iter().any(|id| id == condition_id))
            || position
                .slug
                .as_deref()
                .is_some_and(|slug| market_ids.iter().any(|id| id == slug))
    })
}

fn position_ai_attribution(record: &AiTradingRecord) -> PositionAiAttribution {
    PositionAiAttribution {
        run_id: record.run_id,
        created_at: record.created_at,
        selected_market_id: record.selected_market_id.clone(),
        selected_condition_id: record.selected_condition_id.clone(),
        selected_market_question: record.selected_market_question.clone(),
        action: record.decision.action.clone(),
        probability: record.decision.probability,
        confidence: record.decision.confidence,
        edge: record.decision.edge,
        reasoning: record.decision.reasoning.clone(),
        source_quality: record
            .decision_trace
            .as_ref()
            .and_then(|trace| trace.source_quality.clone()),
        confidence_cap_reason: record
            .decision_trace
            .as_ref()
            .and_then(|trace| trace.confidence_cap_reason.clone()),
        audit_path: record.audit_path.clone(),
    }
}

fn loss_reason_for_position(
    position: &AccountPositionSnapshot,
    attribution: Option<&PositionAiAttribution>,
) -> String {
    if attribution.is_none() {
        return "loss_unattributed_to_accepted_ai_entry".to_string();
    }
    if position.current_price < position.average_price {
        return "current_price_below_average_entry_price".to_string();
    }
    if position.cash_pnl < 0.0 {
        return "negative_unrealized_cash_pnl".to_string();
    }
    if position.realized_pnl < 0.0 {
        return "negative_realized_pnl".to_string();
    }
    "negative_total_pnl_reported_by_polymarket".to_string()
}

fn learning_notes_for_position(
    position: &AccountPositionSnapshot,
    is_loss: bool,
    attribution: Option<&PositionAiAttribution>,
) -> Vec<String> {
    let mut notes = Vec::new();
    if !is_loss {
        notes.push("position is not currently losing".to_string());
        return notes;
    }

    match attribution {
        Some(attribution) => {
            notes.push(format!(
                "matched accepted AI entry {}; inspect audit_path for full prompts, raw LLM output, and search evidence",
                attribution.run_id
            ));
            if attribution.confidence < 0.75 {
                notes.push(format!(
                    "entry confidence {:.2} was below the conservative 0.75 reference threshold",
                    attribution.confidence
                ));
            }
            if attribution.edge.is_none_or(|edge| edge < 0.08) {
                notes.push(format!(
                    "entry edge {} was below the conservative 0.08 reference threshold",
                    attribution
                        .edge
                        .map(|edge| format!("{edge:.4}"))
                        .unwrap_or_else(|| "missing".to_string())
                ));
            }
            if let Some(source_quality) = attribution.source_quality.as_deref() {
                if source_quality != "official" && source_quality != "strong" {
                    notes.push(format!(
                        "entry source_quality was {source_quality}; review source weighting"
                    ));
                }
            }
            if let Some(reason) = attribution.confidence_cap_reason.as_deref() {
                notes.push(format!("entry confidence cap reason: {reason}"));
            }
        }
        None => notes.push(
            "no accepted AI entry record matched this position; it may be manual, external, pre-logging, or not yet reconciled"
                .to_string(),
        ),
    }

    if position.current_price < position.average_price {
        notes.push(format!(
            "market moved against entry: average_price {:.4}, current_price {:.4}",
            position.average_price, position.current_price
        ));
    }

    notes
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use shared_types::{OrderRequest, OrderType, PositionSnapshot, TradeSide};
    use std::fs as std_fs;
    use tempfile::TempDir;
    use tokio::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::const_new(());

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
            price_updated_at: Some(chrono::Utc::now()),
            end_date: None,
            match_score: score,
            rationale: "test".to_string(),
            raw_market: json!({}),
        }
    }

    #[tokio::test]
    async fn load_config_applies_runtime_env_overrides() {
        let _guard = ENV_LOCK.lock().await;
        let env_names = [
            "OPENAI_BASE_URL",
            "OPENAI_MODEL",
            "AI_POLYMARKET_SEARCH_API_BASE_URL",
            "AI_POLYMARKET_GAMMA_BASE_URL",
            "AI_POLYMARKET_DEBUG",
            "POLYMARKET_USER_ADDRESS",
            "POLYMARKET_FUNDER",
            "AI_POLYMARKET_DATA_API_BASE_URL",
            "AI_POLYMARKET_SYNC_ACCOUNT_ON_RUN",
            "AI_POLYMARKET_TRADING_RECORDS_DIR",
            "AI_POLYMARKET_MIN_HELD_SIDE_PROBABILITY",
            "AI_POLYMARKET_MIN_HELD_POSITION_EDGE",
            "AI_POLYMARKET_MAX_PROBABILITY_DETERIORATION",
        ];
        let saved_env = env_names
            .iter()
            .map(|name| (*name, std::env::var(name).ok()))
            .collect::<Vec<_>>();

        std::env::set_var("OPENAI_BASE_URL", "http://ai-proxy.example/v1/responses");
        std::env::set_var("OPENAI_MODEL", "gpt-test");
        std::env::set_var(
            "AI_POLYMARKET_SEARCH_API_BASE_URL",
            "http://search.example:10000",
        );
        std::env::set_var("AI_POLYMARKET_GAMMA_BASE_URL", "https://gamma.example.test");
        std::env::set_var("AI_POLYMARKET_DEBUG", "true");
        std::env::set_var("POLYMARKET_USER_ADDRESS", "0xuser");
        std::env::set_var("POLYMARKET_FUNDER", "0xfunder");
        std::env::set_var(
            "AI_POLYMARKET_DATA_API_BASE_URL",
            "https://data.example.test",
        );
        std::env::set_var("AI_POLYMARKET_SYNC_ACCOUNT_ON_RUN", "true");
        std::env::set_var("AI_POLYMARKET_TRADING_RECORDS_DIR", "data/test-records");
        std::env::set_var("AI_POLYMARKET_MIN_HELD_SIDE_PROBABILITY", "0.55");
        std::env::set_var("AI_POLYMARKET_MIN_HELD_POSITION_EDGE", "0.04");
        std::env::set_var("AI_POLYMARKET_MAX_PROBABILITY_DETERIORATION", "0.07");

        let temp_dir = TempDir::new().expect("tempdir should create");
        let config_path = temp_dir.path().join("config.toml");
        let config_text =
            toml::to_string(&SystemConfig::default()).expect("config should serialize");
        std_fs::write(&config_path, config_text).expect("config should write");

        let config = load_config(&config_path).await.expect("config should load");

        assert_eq!(config.llm.base_url, "http://ai-proxy.example/v1/responses");
        assert_eq!(config.llm.model, "gpt-test");
        assert_eq!(config.search_api.base_url, "http://search.example:10000");
        assert_eq!(
            config.polymarket.gamma_base_url,
            "https://gamma.example.test"
        );
        assert!(config.observability.debug_mode);
        assert_eq!(config.account.user_address.as_deref(), Some("0xuser"));
        assert_eq!(config.account.funder_address.as_deref(), Some("0xfunder"));
        assert_eq!(
            config.account.data_api_base_url,
            "https://data.example.test"
        );
        assert!(config.account.sync_positions_on_run);
        assert_eq!(
            config.account.trading_records_directory,
            std::path::PathBuf::from("data/test-records")
        );
        assert_eq!(config.risk.min_held_side_probability, 0.55);
        assert_eq!(config.risk.min_held_position_edge, 0.04);
        assert_eq!(config.risk.max_probability_deterioration, 0.07);

        for (name, value) in saved_env {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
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
    fn accepted_ai_order_enriches_portfolio_entry_signal_by_condition_id() {
        let run_id = UserQuestion::new(
            "Will X happen?".to_string(),
            ExecutionMode::LiveTrade,
            None,
            Vec::new(),
        )
        .run_id;
        let mut portfolio = PortfolioSnapshot {
            positions: vec![PositionSnapshot {
                market_id: "0xcondition".to_string(),
                token_id: "yes-token".to_string(),
                side: TradeSide::Yes,
                size: 10.0,
                average_price: 0.60,
                current_price: 0.55,
                realized_pnl: 0.0,
                unrealized_pnl: -0.5,
                entry_held_side_probability: None,
                entry_edge: None,
                entry_decision_run_id: None,
            }],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let record = AiTradingRecord {
            run_id,
            created_at: chrono::Utc::now(),
            account: AccountIdentity {
                user_address: Some("0xabc".to_string()),
                funder_address: None,
            },
            execution_mode: ExecutionMode::LiveTrade,
            status: RunStatus::Completed,
            user_question: "Will X happen?".to_string(),
            selected_market_id: Some("gamma-market".to_string()),
            selected_condition_id: Some("0xcondition".to_string()),
            selected_market_question: Some("Will X happen?".to_string()),
            decision: TradeDecision {
                action: TradeAction::BuyYes,
                probability: 0.70,
                market_probability: Some(0.60),
                edge: Some(0.10),
                confidence: 0.90,
                reasoning: "test".to_string(),
                supporting_evidence: Vec::new(),
                opposing_evidence: Vec::new(),
            },
            risk_result: shared_types::RiskResult::allowed(
                "risk_checks_passed",
                "ok",
                Default::default(),
            ),
            portfolio_snapshot: PortfolioSnapshot::default(),
            order_request: Some(OrderRequest {
                market_id: "gamma-market".to_string(),
                token_id: "yes-token".to_string(),
                side: TradeSide::Yes,
                order_type: OrderType::Market,
                price: 0.60,
                amount: 5.0,
            }),
            order_response: Some(OrderResponse {
                status: OrderStatus::Accepted,
                exchange_order_id: Some("exchange-order".to_string()),
                message: "accepted".to_string(),
                submitted_at: chrono::Utc::now(),
            }),
            audit_path: "audit.json".to_string(),
            decision_trace: None,
        };

        let applied_count = apply_ai_entry_signals(&mut portfolio, &[record]);

        assert_eq!(applied_count, 1);
        let position = &portfolio.positions[0];
        assert_eq!(position.entry_held_side_probability, Some(0.70));
        assert_eq!(position.entry_edge, Some(0.10));
        assert_eq!(position.entry_decision_run_id, Some(run_id));
    }

    #[test]
    fn dry_run_ai_order_does_not_enrich_real_portfolio_entry_signal() {
        let mut portfolio = PortfolioSnapshot {
            positions: vec![PositionSnapshot {
                market_id: "0xcondition".to_string(),
                token_id: "yes-token".to_string(),
                side: TradeSide::Yes,
                size: 10.0,
                average_price: 0.60,
                current_price: 0.55,
                realized_pnl: 0.0,
                unrealized_pnl: -0.5,
                entry_held_side_probability: None,
                entry_edge: None,
                entry_decision_run_id: None,
            }],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let record = AiTradingRecord {
            run_id: UserQuestion::new(
                "Will X happen?".to_string(),
                ExecutionMode::DryRun,
                None,
                Vec::new(),
            )
            .run_id,
            created_at: chrono::Utc::now(),
            account: AccountIdentity {
                user_address: Some("0xabc".to_string()),
                funder_address: None,
            },
            execution_mode: ExecutionMode::DryRun,
            status: RunStatus::Completed,
            user_question: "Will X happen?".to_string(),
            selected_market_id: Some("gamma-market".to_string()),
            selected_condition_id: Some("0xcondition".to_string()),
            selected_market_question: Some("Will X happen?".to_string()),
            decision: TradeDecision {
                action: TradeAction::BuyYes,
                probability: 0.70,
                market_probability: Some(0.60),
                edge: Some(0.10),
                confidence: 0.90,
                reasoning: "test".to_string(),
                supporting_evidence: Vec::new(),
                opposing_evidence: Vec::new(),
            },
            risk_result: shared_types::RiskResult::allowed(
                "risk_checks_passed",
                "ok",
                Default::default(),
            ),
            portfolio_snapshot: PortfolioSnapshot::default(),
            order_request: Some(OrderRequest {
                market_id: "gamma-market".to_string(),
                token_id: "yes-token".to_string(),
                side: TradeSide::Yes,
                order_type: OrderType::Market,
                price: 0.60,
                amount: 5.0,
            }),
            order_response: Some(OrderResponse {
                status: OrderStatus::DryRun,
                exchange_order_id: None,
                message: "dry run".to_string(),
                submitted_at: chrono::Utc::now(),
            }),
            audit_path: "audit.json".to_string(),
            decision_trace: None,
        };

        let applied_count = apply_ai_entry_signals(&mut portfolio, &[record]);

        assert_eq!(applied_count, 0);
        assert_eq!(portfolio.positions[0].entry_held_side_probability, None);
    }

    #[test]
    fn rejected_order_response_makes_final_status_rejected() {
        let decision = decision_with(TradeAction::BuyYes, 0.7);
        let risk_result =
            shared_types::RiskResult::allowed("risk_checks_passed", "ok", Default::default());
        let order_response = OrderResponse {
            status: OrderStatus::Rejected,
            exchange_order_id: None,
            message: "executor rejected".to_string(),
            submitted_at: chrono::Utc::now(),
        };

        let status = final_status_for(&decision, &risk_result, Some(&order_response));

        assert_eq!(status, RunStatus::Rejected);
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
                entry_held_side_probability: None,
                entry_edge: None,
                entry_decision_run_id: None,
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

    #[test]
    fn held_market_is_matched_by_condition_id() {
        let portfolio = PortfolioSnapshot {
            positions: vec![PositionSnapshot {
                market_id: "0xcondition".to_string(),
                token_id: "yes".to_string(),
                side: TradeSide::Yes,
                size: 10.0,
                average_price: 0.4,
                current_price: 0.45,
                realized_pnl: 0.0,
                unrealized_pnl: 0.5,
                entry_held_side_probability: None,
                entry_edge: None,
                entry_decision_run_id: None,
            }],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let selected = select_market_candidate(
            "Will OpenAI release GPT-6 before 2027?",
            &[
                MarketCandidate {
                    market_id: "new".to_string(),
                    question: "Will OpenAI release GPT-6 before 2027?".to_string(),
                    ..candidate("new", 0.70)
                },
                MarketCandidate {
                    market_id: "gamma-id".to_string(),
                    condition_id: Some("0xcondition".to_string()),
                    question: "Will OpenAI release GPT-6 before 2027?".to_string(),
                    ..candidate("gamma-id", 0.50)
                },
            ],
            &portfolio,
        );

        assert_eq!(
            selected.expect("selected").condition_id.as_deref(),
            Some("0xcondition")
        );
    }

    #[test]
    fn losing_position_outcome_links_to_accepted_ai_entry() {
        let account = AccountIdentity {
            user_address: Some("0xabc".to_string()),
            funder_address: None,
        };
        let run_id = UserQuestion::new(
            "Will X happen?".to_string(),
            ExecutionMode::LiveTrade,
            None,
            Vec::new(),
        )
        .run_id;
        let snapshot = AccountSnapshot {
            identity: account.clone(),
            fetched_at: chrono::Utc::now(),
            positions: vec![AccountPositionSnapshot {
                proxy_wallet: Some("0xabc".to_string()),
                asset: Some("yes-token".to_string()),
                condition_id: Some("0xcondition".to_string()),
                size: 10.0,
                average_price: 0.60,
                initial_value: 6.0,
                current_price: 0.45,
                current_value: 4.5,
                realized_pnl: 0.0,
                cash_pnl: -1.5,
                percent_pnl: Some(-0.25),
                total_bought: Some(6.0),
                percent_realized_pnl: None,
                outcome: Some("Yes".to_string()),
                outcome_index: Some(0),
                title: Some("Will X happen?".to_string()),
                slug: Some("x".to_string()),
                redeemable: None,
                mergeable: None,
                negative_risk: None,
                raw: json!({}),
            }],
            recent_trades: Vec::new(),
            pnl_snapshot: shared_types::AccountPnlSnapshot {
                identity: account.clone(),
                sampled_at: chrono::Utc::now(),
                total_position_value: 4.5,
                initial_position_value: 6.0,
                unrealized_cash_pnl: -1.5,
                realized_pnl: 0.0,
                total_pnl: -1.5,
                total_bought: 6.0,
                open_position_count: 1,
                recent_trade_count: 0,
                recent_trade_notional: 0.0,
            },
            portfolio_snapshot: PortfolioSnapshot::default(),
        };
        let record = AiTradingRecord {
            run_id,
            created_at: chrono::Utc::now(),
            account,
            execution_mode: ExecutionMode::LiveTrade,
            status: RunStatus::Completed,
            user_question: "Will X happen?".to_string(),
            selected_market_id: Some("gamma-market".to_string()),
            selected_condition_id: Some("0xcondition".to_string()),
            selected_market_question: Some("Will X happen?".to_string()),
            decision: TradeDecision {
                action: TradeAction::BuyYes,
                probability: 0.72,
                market_probability: Some(0.60),
                edge: Some(0.12),
                confidence: 0.80,
                reasoning: "entry thesis".to_string(),
                supporting_evidence: Vec::new(),
                opposing_evidence: Vec::new(),
            },
            risk_result: shared_types::RiskResult::allowed(
                "risk_checks_passed",
                "ok",
                Default::default(),
            ),
            portfolio_snapshot: PortfolioSnapshot::default(),
            order_request: Some(OrderRequest {
                market_id: "gamma-market".to_string(),
                token_id: "yes-token".to_string(),
                side: TradeSide::Yes,
                order_type: OrderType::Market,
                price: 0.60,
                amount: 5.0,
            }),
            order_response: Some(OrderResponse {
                status: OrderStatus::Accepted,
                exchange_order_id: Some("exchange-order".to_string()),
                message: "accepted".to_string(),
                submitted_at: chrono::Utc::now(),
            }),
            audit_path: "audit.json".to_string(),
            decision_trace: Some(AiDecisionTrace {
                source_quality: Some("mixed".to_string()),
                confidence_cap_reason: Some("mixed sources".to_string()),
                ..Default::default()
            }),
        };

        let outcomes = build_position_outcome_records(&snapshot, &[record]);

        assert_eq!(outcomes.len(), 1);
        let outcome = &outcomes[0];
        assert!(outcome.is_loss);
        assert_eq!(
            outcome.loss_reason.as_deref(),
            Some("current_price_below_average_entry_price")
        );
        let attribution = outcome.ai_attribution.as_ref().expect("attribution");
        assert_eq!(attribution.run_id, run_id);
        assert_eq!(attribution.audit_path, "audit.json");
        assert_eq!(attribution.source_quality.as_deref(), Some("mixed"));
        assert!(outcome
            .learning_notes
            .iter()
            .any(|note| note.contains("audit_path")));
    }
}
