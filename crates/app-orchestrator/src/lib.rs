use account_client::{AccountStateProvider, PolymarketDataAccountClient};
use anyhow::{anyhow, Context, Result};
use audit_log::{AuditWriter, FileAuditWriter, FileTradingRecordStore};
use chrono::{DateTime, Utc};
use llm_core::{
    AnthropicMessagesProvider, ChatCompletionsProvider, HeuristicLlmProvider, LlmProvider,
    LlmProviderPool, OpenAiResponsesProvider, PooledBackend,
};
use market_finder::{GammaMarketFinder, MarketFinder, MarketScanFilter};
use prompt_manager::PromptManager;
use reasoning_engine::{ReasoningEngine, WeatherPromptContext};
use risk_engine::RiskEngine;
use search_client::{SearchApiClient, SearchProvider};
use slack_notifier::SlackNotifier;
use serde::Deserialize;
use serde_json::Value;
use shared_types::{
    AccountIdentity, AccountLog, AccountPnlSeries, AccountPositionSnapshot, AccountSnapshot,
    AiDecisionTrace, AiTradingRecord, AuditRecord, CleanupStatus, EvidenceCoverage,
    EvidenceSourceCount, ExecutionMode, MarketCandidate, MonitorCycleReport, MonitorMarketState,
    MonitorPositionReport, MonitorStatus, OrderResponse, OrderStatus, PortfolioSnapshot,
    PositionAiAttribution, PositionCleanupRequest, PositionCleanupResponse, PositionOutcomeRecord,
    PositionOutcomeSeries, PositionSnapshot, PromptRecord, PromptVersionSummary, RiskResult,
    RunStatus, SearchEvidenceBundle, SearchQueryPlan, SearchResult, SystemConfig, TradeAction,
    TradeDecision, TradeSide, TradingRecordList, UserQuestion, WorkflowResponse,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::fs;
use tokio::sync::{Mutex, RwLock};
use trade_engine::{
    build_exit_order_request, build_order_request, build_position_cleanup_requests,
    position_cleanup_key, ClobSignatureType, GuardedPositionCleanupEngine, GuardedTradeEngine,
    PolymarketClobTradeEngine, PolymarketCtfCleanupEngine, PositionCleanupExecutor, TradeExecutor,
};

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

/// Manually close one, several, or all currently open positions — the
/// deterministic monitor loop only exits on stop-loss/take-profit price
/// thresholds (`[monitor].ai_analysis_enabled = false` in production), so
/// this is the path for "close this now, independent of those rules."
#[derive(Clone, Debug, Deserialize)]
pub struct ManualCloseRequest {
    /// Positions to close, identified by condition_id (matches
    /// `AccountPositionSnapshot::condition_id`). Ignored if `close_all` is true.
    #[serde(default)]
    pub condition_ids: Vec<String>,
    /// Close every currently open position, ignoring `condition_ids`.
    #[serde(default)]
    pub close_all: bool,
    /// Fraction of each position's held size to sell, in (0, 1]. Defaults to
    /// 1.0 (full close) when omitted.
    #[serde(default)]
    pub exit_fraction: Option<f64>,
    /// Defaults to DryRun when omitted (safe default, mirrors `RunRequest`) —
    /// must be explicitly set to LiveTrade to place a real order.
    #[serde(default)]
    pub execution_mode: Option<ExecutionMode>,
    /// Must be true or the request is rejected outright — a deliberate
    /// confirmation gate given this can execute real trades, especially
    /// `close_all`.
    #[serde(default)]
    pub confirm: bool,
}

/// Manually trigger the redeem/merge cleanup flow for one, several, or all
/// currently held positions that are closed, expired, redeemable, or
/// mergeable — rather than waiting for the next automated monitor cycle
/// (which runs cleanup under `[cleanup].execution_mode`, currently
/// `dry_run` in production).
#[derive(Clone, Debug, Deserialize)]
pub struct ManualCleanupRequest {
    /// Positions to clean up, identified by condition_id (matches
    /// `AccountPositionSnapshot::condition_id`). Ignored if `cleanup_all` is true.
    #[serde(default)]
    pub condition_ids: Vec<String>,
    /// Run cleanup for every currently held position that needs it, ignoring
    /// `condition_ids`.
    #[serde(default)]
    pub cleanup_all: bool,
    /// Defaults to DryRun when omitted (safe default, mirrors
    /// `ManualCloseRequest`) — must be explicitly set to LiveTrade to submit
    /// a real on-chain redeem/merge transaction.
    #[serde(default)]
    pub execution_mode: Option<ExecutionMode>,
    /// Must be true or the request is rejected outright — a deliberate
    /// confirmation gate given this can submit real on-chain transactions,
    /// especially `cleanup_all`.
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Clone)]
pub struct TradingAgent {
    config: SystemConfig,
    reasoning_engine: ReasoningEngine,
    /// Optional stronger model used to independently re-judge markets the cheap
    /// primary flags as potentially tradable (cascade). None = disabled.
    escalation_engine: Option<ReasoningEngine>,
    /// Ordered chain of pre-screeners (`[[llm.pre_screeners]]`) that must all
    /// agree with each other and with `reasoning_engine` before the escalation
    /// cascade above even runs. Empty = today's single-screener behavior,
    /// unchanged. Each entry is a bare provider (never pooled/fallback-wrapped)
    /// so any failure is fail-closed. See `run_with_pinned_market`'s
    /// pre-screener gate.
    pre_screener_engines: Vec<ReasoningEngine>,
    search_provider: Arc<dyn SearchProvider>,
    market_finder: Arc<dyn MarketFinder>,
    risk_engine: RiskEngine,
    trade_executor: Arc<dyn TradeExecutor>,
    cleanup_executor: Arc<dyn PositionCleanupExecutor>,
    audit_writer: Arc<dyn AuditWriter>,
    account_provider: Arc<dyn AccountStateProvider>,
    trading_record_store: FileTradingRecordStore,
    /// Serializes the risk-evaluation → order-execution → record tail across
    /// concurrent runs sharing this agent, so two order-executing runs cannot
    /// race through the risk gate at the same instant.
    execution_lock: Arc<tokio::sync::Mutex<()>>,
    monitor_lock: Arc<Mutex<()>>,
    scanner_lock: Arc<Mutex<()>>,
    last_monitor_report: Arc<RwLock<Option<MonitorCycleReport>>>,
    /// Caches condition_id -> Gamma market_id recoveries (see
    /// `recover_market_id_for_condition`) so a held position whose market has
    /// fallen out of public-search only needs one trading-record history scan,
    /// not one per monitor cycle for as long as it's held.
    condition_market_id_cache: Arc<Mutex<BTreeMap<String, String>>>,
    /// Caches condition_id -> Gamma tag_ids recovered from trading-record
    /// history (see `recover_entry_source_tag_ids`) — the tags a held
    /// position's market was actually entered under, since the monitor's
    /// own market re-match never carries them (confirmed live 2026-07-27).
    /// Same one-scan-per-condition-id amortization as `condition_market_id_cache`.
    entry_source_tag_ids_cache: Arc<Mutex<BTreeMap<String, Vec<i64>>>>,
    /// Tracks consecutive no-fill deterministic stop-loss/take-profit exit
    /// attempts per held position (keyed by `position_cleanup_key`), so a
    /// position whose exit order keeps coming back unfilled (e.g. a FAK sell
    /// with no counterparty right after a match resolves) backs off instead
    /// of hammering the exchange and Slack with an identical retry every
    /// 5-minute monitor cycle forever. See `exit_retry_allowed`/
    /// `record_forced_exit_attempt`. Manual closes always bypass this.
    exit_retry_backoff: Arc<Mutex<BTreeMap<String, ExitRetryState>>>,
    /// Loss fraction at the last LLM stop-loss review per held position
    /// (keyed by `position_cleanup_key`), for positions tagged in
    /// `monitor.stop_loss_llm_review_tag_ids`. Prevents re-invoking the LLM
    /// every 5-minute monitor cycle for a position sitting in an unchanged
    /// situation — see `should_review_stop_loss_with_llm`.
    stop_loss_review_state: Arc<Mutex<BTreeMap<String, f64>>>,
    slack_notifier: SlackNotifier,
}

#[derive(Clone, Debug)]
struct ExitRetryState {
    consecutive_no_fill: u32,
    next_retry_at: DateTime<Utc>,
}

/// Minutes to wait before the next automatic stop-loss/take-profit exit
/// retry, indexed by how many consecutive attempts in a row have found no
/// fill. Confirmed live (2026-07-23): a FAK exit on an illiquid, just-resolved
/// market can keep returning zero-fill every single 5-minute monitor cycle
/// indefinitely. Backing off (rather than giving up automatic retries
/// entirely) keeps the safety net — an exit is still attempted periodically
/// in case liquidity returns — while sparing the exchange and Slack from
/// useless rapid-fire repeats.
const EXIT_RETRY_BACKOFF_MINUTES: &[i64] = &[15, 30, 60, 120, 240];

fn exit_retry_backoff_minutes(consecutive_no_fill: u32) -> i64 {
    let index = (consecutive_no_fill as usize)
        .saturating_sub(1)
        .min(EXIT_RETRY_BACKOFF_MINUTES.len() - 1);
    EXIT_RETRY_BACKOFF_MINUTES[index]
}

/// Whether `notes` records a deterministic stop-loss/take-profit trigger
/// (the exact strings `monitor_stop_loss_reason`/`monitor_take_profit_reason`
/// produce) rather than an AI-driven or manual sell decision — only these
/// recur identically every cycle for as long as a position stays open and
/// unfilled, so only these are eligible for retry backoff.
fn notes_indicate_forced_risk_exit(notes: &[String]) -> bool {
    notes
        .iter()
        .any(|note| note.starts_with("stop_loss_triggered=true") || note.starts_with("take_profit_triggered=true"))
}

/// How many recent PnL-trend samples to scan when locating today's baseline for
/// the daily realized-PnL breaker. Comfortably covers a day of frequent runs.
const DAILY_PNL_HISTORY_LIMIT: usize = 5_000;

/// How many recent trading records to scan when recovering the Gamma market_id
/// for a held position whose market has fallen out of Polymarket's
/// public-search index. Comfortably covers weeks of monitor-cycle volume.
const MARKET_ID_RECOVERY_HISTORY_LIMIT: usize = 20_000;

impl TradingAgent {
    pub fn from_config(config: SystemConfig) -> Result<Self> {
        tracing::debug!(
            debug_mode = config.observability.debug_mode,
            llm_provider = %config.llm.provider,
            llm_fallback_count = config.llm.fallback.len(),
            search_api_base_url = %config.search_api.base_url,
            gamma_base_url = %config.polymarket.gamma_base_url,
            audit_directory = %config.audit.directory.display(),
            account_user_address = %redact_optional_address(config.account.user_address.as_deref()),
            account_funder_address = %redact_optional_address(config.account.funder_address.as_deref()),
            account_sync_positions_on_run = config.account.sync_positions_on_run,
            account_trading_records_directory = %config.account.trading_records_directory.display(),
            max_single_order_amount = config.risk.max_single_order_amount,
            max_market_exposure = config.risk.max_market_exposure,
            max_total_exposure = config.risk.max_total_exposure,
            max_open_markets = config.risk.max_open_markets,
            allow_live_trading = config.risk.allow_live_trading,
            monitor_enabled = config.monitor.enabled,
            monitor_ai_analysis_enabled = config.monitor.ai_analysis_enabled,
            monitor_interval_seconds = config.monitor.interval_seconds,
            cleanup_enabled = config.cleanup.enabled,
            cleanup_provider = %config.cleanup.provider,
            cleanup_execution_mode = ?config.cleanup.execution_mode,
            cleanup_allow_live = config.cleanup.allow_live_cleanup,
            "building trading agent from config"
        );
        let prompt_manager = PromptManager::new(config.prompts.directory.clone());
        let llm_provider = build_llm_provider(&config)?;
        let reasoning_engine = ReasoningEngine::new(prompt_manager, llm_provider);
        // Ordered pre-screener chain from [[llm.pre_screeners]] (empty by
        // default). Each stage is built as a BARE provider — deliberately not
        // routed through build_llm_provider's LlmProviderPool/fallback path —
        // so any stage failure is a real failure, not silently absorbed by a
        // fallback backend. That's what makes the chain fail-closed.
        let pre_screener_engines: Vec<ReasoningEngine> = config
            .llm
            .pre_screeners
            .iter()
            .enumerate()
            .map(|(index, stage)| {
                let backend = build_pooled_backend(
                    &stage.provider,
                    &stage.model,
                    stage.reasoning_effort.clone(),
                    stage.api_key_env.clone(),
                    stage.base_url.clone(),
                    false, // pre-screeners are never web_search stages
                )
                .with_context(|| format!("failed to build pre-screener stage #{}", index + 1))?
                .provider; // bare provider — stage.fallback is deliberately never read
                Ok::<ReasoningEngine, anyhow::Error>(ReasoningEngine::new(
                    PromptManager::new(config.prompts.directory.clone()),
                    backend,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        tracing::info!(
            pre_screener_count = pre_screener_engines.len(),
            "pre-screener chain configured"
        );
        // Optional cascade: build the stronger escalation engine from
        // [llm.escalation]. It reuses the same prompts; only the model differs.
        let escalation_engine = match &config.llm.escalation {
            Some(escalation) => {
                let mut escalation_backends = Vec::with_capacity(1 + escalation.fallback.len());
                escalation_backends.push(
                    build_pooled_backend(
                        &escalation.provider,
                        &escalation.model,
                        escalation.reasoning_effort.clone(),
                        escalation.api_key_env.clone(),
                        escalation.base_url.clone(),
                        escalation.web_search,
                    )
                    .context("failed to build primary LLM escalation backend")?,
                );
                for (index, fallback) in escalation.fallback.iter().enumerate() {
                    escalation_backends.push(
                        build_pooled_backend(
                            &fallback.provider,
                            &fallback.model,
                            fallback.reasoning_effort.clone(),
                            fallback.api_key_env.clone(),
                            fallback.base_url.clone(),
                            fallback.web_search,
                        )
                        .with_context(|| {
                            format!("failed to build LLM escalation fallback backend #{}", index + 1)
                        })?,
                    );
                }
                let escalation_fallback_count = escalation.fallback.len();
                let backend: Arc<dyn LlmProvider> = if escalation_backends.len() == 1 {
                    escalation_backends
                        .pop()
                        .expect("pool has exactly one backend")
                        .provider
                } else {
                    Arc::new(LlmProviderPool::new(escalation_backends)?)
                };
                tracing::info!(
                    escalation_provider = %escalation.provider,
                    escalation_model = %escalation.model,
                    escalation_fallback_count,
                    "cascade enabled: escalation backend built"
                );
                Some(
                    ReasoningEngine::new(
                        PromptManager::new(config.prompts.directory.clone()),
                        backend,
                    )
                    // The judge is told to actively web_search; the backend forces
                    // tool_choice=required so it really runs a live search.
                    .with_web_search(escalation.web_search)
                    // The judge only fires for candidates that already cleared
                    // the primary screen (cost-bounded), so it can afford more
                    // evidence items and the full crawled document text
                    // instead of the primary's short summary.
                    .with_evidence_limit(30)
                    .with_full_content(true),
                )
            }
            None => None,
        };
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
        let trade_executor = build_trade_executor(&config)?;
        let cleanup_executor = build_cleanup_executor(&config)?;
        let audit_writer = Arc::new(FileAuditWriter::new(config.audit.directory.clone()));
        let account_provider = Arc::new(PolymarketDataAccountClient::new(
            config.account.data_api_base_url.clone(),
            Duration::from_secs(config.account.timeout_seconds),
            // Data API is always external (unlike the internal search API sidecar),
            // so it must always follow any configured proxy rather than bypass it.
            false,
        )?);
        let trading_record_store =
            FileTradingRecordStore::new(config.account.trading_records_directory.clone());
        let slack_notifier =
            SlackNotifier::new(env_value(&config.notifications.slack_webhook_url_env));

        Ok(Self {
            config,
            reasoning_engine,
            escalation_engine,
            pre_screener_engines,
            search_provider,
            market_finder,
            risk_engine,
            trade_executor,
            cleanup_executor,
            audit_writer,
            account_provider,
            trading_record_store,
            execution_lock: Arc::new(tokio::sync::Mutex::new(())),
            monitor_lock: Arc::new(Mutex::new(())),
            scanner_lock: Arc::new(Mutex::new(())),
            last_monitor_report: Arc::new(RwLock::new(None)),
            condition_market_id_cache: Arc::new(Mutex::new(BTreeMap::new())),
            entry_source_tag_ids_cache: Arc::new(Mutex::new(BTreeMap::new())),
            exit_retry_backoff: Arc::new(Mutex::new(BTreeMap::new())),
            stop_loss_review_state: Arc::new(Mutex::new(BTreeMap::new())),
            slack_notifier,
        })
    }

    /// `Some(next_retry_at)` if a deterministic stop-loss/take-profit exit for
    /// `key` is still in its post-no-fill backoff window; `None` if it's
    /// clear to attempt now (including positions never attempted before).
    async fn exit_retry_allowed(&self, key: &str) -> Option<DateTime<Utc>> {
        let map = self.exit_retry_backoff.lock().await;
        match map.get(key) {
            Some(state) if Utc::now() < state.next_retry_at => Some(state.next_retry_at),
            _ => None,
        }
    }

    /// Record the outcome of an attempted deterministic stop-loss/take-profit
    /// exit for `key`. Only a genuine exchange-confirmed outcome moves the
    /// backoff: `Accepted` (a real fill) clears it entirely, and `Rejected`
    /// (the exchange responded with no fill — the liquidity problem this
    /// backoff exists for) extends it. `Failed` — a technical/execution-level
    /// error (network, auth, proxy) rather than an exchange response about
    /// liquidity — is left untouched, so a transient infra hiccup neither
    /// starts nor extends a backoff and the very next cycle retries
    /// immediately, same as before this mechanism existed. `DryRun` never
    /// reaches here in live trading but is inert for the same reason.
    async fn record_forced_exit_attempt(&self, key: &str, status: OrderStatus) {
        match status {
            OrderStatus::Accepted => {
                self.exit_retry_backoff.lock().await.remove(key);
                // A real fill means this position is gone; clear its stop-loss
                // review checkpoint too so a future position reusing the same
                // key (e.g. a new position on the same market) starts fresh
                // instead of inheriting a stale loss-fraction checkpoint.
                self.stop_loss_review_state.lock().await.remove(key);
            }
            OrderStatus::Rejected => {
                let mut map = self.exit_retry_backoff.lock().await;
                let entry = map.entry(key.to_string()).or_insert(ExitRetryState {
                    consecutive_no_fill: 0,
                    next_retry_at: Utc::now(),
                });
                entry.consecutive_no_fill += 1;
                entry.next_retry_at = Utc::now()
                    + chrono::Duration::minutes(exit_retry_backoff_minutes(entry.consecutive_no_fill));
            }
            OrderStatus::Failed | OrderStatus::DryRun => {}
        }
    }

    /// Whether to actually invoke the LLM stop-loss review for `key` right
    /// now, given its current loss fraction — `true` (and records the
    /// checkpoint) the first time a position enters review, or once its loss
    /// has worsened by `stop_loss_llm_review_min_move_fraction` since the
    /// last review; `false` otherwise, so an unchanged situation isn't
    /// re-submitted to the LLM every 5-minute monitor cycle. Thin async
    /// wrapper over `should_review_stop_loss` (the pure, directly-testable
    /// logic) around the shared state lock.
    async fn should_review_stop_loss_with_llm(&self, key: &str, current_loss_fraction: f64) -> bool {
        let min_move = self.config.monitor.stop_loss_llm_review_min_move_fraction;
        let map = self.stop_loss_review_state.lock().await;
        should_review_stop_loss(&map, key, current_loss_fraction, min_move)
    }

    /// Records that a stop-loss review for `key` actually completed — call
    /// only after the LLM/search work succeeds, never before attempting it.
    /// See `should_review_stop_loss`'s doc comment for the incident that
    /// requires this ordering.
    async fn record_stop_loss_review_completed(&self, key: &str, loss_fraction_at_review: f64) {
        self.stop_loss_review_state
            .lock()
            .await
            .insert(key.to_string(), loss_fraction_at_review);
    }

    /// Runs the actual stop-loss review (fresh search + LLM judgment) for a
    /// position in the soft-to-hard band. Returns `Err` on any LLM/search
    /// failure — callers must not treat that as "reviewed" (see
    /// `should_review_stop_loss`'s doc comment) and must fail safe (force
    /// the exit) rather than silently hold an unprotected position.
    #[allow(clippy::too_many_arguments)]
    async fn run_stop_loss_review(
        &self,
        selected_market: &MarketCandidate,
        question: &str,
        cycle_id: uuid::Uuid,
        account_position: &AccountPositionSnapshot,
        position: &PositionSnapshot,
    ) -> Result<(
        TradeDecision,
        PromptRecord,
        Value,
        PromptRecord,
        Value,
        SearchEvidenceBundle,
    )> {
        let resolution_context = weather_resolution_context(selected_market);
        let (query_plan, search_prompt, search_raw) = self
            .reasoning_engine
            .build_market_search_plan(
                &selected_market.market_id,
                question,
                is_weather_market(selected_market).then_some(WeatherPromptContext {
                    resolution_context: resolution_context.as_deref(),
                }),
            )
            .await?;
        let evidence = self
            .collect_search_evidence(
                &cycle_id.to_string(),
                &query_plan,
                &self.config.search_api.default_sources,
                build_weather_hint(selected_market).as_ref(),
            )
            .await?;
        let all_results = evidence.all_results();
        let position_context =
            position_context_for_monitor(account_position, position, &self.config.risk, true);
        let (ai_decision, analysis_prompt, analysis_raw) = self
            .reasoning_engine
            .analyze_position_evidence(
                question,
                Some(selected_market),
                &all_results,
                &position_context,
            )
            .await?;
        Ok((
            ai_decision,
            search_prompt,
            search_raw,
            analysis_prompt,
            analysis_raw,
            evidence,
        ))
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

    /// Estimate today's realized PnL as the change in cumulative realized PnL
    /// since the first PnL sample recorded today (UTC). Returns 0.0 on the first
    /// observation of the day (no baseline yet). This feeds the `max_daily_loss`
    /// circuit breaker.
    ///
    /// `current_realized_pnl` is reconciled from full trade history (see
    /// `realized_pnl_from_trade_history` in `account-client`), so it correctly
    /// includes realized gains/losses from positions that fully closed today —
    /// it does not rely on Polymarket's `/positions` endpoint, which drops a
    /// position (and its `realizedPnl`) entirely once it is fully exited.
    async fn compute_daily_realized_pnl(&self, current_realized_pnl: f64) -> Result<f64> {
        if !current_realized_pnl.is_finite() {
            return Ok(0.0);
        }
        let series = self
            .trading_record_store
            .list_pnl_trend(&self.account_identity(), DAILY_PNL_HISTORY_LIMIT)
            .await?;
        let day_start = Utc::now()
            .date_naive()
            .and_hms_opt(0, 0, 0)
            .expect("midnight is a valid time")
            .and_utc();
        // `points` are chronological ascending; take the earliest sample today.
        let baseline = series
            .points
            .iter()
            .find(|point| point.sampled_at >= day_start)
            .map(|point| point.realized_pnl)
            .filter(|value| value.is_finite());
        Ok(match baseline {
            Some(baseline_realized) => current_realized_pnl - baseline_realized,
            None => 0.0,
        })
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

    pub async fn monitor_status(&self) -> MonitorStatus {
        MonitorStatus {
            enabled: self.config.monitor.enabled,
            interval_seconds: self.config.monitor.interval_seconds,
            execution_mode: self.config.monitor.execution_mode.clone(),
            max_positions_per_cycle: self.config.monitor.max_positions_per_cycle,
            ai_analysis_enabled: self.config.monitor.ai_analysis_enabled,
            last_report: self.last_monitor_report.read().await.clone(),
        }
    }

    pub fn monitor_enabled(&self) -> bool {
        self.config.monitor.enabled
    }

    pub async fn run_monitor_loop(self: Arc<Self>) {
        if !self.monitor_enabled() {
            return;
        }
        let interval_seconds = self.config.monitor.interval_seconds.max(30);
        tracing::info!(
            interval_seconds = interval_seconds,
            execution_mode = ?self.config.monitor.execution_mode,
            "position monitor loop started"
        );

        loop {
            if let Err(error) = self.run_monitor_cycle().await {
                tracing::error!(error = %format!("{error:#}"), "position monitor cycle failed");
            }
            tokio::time::sleep(Duration::from_secs(interval_seconds)).await;
        }
    }

    pub fn scanner_enabled(&self) -> bool {
        self.config.scanner.enabled
    }

    /// Opportunity scanner loop: every `interval_seconds`, if the account is not
    /// saturated (open markets < max_open_markets), pull a broad universe of
    /// active, liquid, near-term markets, randomly sample a handful, and run the
    /// full analysis+trade pipeline on each. Random sampling (not top-N) means
    /// each round covers different markets, so a mispriced market is eventually
    /// found instead of re-checking the same most-popular markets forever.
    pub async fn run_scanner_loop(self: Arc<Self>) {
        if !self.scanner_enabled() {
            return;
        }
        let interval_seconds = self.config.scanner.interval_seconds.max(60);
        tracing::info!(
            interval_seconds = interval_seconds,
            execution_mode = ?self.config.scanner.execution_mode,
            sample_size = self.config.scanner.sample_size,
            min_liquidity = self.config.scanner.min_liquidity,
            "opportunity scanner loop started"
        );

        loop {
            if let Err(error) = self.run_scanner_cycle().await {
                tracing::error!(error = %format!("{error:#}"), "opportunity scanner cycle failed");
            }
            tokio::time::sleep(Duration::from_secs(interval_seconds)).await;
        }
    }

    pub async fn run_scanner_cycle(&self) -> Result<()> {
        let _scanner_guard = self
            .scanner_lock
            .try_lock()
            .map_err(|_| anyhow!("opportunity scanner cycle is already running"))?;
        let execution_mode = self.config.scanner.execution_mode.clone();
        let cycle_id = uuid::Uuid::new_v4();

        // Saturation guard: skip the whole round if all position slots are used.
        let (_, portfolio) = self
            .resolve_portfolio_snapshot(&execution_mode, None)
            .await
            .context("scanner: failed to load portfolio for saturation check")?;
        let open_markets = portfolio.open_market_count();
        if open_markets >= self.config.risk.max_open_markets {
            tracing::info!(
                cycle_id = %cycle_id,
                open_markets = open_markets,
                max_open_markets = self.config.risk.max_open_markets,
                "scanner cycle skipped: position slots saturated"
            );
            return Ok(());
        }

        let now = Utc::now();
        let filter = MarketScanFilter {
            min_liquidity: self.config.scanner.min_liquidity,
            // Skip markets closing sooner than min_close_seconds (near-close
            // markets face a stricter edge bar and almost never clear it), so
            // sampling is spent on markets that can reach the normal threshold.
            close_after: now
                + chrono::Duration::seconds(self.config.scanner.min_close_seconds as i64),
            close_before: now
                + chrono::Duration::seconds(self.config.scanner.close_within_seconds as i64),
            limit: self.config.scanner.universe_limit,
            tag_ids: self.config.scanner.include_tag_ids.clone(),
        };
        let raw_universe = self
            .market_finder
            .list_markets(&filter)
            .await
            .context("scanner: failed to list market universe")?;
        // Drop effectively-resolved markets (a side already priced at an extreme)
        // BEFORE sampling. These clear no edge — the risk layer would reject any
        // order and the model correctly returns no_trade — so sampling them just
        // burns LLM calls. Filtering here focuses each cycle on genuinely
        // uncertain markets where a real edge can exist. Bounds match the
        // effectively-resolved guard (yes_price <= 0.05 or >= 0.95). Markets with
        // no usable price are also skipped since they cannot be priced or traded.
        let raw_count = raw_universe.len();
        let priced: Vec<_> = raw_universe
            .into_iter()
            .filter(|market| is_tradable_scanner_price(market.yes_price))
            .collect();
        let dropped_extreme = raw_count - priced.len();
        let evidence_capable: Vec<_> = priced
            .into_iter()
            .filter(|market| !is_evidence_starved_category(&market.question))
            .collect();
        let dropped_evidence_starved = raw_count - dropped_extreme - evidence_capable.len();
        // Drop the single-fixture "Will <Team> win on <date>?" template: see
        // `is_single_match_win_on_date_market` for why (confirmed root cause of
        // three unprotected 99.9-100% losses). This is a narrow, confirmed
        // pattern, not a blanket sports/category exclusion.
        let resolution_safe: Vec<_> = evidence_capable
            .into_iter()
            .filter(|market| !is_single_match_win_on_date_market(&market.question))
            .collect();
        let dropped_resolution_fragile =
            raw_count - dropped_extreme - dropped_evidence_starved - resolution_safe.len();
        // Drop markets where a position is already held BEFORE sampling: risk's
        // one-entry-per-market rule (no averaging up or down) rejects these
        // unconditionally at the very end of the pipeline, so sampling one just
        // burns a full search+screen(+judge-escalation) call on a guaranteed
        // reject. Checked here instead of relying on that final risk gate.
        let universe: Vec<_> = resolution_safe
            .into_iter()
            .filter(|market| !candidate_market_is_already_held(market, &portfolio))
            .collect();
        let dropped_already_held = raw_count
            - dropped_extreme
            - dropped_evidence_starved
            - dropped_resolution_fragile
            - universe.len();
        // Bias sampling toward markets with a recent decisive move: a market whose
        // price moved materially in the last day usually just absorbed a decisive
        // fact (a result, an official announcement), which is exactly where a
        // "winning side is underpriced" edge appears before the book fully
        // re-prices. Take movers first, then fill the rest randomly so calm cycles
        // still get full coverage.
        let sample_size = self.config.scanner.sample_size;
        let (mut movers, others): (Vec<_>, Vec<_>) = universe
            .iter()
            .cloned()
            .partition(|market| market_movement_score(market) >= SCANNER_FRESH_MOVE_THRESHOLD);
        let movers_count = movers.len();
        let sample = if movers_count >= sample_size {
            sample_markets(&movers, sample_size)
        } else {
            let mut filled = sample_markets(&others, sample_size - movers_count);
            movers.append(&mut filled);
            movers
        };
        tracing::info!(
            cycle_id = %cycle_id,
            open_markets = open_markets,
            universe = universe.len(),
            dropped_extreme = dropped_extreme,
            dropped_evidence_starved = dropped_evidence_starved,
            dropped_resolution_fragile = dropped_resolution_fragile,
            dropped_already_held = dropped_already_held,
            fresh_movers = movers_count,
            sampled = sample.len(),
            "scanner cycle started"
        );

        let mut analyzed = 0usize;
        let mut orders_placed = 0usize;
        for candidate in sample {
            let request = RunRequest {
                question: candidate.question.clone(),
                execution_mode: Some(execution_mode.clone()),
                max_order_amount: Some(self.config.scanner.max_order_amount),
                search_sources: None,
                portfolio_snapshot: None,
            };
            // Pin the sampled market so the pipeline analyzes THIS market rather
            // than re-running the finder (which can mismatch an ambiguous question
            // to a different market).
            match self
                .run_with_pinned_market(request, Some(candidate.clone()))
                .await
            {
                Ok(response) => {
                    analyzed += 1;
                    let placed = response
                        .order_response
                        .as_ref()
                        .is_some_and(|order| matches!(order.status, OrderStatus::Accepted));
                    if placed {
                        orders_placed += 1;
                    }
                    tracing::info!(
                        cycle_id = %cycle_id,
                        market = %candidate.question,
                        action = ?response.decision.action,
                        risk = %response.risk_result.reason_code,
                        order_placed = placed,
                        "scanner analyzed market"
                    );
                }
                Err(error) => {
                    tracing::warn!(
                        cycle_id = %cycle_id,
                        market = %candidate.question,
                        error = %format!("{error:#}"),
                        "scanner market analysis failed; continuing"
                    );
                }
            }
        }

        tracing::info!(
            cycle_id = %cycle_id,
            analyzed = analyzed,
            orders_placed = orders_placed,
            "scanner cycle completed"
        );
        Ok(())
    }

    pub async fn run_monitor_cycle(&self) -> Result<MonitorCycleReport> {
        let _monitor_guard = self
            .monitor_lock
            .try_lock()
            .map_err(|_| anyhow!("position monitor cycle is already running"))?;
        let started_at = Utc::now();
        let cycle_id = uuid::Uuid::new_v4();
        let execution_mode = self.config.monitor.execution_mode.clone();
        tracing::info!(
            cycle_id = %cycle_id,
            execution_mode = ?execution_mode,
            "position monitor cycle started"
        );

        let snapshot = self
            .sync_account_snapshot()
            .await
            .context("failed to sync account snapshot for monitor cycle")?;
        let cleanup_execution_mode = self.config.cleanup.execution_mode.clone();
        let cleanup_results = self
            .run_cleanup_cycle(&snapshot, &cleanup_execution_mode)
            .await
            .context("failed to run position cleanup cycle")?;
        let mut reports = Vec::new();
        let max_positions = self.config.monitor.max_positions_per_cycle.max(1);

        for position in snapshot.positions.iter().take(max_positions) {
            let cleanup_result = cleanup_results
                .get(&position_cleanup_key(position))
                .cloned();
            match self
                .monitor_position(
                    cycle_id,
                    &snapshot,
                    position,
                    &execution_mode,
                    cleanup_result,
                    None,
                )
                .await
            {
                Ok(report) => reports.push(report),
                Err(error) => {
                    tracing::error!(
                        cycle_id = %cycle_id,
                        token_id = ?position.asset,
                        condition_id = ?position.condition_id,
                        error = %format!("{error:#}"),
                        "failed to monitor held position"
                    );
                    reports.push(failed_monitor_position_report(
                        position,
                        format!("monitor_position_failed: {error:#}"),
                        self.config.risk.clone(),
                    ));
                }
            }
        }

        let generated_orders = reports
            .iter()
            .filter(|report| report.order_request.is_some())
            .count();
        let cleanup_required = reports
            .iter()
            .filter(|report| report.cleanup_required)
            .count();
        let report = MonitorCycleReport {
            cycle_id,
            started_at,
            completed_at: Utc::now(),
            execution_mode,
            account: snapshot.identity.clone(),
            scanned_positions: reports.len(),
            generated_orders,
            cleanup_required,
            reports,
        };
        *self.last_monitor_report.write().await = Some(report.clone());
        tracing::info!(
            cycle_id = %cycle_id,
            scanned_positions = report.scanned_positions,
            generated_orders = report.generated_orders,
            cleanup_required = report.cleanup_required,
            "position monitor cycle completed"
        );

        Ok(report)
    }

    /// Manually close one, several, or all currently open positions,
    /// independent of the deterministic stop-loss/take-profit rules
    /// `run_monitor_cycle` applies automatically. Reuses `monitor_position`'s
    /// market-resolution, risk-evaluation (`evaluate_exit`), order-execution,
    /// and audit-trail machinery verbatim — the only new behavior is how the
    /// exit decision gets triggered (see `forced_exit_fraction`).
    pub async fn close_positions(
        &self,
        request: ManualCloseRequest,
    ) -> Result<Vec<MonitorPositionReport>> {
        if !request.confirm {
            return Err(anyhow!("confirm must be true to close positions"));
        }
        let exit_fraction = request.exit_fraction.unwrap_or(1.0);
        if !(exit_fraction > 0.0 && exit_fraction <= 1.0) {
            return Err(anyhow!("exit_fraction must be in (0, 1]"));
        }
        let execution_mode = request.execution_mode.unwrap_or(ExecutionMode::DryRun);
        let cycle_id = uuid::Uuid::new_v4();

        let snapshot = self
            .load_account_snapshot()
            .await
            .context("failed to load account snapshot for manual close")?;
        let targets: Vec<&AccountPositionSnapshot> = if request.close_all {
            snapshot.positions.iter().collect()
        } else {
            snapshot
                .positions
                .iter()
                .filter(|position| {
                    position
                        .condition_id
                        .as_deref()
                        .is_some_and(|id| request.condition_ids.iter().any(|target| target == id))
                })
                .collect()
        };
        if targets.is_empty() {
            return Err(anyhow!(
                "no matching open positions found for the requested target(s)"
            ));
        }

        tracing::info!(
            cycle_id = %cycle_id,
            close_all = request.close_all,
            condition_ids = ?request.condition_ids,
            exit_fraction = exit_fraction,
            execution_mode = ?execution_mode,
            target_count = targets.len(),
            "manual position close requested"
        );

        let mut reports = Vec::with_capacity(targets.len());
        for account_position in targets {
            let report = self
                .monitor_position(
                    cycle_id,
                    &snapshot,
                    account_position,
                    &execution_mode,
                    None,
                    Some(exit_fraction),
                )
                .await?;
            reports.push(report);
        }

        Ok(reports)
    }

    pub async fn run_cleanup(
        &self,
        request: ManualCleanupRequest,
    ) -> Result<Vec<MonitorPositionReport>> {
        if !request.confirm {
            return Err(anyhow!("confirm must be true to run cleanup"));
        }
        if !request.cleanup_all && request.condition_ids.is_empty() {
            return Err(anyhow!(
                "condition_ids must be provided unless cleanup_all is true"
            ));
        }
        let execution_mode = request.execution_mode.unwrap_or(ExecutionMode::DryRun);
        let cycle_id = uuid::Uuid::new_v4();

        let snapshot = self
            .load_account_snapshot()
            .await
            .context("failed to load account snapshot for manual cleanup")?;
        let targets: Vec<AccountPositionSnapshot> = if request.cleanup_all {
            snapshot.positions.clone()
        } else {
            snapshot
                .positions
                .iter()
                .filter(|position| {
                    position
                        .condition_id
                        .as_deref()
                        .is_some_and(|id| request.condition_ids.iter().any(|target| target == id))
                })
                .cloned()
                .collect()
        };
        if targets.is_empty() {
            return Err(anyhow!(
                "no matching open positions found for the requested target(s)"
            ));
        }

        let cleanup_requests = build_position_cleanup_requests(&targets);
        if cleanup_requests.is_empty() {
            return Err(anyhow!(
                "none of the requested positions currently require cleanup (not closed/expired/redeemable/mergeable)"
            ));
        }

        tracing::info!(
            cycle_id = %cycle_id,
            cleanup_all = request.cleanup_all,
            condition_ids = ?request.condition_ids,
            execution_mode = ?execution_mode,
            target_count = cleanup_requests.len(),
            "manual position cleanup requested"
        );

        let mut cleanup_results = BTreeMap::new();
        for cleanup_request in cleanup_requests {
            tracing::info!(
                market_key = %cleanup_request.market_key,
                condition_id = ?cleanup_request.condition_id,
                action = ?cleanup_request.action,
                execution_mode = ?execution_mode,
                "manual position cleanup request started"
            );
            let response = self
                .cleanup_executor
                .execute(&cleanup_request, &execution_mode)
                .await
                .unwrap_or_else(|error| {
                    failed_cleanup_response(
                        &cleanup_request,
                        format!("failed to execute position cleanup: {error:#}"),
                    )
                });
            tracing::info!(
                market_key = %cleanup_request.market_key,
                condition_id = ?cleanup_request.condition_id,
                action = ?cleanup_request.action,
                status = ?response.status,
                tx_hash = ?response.transaction_hash,
                "manual position cleanup request completed"
            );
            cleanup_results.insert(
                cleanup_request.market_key.clone(),
                (cleanup_request, response),
            );
        }

        let mut reports = Vec::with_capacity(targets.len());
        for account_position in &targets {
            let Some(cleanup_result) = cleanup_results
                .get(&position_cleanup_key(account_position))
                .cloned()
            else {
                continue;
            };
            let report = self
                .monitor_position(
                    cycle_id,
                    &snapshot,
                    account_position,
                    &execution_mode,
                    Some(cleanup_result),
                    None,
                )
                .await?;
            reports.push(report);
        }
        if reports.is_empty() {
            return Err(anyhow!(
                "none of the requested positions currently require cleanup (not closed/expired/redeemable/mergeable)"
            ));
        }

        Ok(reports)
    }

    async fn monitor_position(
        &self,
        cycle_id: uuid::Uuid,
        snapshot: &AccountSnapshot,
        account_position: &AccountPositionSnapshot,
        execution_mode: &ExecutionMode,
        cleanup_result: Option<(PositionCleanupRequest, PositionCleanupResponse)>,
        // Some(fraction): a manual close request (see `close_positions`) —
        // force a sell of this fraction of the held size regardless of the
        // AI/deterministic stop-loss/take-profit decision path below. None
        // preserves today's automated-monitor behavior exactly.
        forced_exit_fraction: Option<f64>,
    ) -> Result<MonitorPositionReport> {
        if let Some((cleanup_request, cleanup_response)) = cleanup_result {
            let mut notes = monitor_cleanup_notes(
                account_position,
                "cleanup/exchange-to-usdc flow handled this position before normal monitoring",
            );
            notes.push(format!(
                "cleanup_status={:?}: {}",
                cleanup_response.status, cleanup_response.message
            ));
            return self
                .write_monitor_decision(
                    snapshot,
                    account_position,
                    None,
                    None,
                    Vec::new(),
                    Vec::new(),
                    TradeDecision::conservative_no_trade(
                        "Held position is closed, expired, redeemable, or mergeable; cleanup-to-USDC flow ran before normal sell/hold monitoring.",
                    ),
                    cleanup_risk_result(&cleanup_response, self.config.risk.clone()),
                    None,
                    None,
                    true,
                    notes,
                    Some(cleanup_request),
                    Some(cleanup_response),
                )
                .await;
        }

        let Some(position) = position_snapshot_from_account_position(account_position) else {
            return Ok(failed_monitor_position_report(
                account_position,
                "position side or token id could not be mapped".to_string(),
                self.config.risk.clone(),
            ));
        };
        let question = monitor_question_for_position(account_position);
        let keywords = discriminating_tokens(&question);
        let candidates = if question.trim().is_empty() {
            Vec::new()
        } else {
            self.market_finder
                .find_markets(&question, &keywords)
                .await
                .with_context(|| format!("failed to find market for held position '{question}'"))?
        };
        let selected_market =
            select_market_for_account_position(account_position, &position, &candidates);
        // Public-search can drop a still-tradeable market from its index (seen in
        // production: a held position's exact market vanished from
        // `/public-search` while remaining active and reachable by id). Fall back
        // to a direct id-based refresh using the market_id recorded when this
        // position was entered, rather than permanently parking it for manual
        // review while the position's own risk controls sit idle.
        let selected_market = match selected_market {
            Some(market) => Some(market),
            None => {
                self.refresh_market_from_trading_history(snapshot, account_position)
                    .await
            }
        };
        let Some(mut selected_market) = selected_market else {
            // The account-API-derived `position` below doesn't depend on a Gamma
            // market match, so deterministic stop-loss/take-profit can still be
            // evaluated even when search and id-based refresh both miss.
            // Confirmed in production: this miss reliably happens for minutes to
            // hours right around a market's `end_date` (e.g. a live sports
            // match's kickoff/final whistle) — exactly the window a live
            // event's price can move most sharply — so this branch previously
            // skipped risk control entirely for that whole window, which is how
            // three held positions lost 99.9-100% of their value undefended.
            // Only escalate to an actual exit attempt (via a position-derived
            // placeholder market) when a limit is actually breached; otherwise
            // keep today's manual-review behavior unchanged.
            let mut notes = monitor_cleanup_notes(
                account_position,
                "cleanup/manual review required: held market was not matched",
            );
            // No `selected_market` here at all, so an LLM stop-loss review
            // (which needs a real market to search/analyze against) isn't
            // possible — both checks force an exit immediately, same as
            // before this mechanism existed.
            let mut exit_reason = None;
            if let Some(reason) = monitor_hard_stop_loss_reason(&position, &self.config.risk) {
                notes.push(reason.clone());
                if self.config.monitor.exit_on_stop_loss {
                    exit_reason = Some(reason);
                }
            } else if let Some(reason) = monitor_stop_loss_reason(&position, &self.config.risk) {
                notes.push(reason.clone());
                if self.config.monitor.exit_on_stop_loss {
                    exit_reason = Some(reason);
                }
            } else if let Some(reason) = monitor_take_profit_reason(&position, &self.config.risk) {
                notes.push(reason.clone());
                if self.config.monitor.exit_on_take_profit {
                    exit_reason = Some(reason);
                }
            }

            let Some(exit_reason) = exit_reason else {
                return self
                    .write_monitor_decision(
                        snapshot,
                        account_position,
                        None,
                        None,
                        Vec::new(),
                        Vec::new(),
                        TradeDecision::conservative_no_trade(
                            "No active Polymarket candidate matched this held position; keeping it for manual review.",
                        ),
                        RiskResult::rejected(
                            "held_market_unmatched",
                            "held position could not be matched to a current market candidate",
                            self.config.risk.clone(),
                        ),
                        None,
                        None,
                        true,
                        notes,
                        None,
                        None,
                    )
                    .await;
            };

            let retry_key = position_cleanup_key(account_position);
            if forced_exit_fraction.is_none() {
                if let Some(next_retry_at) = self.exit_retry_allowed(&retry_key).await {
                    notes.push(format!(
                        "exit_retry_deferred=true: previous exit attempts on this unmatched position found no fill; next automatic retry at {}",
                        next_retry_at.to_rfc3339()
                    ));
                    return self
                        .write_monitor_decision(
                            snapshot,
                            account_position,
                            None,
                            None,
                            Vec::new(),
                            Vec::new(),
                            TradeDecision::conservative_no_trade(
                                "No active Polymarket candidate matched this held position, and a deterministic risk limit was breached, but automatic exit retries are backing off after repeated no-fill attempts; will retry automatically.",
                            ),
                            RiskResult::rejected(
                                "held_market_unmatched",
                                "held position could not be matched to a current market candidate; automatic exit retry is in backoff after repeated no-fill attempts",
                                self.config.risk.clone(),
                            ),
                            None,
                            None,
                            true,
                            notes,
                            None,
                            None,
                        )
                        .await;
                }
            }

            let placeholder_market = placeholder_market_from_position(account_position, &position);
            let mut decision = TradeDecision::conservative_no_trade(
                "No active Polymarket candidate matched this held position, but a deterministic risk limit was breached; attempting exit using the position's own account-snapshot price.",
            );
            force_exit_decision(&mut decision, &position, exit_reason);

            let mut risk_result = RiskResult::rejected(
                "held_market_unmatched",
                "held position could not be matched to a current market candidate; attempted exit via position-derived placeholder price",
                self.config.risk.clone(),
            );
            let mut order_request = None;
            let mut order_response = None;
            if decision.action.is_sell() {
                match build_exit_order_request(
                    &position,
                    &placeholder_market,
                    forced_exit_fraction.unwrap_or(self.config.monitor.exit_order_fraction),
                    self.config.risk.max_slippage_fraction,
                ) {
                    Ok(request) => {
                        risk_result = self.risk_engine.evaluate_exit(
                            &decision,
                            &placeholder_market,
                            &position,
                            request.amount,
                            execution_mode,
                        );
                        if risk_result.is_allowed()
                            && !matches!(execution_mode, ExecutionMode::ResearchOnly)
                        {
                            let response = self
                                .trade_executor
                                .execute(&request, &risk_result, execution_mode)
                                .await
                                .unwrap_or_else(|error| {
                                    failed_order_response(format!(
                                        "failed to execute exit order: {error:#}"
                                    ))
                                });
                            if forced_exit_fraction.is_none() {
                                self.record_forced_exit_attempt(&retry_key, response.status.clone())
                                    .await;
                            }
                            order_response = Some(response);
                        }
                        order_request = Some(request);
                    }
                    Err(error) => {
                        notes.push(format!(
                            "failed to build exit order request from position-derived placeholder market: {error:#}"
                        ));
                    }
                }
            }

            return self
                .write_monitor_decision(
                    snapshot,
                    account_position,
                    Some(placeholder_market),
                    None,
                    Vec::new(),
                    Vec::new(),
                    decision,
                    risk_result,
                    order_request,
                    order_response,
                    true,
                    notes,
                    None,
                    None,
                )
                .await;
        };

        // The market-matching path above (public-search by keyword, or the
        // trading-history id-based refresh) never carries Gamma tags the
        // way the tag-based scanner fetch does — confirmed live 2026-07-27:
        // this silently broke weather-specific handling (search prompt,
        // Open-Meteo hint, LLM stop-loss review) for every held position
        // once it was re-matched during monitoring, despite all three
        // working correctly at entry time. Recover the tags this position
        // was actually entered under from its own trading-record history
        // and merge them in, so downstream tag checks see accurate data
        // regardless of which path found the market.
        if let Some(condition_id) = account_position.condition_id.as_deref() {
            let entry_tag_ids = self
                .recover_entry_source_tag_ids(&snapshot.identity, condition_id)
                .await;
            for tag_id in entry_tag_ids {
                if !selected_market.source_tag_ids.contains(&tag_id) {
                    selected_market.source_tag_ids.push(tag_id);
                }
            }
        }

        let market_state = monitor_market_state(&selected_market);
        if !matches!(market_state, MonitorMarketState::Active) {
            let mut notes = vec![format!(
                "market_state={market_state:?}; automated trading skipped"
            )];
            notes.extend(monitor_usdc_conversion_notes(account_position));
            return self
                .write_monitor_decision(
                    snapshot,
                    account_position,
                    Some(selected_market),
                    None,
                    Vec::new(),
                    Vec::new(),
                    TradeDecision::conservative_no_trade(
                        "Held market is expired, closed, or not accepting normal monitoring; automated sell is disabled and cleanup is required.",
                    ),
                    RiskResult::rejected(
                        "market_cleanup_required",
                        "held market is expired or closed; automated trading is skipped",
                        self.config.risk.clone(),
                    ),
                    None,
                    None,
                    true,
                    notes,
                    None,
                    None,
                )
                .await;
        }

        let mut prompts = Vec::new();
        let mut llm_outputs = Vec::new();
        let mut search_evidence = None;
        let mut decision;
        let mut notes;

        if forced_exit_fraction.is_some() {
            decision = TradeDecision::conservative_no_trade("Manual close requested via API");
            force_exit_decision(
                &mut decision,
                &position,
                "manual_close_requested".to_string(),
            );
            notes = vec!["manual_close_requested=true".to_string()];
        } else if self.config.monitor.ai_analysis_enabled {
            let resolution_context = weather_resolution_context(&selected_market);
            let (query_plan, search_prompt, search_raw) = self
                .reasoning_engine
                .build_market_search_plan(
                    &selected_market.market_id,
                    &question,
                    is_weather_market(&selected_market).then_some(WeatherPromptContext {
                        resolution_context: resolution_context.as_deref(),
                    }),
                )
                .await?;
            let evidence = self
                .collect_search_evidence(
                    &cycle_id.to_string(),
                    &query_plan,
                    &self.config.search_api.default_sources,
                    build_weather_hint(&selected_market).as_ref(),
                )
                .await?;
            let all_results = evidence.all_results();
            let position_context = position_context_for_monitor(
                account_position,
                &position,
                &self.config.risk,
                is_stop_loss_review_eligible(&selected_market, &self.config.monitor),
            );
            let (ai_decision, analysis_prompt, analysis_raw) = self
                .reasoning_engine
                .analyze_position_evidence(
                    &question,
                    Some(&selected_market),
                    &all_results,
                    &position_context,
                )
                .await?;
            decision = ai_decision;
            enrich_decision_with_market(&mut decision, Some(&selected_market));
            normalize_monitor_decision(&mut decision, &position);
            prompts.push(search_prompt);
            prompts.push(analysis_prompt);
            llm_outputs.push(search_raw);
            llm_outputs.push(analysis_raw);
            search_evidence = Some(evidence);
            notes = Vec::new();

            if let Some(reason) = monitor_hard_stop_loss_reason(&position, &self.config.risk) {
                notes.push(reason.clone());
                if self.config.monitor.exit_on_stop_loss {
                    force_exit_decision(&mut decision, &position, reason);
                }
            } else if let Some(reason) = monitor_stop_loss_reason(&position, &self.config.risk) {
                notes.push(reason.clone());
                if self.config.monitor.exit_on_stop_loss {
                    force_exit_decision(&mut decision, &position, reason);
                }
            } else if let Some(reason) = monitor_take_profit_reason(&position, &self.config.risk) {
                notes.push(reason.clone());
                if self.config.monitor.exit_on_take_profit {
                    force_exit_decision(&mut decision, &position, reason);
                }
            } else if let Some(reason) =
                monitor_probability_exit_reason(&position, &decision, &self.config.risk)
            {
                notes.push(reason.clone());
                if self.config.monitor.exit_on_probability_deterioration {
                    force_exit_decision(&mut decision, &position, reason);
                }
            }
        } else {
            let hard_reason = monitor_hard_stop_loss_reason(&position, &self.config.risk);
            let soft_reason = monitor_stop_loss_reason(&position, &self.config.risk);
            let review_eligible = soft_reason.is_some()
                && hard_reason.is_none()
                && is_stop_loss_review_eligible(&selected_market, &self.config.monitor);

            if let Some(reason) = hard_reason {
                decision = TradeDecision::conservative_no_trade(
                    "Position monitor AI analysis is disabled; holding unless deterministic stop-loss or take-profit risk limits require an exit.",
                );
                notes = vec![reason.clone()];
                if self.config.monitor.exit_on_stop_loss {
                    force_exit_decision(&mut decision, &position, reason);
                }
            } else if review_eligible {
                let retry_key = position_cleanup_key(account_position);
                let current_loss_fraction = position.unrealized_loss_fraction();
                if self
                    .should_review_stop_loss_with_llm(&retry_key, current_loss_fraction)
                    .await
                {
                    match self
                        .run_stop_loss_review(
                            &selected_market,
                            &question,
                            cycle_id,
                            account_position,
                            &position,
                        )
                        .await
                    {
                        Ok((
                            ai_decision,
                            search_prompt,
                            search_raw,
                            analysis_prompt,
                            analysis_raw,
                            evidence,
                        )) => {
                            // Only now, on confirmed success, does this
                            // position count as "reviewed" — see
                            // should_review_stop_loss's doc comment.
                            self.record_stop_loss_review_completed(
                                &retry_key,
                                current_loss_fraction,
                            )
                            .await;
                            // The LLM's own sell/hold call applies directly here —
                            // no force_exit_decision — since deferring to fresh
                            // judgment instead of an immediate forced exit is the
                            // whole point of this review. monitor_hard_stop_loss_reason
                            // above is what still guarantees an unconditional loss
                            // ceiling regardless of what the LLM decides.
                            decision = ai_decision;
                            enrich_decision_with_market(&mut decision, Some(&selected_market));
                            normalize_monitor_decision(&mut decision, &position);
                            prompts.push(search_prompt);
                            prompts.push(analysis_prompt);
                            llm_outputs.push(search_raw);
                            llm_outputs.push(analysis_raw);
                            search_evidence = Some(evidence);
                            notes = vec![
                                soft_reason.expect("review_eligible implies soft_reason is Some"),
                                "stop_loss_llm_review=true".to_string(),
                            ];
                        }
                        Err(error) => {
                            // Confirmed live 2026-07-27: a Karachi weather
                            // position rode a loss to 56% because the LLM
                            // backend was unreachable (DNS failure) when
                            // this review was attempted, and the old code
                            // silently held with zero protection instead of
                            // falling back — fail safe here instead: force
                            // the exit exactly as a non-reviewed position
                            // would, rather than defer to a second opinion
                            // that couldn't be obtained. The checkpoint is
                            // deliberately NOT recorded, so a future
                            // successful review isn't debounced by this
                            // failed attempt.
                            tracing::warn!(
                                error = %error,
                                market_id = %selected_market.market_id,
                                "stop-loss LLM review failed; forcing exit for safety instead of holding unprotected"
                            );
                            let reason = soft_reason
                                .expect("review_eligible implies soft_reason is Some");
                            decision = TradeDecision::conservative_no_trade(
                                "Stop-loss review could not be completed (LLM/search unavailable); forcing exit for safety instead of holding unprotected.",
                            );
                            notes = vec![
                                reason.clone(),
                                format!(
                                    "stop_loss_llm_review_failed=true: {error:#}; forced exit for safety"
                                ),
                            ];
                            if self.config.monitor.exit_on_stop_loss {
                                force_exit_decision(&mut decision, &position, reason);
                            }
                        }
                    }
                } else {
                    decision = TradeDecision::conservative_no_trade(
                        "Stop-loss review was run recently for this position and its loss hasn't moved enough to warrant re-checking yet; holding.",
                    );
                    notes = vec![
                        soft_reason.expect("review_eligible implies soft_reason is Some"),
                        "stop_loss_llm_review_debounced=true".to_string(),
                    ];
                }
            } else {
                (decision, notes) =
                    monitor_risk_only_decision(&position, &self.config.risk, &self.config.monitor);
            }
        }

        let mut risk_result = RiskResult::allowed(
            "monitor_hold",
            "position monitor did not request an exit order",
            self.config.risk.clone(),
        );
        let mut order_request = None;
        let mut order_response = None;

        let is_forced_risk_exit = forced_exit_fraction.is_none() && notes_indicate_forced_risk_exit(&notes);
        let retry_key = position_cleanup_key(account_position);
        if decision.action.is_sell() && is_forced_risk_exit {
            if let Some(next_retry_at) = self.exit_retry_allowed(&retry_key).await {
                notes.push(format!(
                    "exit_retry_deferred=true: previous exit attempts on this position found no fill; next automatic retry at {}",
                    next_retry_at.to_rfc3339()
                ));
                decision.action = TradeAction::NoTrade;
            }
        }

        if decision.action.is_sell() {
            let request = build_exit_order_request(
                &position,
                &selected_market,
                forced_exit_fraction.unwrap_or(self.config.monitor.exit_order_fraction),
                self.config.risk.max_slippage_fraction,
            )?;
            risk_result = self.risk_engine.evaluate_exit(
                &decision,
                &selected_market,
                &position,
                request.amount,
                execution_mode,
            );
            if risk_result.is_allowed() && !matches!(execution_mode, ExecutionMode::ResearchOnly) {
                let response = self
                    .trade_executor
                    .execute(&request, &risk_result, execution_mode)
                    .await
                    .unwrap_or_else(|error| {
                        failed_order_response(format!("failed to execute exit order: {error:#}"))
                    });
                if is_forced_risk_exit {
                    self.record_forced_exit_attempt(&retry_key, response.status.clone())
                        .await;
                }
                order_response = Some(response);
            }
            order_request = Some(request);
        }

        self.write_monitor_decision(
            snapshot,
            account_position,
            Some(selected_market),
            search_evidence,
            prompts,
            llm_outputs,
            decision,
            risk_result,
            order_request,
            order_response,
            false,
            notes,
            None,
            None,
        )
        .await
    }

    /// Recover the last known Gamma `market_id` for a held position by scanning
    /// this account's trading-record history for the run that entered it. Used
    /// only as a fallback when live public-search can no longer find the
    /// market by title/keywords (see `refresh_market_from_trading_history`).
    /// Results are cached in-process, since the underlying market_id never
    /// changes for a given condition_id and the source file only grows.
    async fn recover_market_id_for_condition(
        &self,
        account: &AccountIdentity,
        condition_id: &str,
    ) -> Option<String> {
        recover_market_id_from_history(
            &self.trading_record_store,
            &self.condition_market_id_cache,
            account,
            condition_id,
        )
        .await
    }

    /// Recovers the Gamma tag_ids `condition_id`'s market was actually
    /// fetched under at entry time, from this account's trading-record
    /// history — see `entry_source_tag_ids_cache`'s doc comment for why.
    /// Empty (not an error) when no matching record is found, e.g. for a
    /// position opened before this field existed.
    async fn recover_entry_source_tag_ids(
        &self,
        account: &AccountIdentity,
        condition_id: &str,
    ) -> Vec<i64> {
        recover_entry_source_tag_ids_from_history(
            &self.trading_record_store,
            &self.entry_source_tag_ids_cache,
            account,
            condition_id,
        )
        .await
    }

    /// Fallback for a held position whose market can no longer be located via
    /// public-search: look up the market_id it was entered under and refresh it
    /// directly by id, the same way the scanner's execution path refreshes its
    /// selected market immediately before risk evaluation.
    async fn refresh_market_from_trading_history(
        &self,
        snapshot: &AccountSnapshot,
        account_position: &AccountPositionSnapshot,
    ) -> Option<MarketCandidate> {
        let condition_id = account_position.condition_id.as_deref()?;
        let market_id = self
            .recover_market_id_for_condition(&snapshot.identity, condition_id)
            .await?;

        let placeholder = MarketCandidate {
            market_id,
            condition_id: Some(condition_id.to_string()),
            question: monitor_question_for_position(account_position),
            slug: account_position.slug.clone(),
            yes_token_id: None,
            no_token_id: None,
            yes_price: None,
            no_price: None,
            liquidity: None,
            active: true,
            closed: false,
            accepting_orders: None,
            price_updated_at: None,
            end_date: None,
            match_score: 0.0,
            rationale: "recovered via trading-record history lookup by condition_id after public-search miss".to_string(),
            raw_market: Value::Null,
            source_tag_ids: Vec::new(),
        };

        match self.market_finder.refresh_market(&placeholder).await {
            Ok(refreshed) => refreshed,
            Err(error) => {
                tracing::warn!(
                    condition_id = %condition_id,
                    error = %error,
                    "held position market_id recovery fallback: refresh_market failed"
                );
                None
            }
        }
    }

    async fn run_cleanup_cycle(
        &self,
        snapshot: &AccountSnapshot,
        execution_mode: &ExecutionMode,
    ) -> Result<BTreeMap<String, (PositionCleanupRequest, PositionCleanupResponse)>> {
        if !self.config.cleanup.enabled {
            return Ok(BTreeMap::new());
        }

        let requests = build_position_cleanup_requests(&snapshot.positions);
        if requests.is_empty() {
            return Ok(BTreeMap::new());
        }

        let mut results = BTreeMap::new();
        let max_actions = self.config.cleanup.max_actions_per_cycle.max(1);
        for request in requests.into_iter().take(max_actions) {
            tracing::info!(
                market_key = %request.market_key,
                condition_id = ?request.condition_id,
                action = ?request.action,
                execution_mode = ?execution_mode,
                "position cleanup request started"
            );
            let response = self
                .cleanup_executor
                .execute(&request, execution_mode)
                .await
                .unwrap_or_else(|error| {
                    failed_cleanup_response(
                        &request,
                        format!("failed to execute position cleanup: {error:#}"),
                    )
                });
            tracing::info!(
                market_key = %request.market_key,
                condition_id = ?request.condition_id,
                action = ?request.action,
                status = ?response.status,
                tx_hash = ?response.transaction_hash,
                "position cleanup request completed"
            );
            results.insert(request.market_key.clone(), (request, response));
        }
        Ok(results)
    }

    #[allow(clippy::too_many_arguments)]
    async fn write_monitor_decision(
        &self,
        snapshot: &AccountSnapshot,
        account_position: &AccountPositionSnapshot,
        selected_market: Option<MarketCandidate>,
        search_evidence: Option<SearchEvidenceBundle>,
        prompts: Vec<PromptRecord>,
        llm_outputs: Vec<Value>,
        decision: TradeDecision,
        risk_result: RiskResult,
        order_request: Option<shared_types::OrderRequest>,
        order_response: Option<OrderResponse>,
        cleanup_required: bool,
        notes: Vec<String>,
        cleanup_request: Option<PositionCleanupRequest>,
        cleanup_response: Option<PositionCleanupResponse>,
    ) -> Result<MonitorPositionReport> {
        let run_id = uuid::Uuid::new_v4();
        let mut final_status = final_status_for(&decision, &risk_result, order_response.as_ref());
        if cleanup_response
            .as_ref()
            .is_some_and(cleanup_response_failed)
        {
            final_status = RunStatus::Rejected;
        }
        let audit_record = AuditRecord {
            run_id,
            created_at: Utc::now(),
            execution_mode: self.config.monitor.execution_mode.clone(),
            user_question: format!(
                "Monitor held position: {}",
                monitor_question_for_position(account_position)
            ),
            prompts,
            llm_outputs,
            search_evidence,
            market_candidates: selected_market.iter().cloned().collect(),
            selected_market: selected_market.clone(),
            trade_decision: decision.clone(),
            account_snapshot: Some(snapshot.clone()),
            portfolio_snapshot: snapshot.portfolio_snapshot.clone(),
            risk_result: risk_result.clone(),
            order_request: order_request.clone(),
            order_response: order_response.clone(),
            cleanup_request: cleanup_request.clone(),
            cleanup_response: cleanup_response.clone(),
            final_status,
        };
        let audit_path = self
            .audit_writer
            .write_record(&audit_record)
            .await
            .context("failed to write monitor audit record")?;
        let trading_record =
            build_ai_trading_record(&audit_record, self.account_identity(), audit_path.clone());
        let trading_record_path = self
            .trading_record_store
            .append_trading_record(&trading_record)
            .await
            .context("failed to append monitor trading record")?;

        if should_notify_sell(order_response.as_ref(), cleanup_response.as_ref()) {
            self.slack_notifier
                .send(build_sell_notification(
                    account_position,
                    &decision,
                    &notes,
                    order_response.as_ref(),
                    cleanup_response.as_ref(),
                ))
                .await;
        }

        Ok(MonitorPositionReport {
            market_state: selected_market
                .as_ref()
                .map(monitor_market_state)
                .unwrap_or(MonitorMarketState::Unmatched),
            market_id: account_position
                .condition_id
                .clone()
                .or_else(|| account_position.slug.clone())
                .unwrap_or_else(|| "unknown-market".to_string()),
            condition_id: account_position.condition_id.clone(),
            token_id: account_position.asset.clone(),
            side: side_from_account_position(account_position),
            title: account_position.title.clone(),
            size: account_position.size,
            average_price: account_position.average_price,
            current_price: account_position.current_price,
            total_pnl: account_position.realized_pnl + account_position.cash_pnl,
            decision,
            risk_result,
            order_request,
            order_response,
            cleanup_request,
            cleanup_response,
            audit_path: Some(audit_path),
            trading_record_path: Some(trading_record_path),
            cleanup_required,
            notes,
        })
    }

    pub async fn run(&self, request: RunRequest) -> Result<WorkflowResponse> {
        self.run_with_pinned_market(request, None).await
    }

    /// Like [`run`], but when `pinned_market` is `Some`, the finder/selection
    /// steps are bypassed and that exact market is analyzed. The opportunity
    /// scanner uses this: it has already sampled a concrete market and must not
    /// let the finder re-match a different one on an ambiguous question.
    pub async fn run_with_pinned_market(
        &self,
        request: RunRequest,
        pinned_market: Option<MarketCandidate>,
    ) -> Result<WorkflowResponse> {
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
        // Loaded once here for market selection (which prioritizes held markets).
        // For order-executing modes it is refreshed inside the execution critical
        // section below so the risk gate evaluates the freshest exposure.
        let request_portfolio = request.portfolio_snapshot.clone();
        let (mut account_snapshot, mut portfolio_snapshot) = self
            .resolve_portfolio_snapshot(&execution_mode, request_portfolio.as_ref())
            .await?;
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
        // When the market is already known (scanner-pinned), disambiguate the
        // search-plan question with its end_date before generating keywords.
        // The bare market question alone can be ambiguous — e.g. "England to
        // win the second half?" is a title Polymarket reuses verbatim across
        // every England fixture — so without a date, keyword extraction can
        // search for and reason about the wrong match entirely (typically
        // whichever recent game is most heavily covered), producing evidence
        // for a different event than the one actually being traded.
        let (query_plan, search_prompt, search_plan_raw) = match pinned_market.as_ref() {
            Some(market) => {
                let resolution_context = weather_resolution_context(market);
                self.reasoning_engine
                    .build_market_search_plan(
                        &market.market_id,
                        &disambiguated_search_question(&trimmed_question, market),
                        is_weather_market(market).then_some(WeatherPromptContext {
                            resolution_context: resolution_context.as_deref(),
                        }),
                    )
                    .await
                    .context("failed to build search plan")?
            }
            None => self
                .reasoning_engine
                .build_search_plan(&trimmed_question)
                .await
                .context("failed to build search plan")?,
        };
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
        let weather_hint = pinned_market.as_ref().and_then(build_weather_hint);
        let mut search_evidence = self
            .collect_search_evidence(&run_id, &query_plan, &search_sources, weather_hint.as_ref())
            .await
            .context("failed to collect search evidence")?;
        let mut all_results = search_evidence.all_results();
        self.log_workflow_step(&run_id, "03_collect_search_evidence", "completed");
        tracing::debug!(
            run_id = %run_id,
            response_count = search_evidence.responses.len(),
            deduped_result_count = all_results.len(),
            "search evidence collected"
        );

        let (market_candidates, mut selected_market) = if let Some(pinned) = pinned_market {
            // The caller (opportunity scanner) already sampled this exact market.
            // Re-running the finder here can match a DIFFERENT market on an
            // ambiguous question (e.g. an "over/under 3.5 goals" question getting
            // matched to the "draw" market), wasting the whole run on a mismatch.
            // Analyze the pinned market directly and skip the finder network call.
            self.log_workflow_step(&run_id, "04_find_markets", "skipped_pinned");
            self.log_workflow_step(&run_id, "05_select_market", "completed");
            tracing::debug!(
                run_id = %run_id,
                market_id = %pinned.market_id,
                question = %pinned.question,
                yes_price = ?pinned.yes_price,
                "market pinned by caller; finder/selection bypassed"
            );
            (vec![pinned.clone()], Some(pinned))
        } else {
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
            (market_candidates, selected_market)
        };

        // Pre-screener chain gate ([[llm.pre_screeners]], empty by default —
        // see TradingAgent::pre_screener_engines doc comment). Every stage
        // must independently recommend buy_yes/buy_no AND agree with the
        // previous stage's direction; the base screener below is the final,
        // authoritative stage. Any error, non-buy action, or disagreement
        // anywhere aborts the chain immediately — fail-closed, no fallback —
        // and the base screener / escalation cascade never run for this
        // market. With an empty chain (today's default), this is a no-op and
        // behavior is byte-for-byte unchanged from before this gate existed.
        self.log_workflow_step(&run_id, "05b_pre_screener_chain", "started");
        let chain_result = run_pre_screener_chain(
            &run_id,
            &self.pre_screener_engines,
            &trimmed_question,
            selected_market.as_ref(),
            &all_results,
        )
        .await;
        prompts.extend(chain_result.prompts);
        llm_outputs.extend(chain_result.llm_outputs);
        let chain_action = chain_result.action;
        let chain_skip_reason = chain_result.skip_reason;
        if let Some(reason) = chain_skip_reason.as_deref() {
            tracing::info!(
                run_id = %run_id,
                reason = %reason,
                "pre-screener chain gate: skipping base screener"
            );
        }
        self.log_workflow_step(&run_id, "05b_pre_screener_chain", "completed");

        self.log_workflow_step(&run_id, "06_analyze_evidence", "started");
        let (mut trade_decision, analysis_prompt, analysis_raw) = if let Some(reason) =
            chain_skip_reason.clone()
        {
            (
                TradeDecision::conservative_no_trade(reason.clone()),
                PromptRecord {
                    name: "pre_screener_gate".to_string(),
                    version: "n/a".to_string(),
                    rendered_text: reason,
                },
                serde_json::json!({ "pre_screener_chain_skipped": true }),
            )
        } else {
            self.reasoning_engine
                .analyze_evidence(&trimmed_question, selected_market.as_ref(), &all_results)
                .await
                .context("failed to analyze evidence")?
        };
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

        // Final chain-vs-base-screener agreement check. Only matters when
        // pre_screeners is non-empty and every stage so far agreed (chain_action
        // is Some only in that case) — with an empty chain this is always true,
        // preserving today's behavior exactly.
        let mut chain_gate_passed = chain_skip_reason.is_none();
        if chain_gate_passed {
            if let Some(chain_action) = chain_action.as_ref() {
                if *chain_action != trade_decision.action {
                    let reason = format!(
                        "pre_screener chain ({chain_action:?}) vs base screener ({:?}) disagreement",
                        trade_decision.action
                    );
                    tracing::info!(
                        run_id = %run_id,
                        reason = %reason,
                        "pre-screener chain gate: base screener disagreed"
                    );
                    trade_decision = TradeDecision::conservative_no_trade(reason);
                    chain_gate_passed = false;
                } else {
                    tracing::info!(
                        run_id = %run_id,
                        agreed_action = ?chain_action,
                        base_probability = trade_decision.probability,
                        base_confidence = trade_decision.confidence,
                        "pre-screener chain gate: base screener confirmed; proceeding to escalation check"
                    );
                }
            }
        }

        // Cascade: if a market looks potentially tradable to the cheap primary,
        // re-analyze it INDEPENDENTLY with the stronger escalation model and use
        // that verdict. The primary's decision is never shown to the escalation
        // model (no contamination) — the primary's numbers only gate whether the
        // more expensive call happens at all, keeping cost proportional to the
        // rare candidates rather than every scanned market.
        if chain_gate_passed {
        if let Some(escalation_engine) = self.escalation_engine.as_ref() {
            if let Some(market) = selected_market.as_ref() {
                let screen_edge = self.config.risk.escalation_min_edge;
                let primary_prob = trade_decision.probability;
                let yes_price = market.market_probability(&TradeAction::BuyYes);
                let numeric_edge = yes_price
                    .map(|price| (primary_prob - price).abs())
                    .unwrap_or(0.0);
                let is_buy = matches!(
                    trade_decision.action,
                    TradeAction::BuyYes | TradeAction::BuyNo
                );
                // Skip escalation for effectively-resolved (extreme-priced)
                // markets: the risk gate rejects them anyway, and flash's large
                // "edge" there is a price-near-0/1 artifact, so spending a slow
                // web-search escalation on them is pure waste.
                let extreme_priced = yes_price
                    .map(|price| price <= 0.05 || price >= 0.95)
                    .unwrap_or(false);
                if !extreme_priced && (is_buy || numeric_edge >= screen_edge) {
                    self.log_workflow_step(&run_id, "06b_escalate_pro", "started");
                    match self
                        .collect_escalation_search_evidence(
                            &run_id,
                            &trimmed_question,
                            market,
                            &search_sources,
                            escalation_engine,
                        )
                        .await
                    {
                        Ok((supplemental_evidence, supplemental_prompt, supplemental_raw)) => {
                            prompts.push(supplemental_prompt);
                            llm_outputs.push(supplemental_raw);
                            let supplemental_result_count =
                                supplemental_evidence.all_results().len();
                            merge_search_evidence(&mut search_evidence, supplemental_evidence);
                            all_results = search_evidence.all_results();
                            tracing::info!(
                                run_id = %run_id,
                                supplemental_result_count = supplemental_result_count,
                                merged_result_count = all_results.len(),
                                "cascade: supplemental search evidence collected"
                            );
                        }
                        Err(error) => {
                            tracing::warn!(
                                run_id = %run_id,
                                error = %format!("{error:#}"),
                                "cascade: supplemental search evidence failed; using primary evidence"
                            );
                        }
                    }
                    // Skip the judge call entirely when the merged (primary +
                    // supplemental) evidence has zero results discriminating-token-matched
                    // to this specific market: risk-engine's own
                    // `evidence_coverage_for_market` check (step 08) hard-rejects any buy
                    // on exactly this condition regardless of what the judge says, so
                    // calling it can only waste an LLM call — and a 2026-07-22 audit
                    // review found the judge doesn't reliably say "no evidence" when given
                    // nothing to work with, it can fabricate plausible-sounding
                    // supporting/opposing evidence citations instead. Not calling it at all
                    // removes that failure mode along with the wasted call.
                    let merged_coverage =
                        evidence_coverage_for_market(&search_evidence, selected_market.as_ref());
                    if merged_coverage.total_results == 0 {
                        tracing::info!(
                            run_id = %run_id,
                            "cascade: skipped judge escalation call; merged evidence has zero results for this market"
                        );
                    } else {
                        match escalation_engine
                            .analyze_evidence(&trimmed_question, selected_market.as_ref(), &all_results)
                            .await
                        {
                            Ok((pro_decision, pro_prompt, pro_raw)) => {
                                let fallback_error = llm_output_error(&pro_raw).map(str::to_string);
                                prompts.push(pro_prompt);
                                llm_outputs.push(pro_raw);
                                if let Some(error) = fallback_error {
                                    tracing::warn!(
                                        run_id = %run_id,
                                        error = %error,
                                        "cascade: pro model returned conservative fallback; keeping primary decision"
                                    );
                                } else {
                                    tracing::info!(
                                        run_id = %run_id,
                                        flash_action = ?trade_decision.action,
                                        flash_edge = ?trade_decision.edge,
                                        pro_action = ?pro_decision.action,
                                        pro_edge = ?pro_decision.edge,
                                        pro_confidence = pro_decision.confidence,
                                        "cascade: escalated to pro model; using its independent verdict"
                                    );
                                    trade_decision = pro_decision;
                                }
                            }
                            Err(error) => {
                                tracing::warn!(
                                    run_id = %run_id,
                                    error = %format!("{error:#}"),
                                    "cascade: pro escalation failed; keeping primary decision"
                                );
                            }
                        }
                    }
                    self.log_workflow_step(&run_id, "06b_escalate_pro", "completed");
                }
            }
        }
        } // chain_gate_passed

        // Deterministic winning-side enforcement: promote a qualifying no_trade
        // (winning side underpriced >= min edge, confidence >= min) into the
        // matching buy before enrichment so the model cannot hedge out of a trade
        // that mechanically clears the user's bars. The risk gate still vets it.
        if let Some(market) = selected_market.as_ref() {
            if enforce_winning_side_buy(
                &mut trade_decision,
                market,
                self.config.risk.winning_side_min_probability_edge,
                self.config.risk.winning_side_min_confidence,
            ) {
                tracing::info!(
                    run_id = %run_id,
                    action = ?trade_decision.action,
                    probability = trade_decision.probability,
                    confidence = trade_decision.confidence,
                    "winning-side rule: no_trade promoted to buy (bars met)"
                );
            }
        }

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

        // Single-event bar: applies to ANY buy (the model's own direct call or
        // a winning-side-rule promotion) on a market whose outcome hinges on a
        // single discrete event rather than a measurable quantity. See
        // `is_binary_single_event_market`.
        if let Some(market) = selected_market.as_ref() {
            if matches!(trade_decision.action, TradeAction::BuyYes | TradeAction::BuyNo)
                && is_binary_single_event_market(&market.question)
            {
                let edge = trade_decision.edge.unwrap_or(0.0);
                if trade_decision.confidence < self.config.risk.single_event_min_confidence
                    || edge < self.config.risk.single_event_min_probability_edge
                {
                    tracing::info!(
                        run_id = %run_id,
                        confidence = trade_decision.confidence,
                        edge = ?trade_decision.edge,
                        "single-event market rule: downgrading buy to no_trade; confidence/edge below the stricter one-event bar"
                    );
                    trade_decision.reasoning.push_str(
                        " [single-event market rule: this market's outcome hinges on a single discrete event rather than a measurable quantity, which requires a stronger confidence/edge bar than usual; downgraded to no_trade].",
                    );
                    trade_decision.action = TradeAction::NoTrade;
                }
            }
        }

        self.log_workflow_step(&run_id, "08_evaluate_risk", "started");
        let evidence_coverage =
            evidence_coverage_for_market(&search_evidence, selected_market.as_ref());
        tracing::debug!(
            run_id = %run_id,
            evidence_total_results = evidence_coverage.total_results,
            evidence_source_count = evidence_coverage.source_count,
            "relevant evidence coverage calculated"
        );
        // Serialize risk evaluation → execution for order-executing modes so two
        // concurrent runs cannot both clear the risk gate at the same instant, and
        // re-fetch exposure inside the critical section: a fill that settled on the
        // account API since the pre-analysis snapshot must be reflected before the
        // risk gate, otherwise sequential runs could each clear the exposure limits
        // against the same stale portfolio and over-commit past max_total_exposure.
        let _execution_guard = if matches!(execution_mode, ExecutionMode::ResearchOnly) {
            None
        } else {
            let guard = self.execution_lock.lock().await;
            let (fresh_account, fresh_portfolio) = self
                .resolve_portfolio_snapshot(&execution_mode, request_portfolio.as_ref())
                .await
                .context("failed to refresh account snapshot inside execution critical section")?;
            account_snapshot = fresh_account;
            portfolio_snapshot = fresh_portfolio;
            Some(guard)
        };

        if !matches!(execution_mode, ExecutionMode::ResearchOnly)
            && (trade_decision.action.is_buy() || trade_decision.action.is_sell())
        {
            if let Some(current_market) = selected_market.as_ref() {
                let current_market = current_market.clone();
                let old_yes_price = current_market.yes_price;
                let old_no_price = current_market.no_price;
                let old_price_updated_at = current_market.price_updated_at;
                match self.market_finder.refresh_market(&current_market).await {
                    Ok(Some(refreshed_market)) => {
                        tracing::info!(
                            run_id = %run_id,
                            market_id = %refreshed_market.market_id,
                            old_yes_price = ?old_yes_price,
                            new_yes_price = ?refreshed_market.yes_price,
                            old_no_price = ?old_no_price,
                            new_no_price = ?refreshed_market.no_price,
                            old_price_updated_at = ?old_price_updated_at,
                            new_price_updated_at = ?refreshed_market.price_updated_at,
                            "selected market price refreshed before risk evaluation"
                        );
                        selected_market = Some(refreshed_market);
                        enrich_decision_with_market(&mut trade_decision, selected_market.as_ref());
                    }
                    Ok(None) => {
                        tracing::warn!(
                            run_id = %run_id,
                            market_id = %current_market.market_id,
                            "selected market refresh returned no tradeable market; stale-price risk checks remain active"
                        );
                    }
                    Err(error) => {
                        tracing::warn!(
                            run_id = %run_id,
                            market_id = %current_market.market_id,
                            error = %format!("{error:#}"),
                            "selected market refresh failed; stale-price risk checks remain active"
                        );
                    }
                }
            }
        }

        // Apply the large-edge sanity cap only after the final pre-trade price
        // refresh. A stale cycle-start price must not manufacture an enormous edge
        // that suppresses an otherwise sound AI decision before fresh data arrives.
        if matches!(
            trade_decision.action,
            TradeAction::BuyYes | TradeAction::BuyNo
        ) {
            if let Some(edge) = trade_decision.edge {
                if edge > WINNING_SIDE_PROMOTION_MAX_EDGE {
                    tracing::info!(
                        run_id = %run_id,
                        action = ?trade_decision.action,
                        edge = edge,
                        cap = WINNING_SIDE_PROMOTION_MAX_EDGE,
                        "sanity cap: implausibly large edge, downgrading buy to no_trade"
                    );
                    trade_decision.reasoning.push_str(
                        " [sanity cap: the implied edge vs the freshly refreshed market price is implausibly large (likely a probability mis-estimate), so the buy was downgraded to no_trade].",
                    );
                    trade_decision.action = TradeAction::NoTrade;
                }
            }
        }

        let risk_result = self.risk_engine.evaluate_with_context(
            &trade_decision,
            selected_market.as_ref(),
            user_question.max_order_amount,
            &execution_mode,
            &portfolio_snapshot,
            Some(&evidence_coverage),
        );
        self.log_workflow_step(&run_id, "08_evaluate_risk", "completed");
        tracing::debug!(
            run_id = %run_id,
            risk_decision = ?risk_result.decision,
            reason_code = %risk_result.reason_code,
            explanation = %risk_result.explanation,
            "risk evaluation completed"
        );

        let requested_order_amount = user_question
            .max_order_amount
            .unwrap_or(self.config.risk.max_single_order_amount);
        let order_amount = risk_result
            .approved_order_amount
            .unwrap_or(requested_order_amount);
        let mut order_request = None;
        let mut order_response = None;

        self.log_workflow_step(&run_id, "09_build_and_execute_order", "started");
        if risk_result.is_allowed() && !matches!(execution_mode, ExecutionMode::ResearchOnly) {
            if let Some(market) = selected_market.as_ref() {
                match build_order_request(
                    &trade_decision,
                    market,
                    order_amount,
                    self.config.risk.max_slippage_fraction,
                ) {
                    Ok(request) => {
                        tracing::debug!(
                            run_id = %run_id,
                            market_id = %request.market_id,
                            side = ?request.side,
                            order_type = ?request.order_type,
                            price = request.price,
                            amount = request.amount,
                            "order request built"
                        );
                        match self
                            .trade_executor
                            .execute(&request, &risk_result, &execution_mode)
                            .await
                        {
                            Ok(response) => {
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
                            Err(error) => {
                                tracing::error!(
                                    run_id = %run_id,
                                    error = %error,
                                    "order execution failed; recording failed order response"
                                );
                                order_request = Some(request);
                                order_response = Some(failed_order_response(format!(
                                    "failed to execute order request: {error:#}"
                                )));
                            }
                        }
                    }
                    Err(error) => {
                        tracing::error!(
                            run_id = %run_id,
                            error = %error,
                            "order request build failed; recording failed order response"
                        );
                        order_response = Some(failed_order_response(format!(
                            "failed to build order request: {error:#}"
                        )));
                    }
                }
            }
        } else {
            tracing::debug!(
                run_id = %run_id,
                risk_allowed = risk_result.is_allowed(),
                execution_mode = ?execution_mode,
                requested_order_amount = requested_order_amount,
                approved_order_amount = ?risk_result.approved_order_amount,
                "order step skipped"
            );
        }
        self.log_workflow_step(&run_id, "09_build_and_execute_order", "completed");

        if trade_decision.action.is_buy() {
            if let Some(response) = order_response
                .as_ref()
                .filter(|response| response.status != OrderStatus::DryRun)
            {
                self.slack_notifier
                    .send(build_buy_notification(
                        &trade_decision,
                        selected_market.as_ref(),
                        order_amount,
                        response,
                    ))
                    .await;
            }
        }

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
            cleanup_request: None,
            cleanup_response: None,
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
            // Live trading against a phantom-empty portfolio is unsafe: exposure,
            // open-market, stop-loss and daily-loss gates would all evaluate as if
            // the account held nothing. Refuse rather than trade blind.
            if matches!(execution_mode, ExecutionMode::LiveTrade) {
                return Err(anyhow!(
                    "live trading requires real portfolio state: set account.sync_positions_on_run=true and configure the account address (POLYMARKET_USER_ADDRESS/POLYMARKET_FUNDER) that actually holds positions"
                ));
            }
            return Ok(None);
        }

        match self.load_account_snapshot().await {
            Ok(snapshot) => Ok(Some(snapshot)),
            // Fail closed for any mode that can build/execute orders: continuing
            // with an empty portfolio would zero out exposure/open-market/stop-loss
            // checks and let new orders through against phantom state. Only the
            // non-executing ResearchOnly mode is allowed to proceed without it.
            Err(error) if !matches!(execution_mode, ExecutionMode::ResearchOnly) => Err(error)
                .context(
                    "account snapshot sync failed; refusing to trade on unknown portfolio state",
                ),
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "account snapshot sync failed in research-only mode; continuing without account snapshot"
                );
                Ok(None)
            }
        }
    }

    /// Load the account snapshot and build the portfolio used for risk checks:
    /// resolve positions, enrich them with accepted AI entry signals, and populate
    /// the daily realized-PnL breaker input. Callable more than once per run so the
    /// exposure can be refreshed inside the execution critical section.
    async fn resolve_portfolio_snapshot(
        &self,
        execution_mode: &ExecutionMode,
        request_portfolio: Option<&PortfolioSnapshot>,
    ) -> Result<(Option<AccountSnapshot>, PortfolioSnapshot)> {
        let account_snapshot = self
            .load_account_snapshot_for_run(execution_mode)
            .await
            .context("failed to load configured account snapshot")?;
        let mut portfolio_snapshot = account_snapshot
            .as_ref()
            .map(|snapshot| snapshot.portfolio_snapshot.clone())
            .or_else(|| request_portfolio.cloned())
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
        // Populate the daily-loss circuit-breaker input from persisted PnL history.
        // Without this the field defaults to 0.0 and `max_daily_loss` never trips.
        if let Some(snapshot) = account_snapshot.as_ref() {
            match self
                .compute_daily_realized_pnl(snapshot.pnl_snapshot.realized_pnl)
                .await
            {
                Ok(daily_realized_pnl) => {
                    portfolio_snapshot.daily_realized_pnl = daily_realized_pnl;
                }
                Err(error) if !matches!(execution_mode, ExecutionMode::ResearchOnly) => {
                    return Err(error).context(
                        "failed to compute daily realized PnL; refusing to trade without the daily-loss breaker input",
                    );
                }
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        "failed to compute daily realized PnL in research-only mode; leaving breaker input unset"
                    );
                }
            }
        }
        Ok((account_snapshot, portfolio_snapshot))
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
        weather_hint: Option<&shared_types::WeatherHint>,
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
            match self.search_provider.search(query, sources, weather_hint).await {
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

    async fn collect_escalation_search_evidence(
        &self,
        run_id: &str,
        question: &str,
        selected_market: &MarketCandidate,
        sources: &[String],
        escalation_engine: &ReasoningEngine,
    ) -> Result<(SearchEvidenceBundle, PromptRecord, Value)> {
        let review_question = escalation_review_search_question(question, selected_market);
        let resolution_context = weather_resolution_context(selected_market);
        let (query_plan, prompt, raw) = escalation_engine
            .build_market_search_plan(
                &selected_market.market_id,
                &review_question,
                is_weather_market(selected_market).then_some(WeatherPromptContext {
                    resolution_context: resolution_context.as_deref(),
                }),
            )
            .await
            .context("failed to build escalation search plan")?;
        let weather_hint = build_weather_hint(selected_market);
        let evidence = self
            .collect_search_evidence(run_id, &query_plan, sources, weather_hint.as_ref())
            .await
            .context("failed to collect escalation search evidence")?;
        Ok((evidence, prompt, raw))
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

/// Disambiguating detail for a pinned market — Polymarket reuses generic
/// question text verbatim across many fixtures (e.g. every game gets a
/// "Team to win the second half?" market), so the end_date is what actually
/// tells the search step which specific event this is.
fn market_context_line(market: &MarketCandidate) -> String {
    format!(
        "Selected Polymarket market: {}\nMarket end date: {}",
        market.question.trim(),
        market
            .end_date
            .map(|end_date| end_date.to_rfc3339())
            .unwrap_or_else(|| "unknown".to_string())
    )
}

/// Used for the very first (pre-search) keyword-extraction call when the
/// market is already known (scanner-pinned) — see the call site in
/// `run_with_pinned_market` for why this disambiguation matters.
fn disambiguated_search_question(question: &str, market: &MarketCandidate) -> String {
    format!(
        "{}\n{}\nPreserve discriminating terms such as thresholds, spreads, exact scores, halves, dates, teams, assets, and locations — this exact market, not a similarly-titled one for a different event.",
        question.trim(),
        market_context_line(market)
    )
}

fn escalation_review_search_question(question: &str, selected_market: &MarketCandidate) -> String {
    format!(
        "Review the exact Polymarket market for a possible trade.\nOriginal scanner question: {}\n{}\nSearch for current, authoritative evidence that directly resolves or prices this exact YES/NO condition. Preserve discriminating terms such as thresholds, spreads, exact scores, halves, dates, teams, assets, and locations.",
        question.trim(),
        market_context_line(selected_market)
    )
}

fn merge_search_evidence(target: &mut SearchEvidenceBundle, supplemental: SearchEvidenceBundle) {
    for keyword in supplemental.query_plan.keywords {
        push_unique_string(&mut target.query_plan.keywords, keyword);
    }
    for query in supplemental.query_plan.search_queries {
        push_unique_string(&mut target.query_plan.search_queries, query);
    }
    target.responses.extend(supplemental.responses);
}

fn llm_output_error(raw: &Value) -> Option<&str> {
    raw.get("error").and_then(Value::as_str)
}

fn push_unique_string(values: &mut Vec<String>, value: String) {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return;
    }
    if !values.iter().any(|existing| existing == trimmed) {
        values.push(trimmed.to_string());
    }
}

pub async fn load_config(path: &Path) -> Result<SystemConfig> {
    let content = fs::read_to_string(path)
        .await
        .with_context(|| format!("failed to read config {}", path.display()))?;
    let mut config: SystemConfig = toml::from_str(&content)
        .with_context(|| format!("failed to parse config {}", path.display()))?;
    apply_env_overrides(&mut config);
    normalize_config(&mut config);
    Ok(config)
}

fn apply_env_overrides(config: &mut SystemConfig) {
    if let Some(base_url) = first_env_value(&[
        "OPENAI_BASE_URL",
        "ANTHROPIC_BASE_URL",
        "AI_POLYMARKET_LLM_BASE_URL",
    ]) {
        config.llm.base_url = base_url;
    }
    if let Some(model) =
        first_env_value(&["OPENAI_MODEL", "ANTHROPIC_MODEL", "AI_POLYMARKET_LLM_MODEL"])
    {
        config.llm.model = model;
    }
    if let Some(reasoning_effort) = first_env_value(&[
        "OPENAI_REASONING_EFFORT",
        "ANTHROPIC_REASONING_EFFORT",
        "AI_POLYMARKET_LLM_REASONING_EFFORT",
    ]) {
        config.llm.reasoning_effort = Some(reasoning_effort);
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
    if let Some(value) = u64_env_value("AI_POLYMARKET_MAX_MARKET_TIME_TO_CLOSE_SECONDS") {
        config.risk.max_market_time_to_close_seconds = value;
    }
    if let Some(value) = u64_env_value("AI_POLYMARKET_NEAR_CLOSE_WINDOW_SECONDS") {
        config.risk.near_close_window_seconds = value;
    }
    if let Some(value) = f64_env_value("AI_POLYMARKET_MIN_NEAR_CLOSE_PROBABILITY_EDGE") {
        config.risk.min_near_close_probability_edge = value;
    }
    if let Some(value) = f64_env_value("AI_POLYMARKET_MAX_NEAR_CLOSE_SIDE_PRICE") {
        config.risk.max_near_close_side_price = value;
    }
    if let Some(value) = usize_env_value("AI_POLYMARKET_MIN_EVIDENCE_ITEMS") {
        config.risk.min_evidence_items = value;
    }
    if let Some(value) = usize_env_value("AI_POLYMARKET_MIN_EVIDENCE_SOURCES") {
        config.risk.min_evidence_sources = value;
    }
    if let Some(value) = f64_env_value("AI_POLYMARKET_LOW_EVIDENCE_SOURCE_ORDER_FRACTION") {
        config.risk.low_evidence_source_order_fraction = value;
    }
    if let Some(enabled) = bool_env_value("AI_POLYMARKET_MONITOR_ENABLED") {
        config.monitor.enabled = enabled;
    }
    if let Some(interval_seconds) = u64_env_value("AI_POLYMARKET_MONITOR_INTERVAL_SECONDS") {
        config.monitor.interval_seconds = interval_seconds;
    }
    if let Some(execution_mode) = execution_mode_env_value("AI_POLYMARKET_MONITOR_EXECUTION_MODE") {
        config.monitor.execution_mode = execution_mode;
    }
    if let Some(value) = usize_env_value("AI_POLYMARKET_MONITOR_MAX_POSITIONS_PER_CYCLE") {
        config.monitor.max_positions_per_cycle = value;
    }
    if let Some(value) = f64_env_value("AI_POLYMARKET_MONITOR_EXIT_ORDER_FRACTION") {
        config.monitor.exit_order_fraction = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_MONITOR_AI_ANALYSIS_ENABLED") {
        config.monitor.ai_analysis_enabled = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_MONITOR_EXIT_ON_STOP_LOSS") {
        config.monitor.exit_on_stop_loss = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_MONITOR_EXIT_ON_PROBABILITY_DETERIORATION") {
        config.monitor.exit_on_probability_deterioration = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_MONITOR_SKIP_EXPIRED_MARKETS") {
        config.monitor.skip_expired_markets = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_TRADE_EXECUTION_PROVIDER") {
        config.trade_execution.provider = value;
    }
    if let Some(value) = first_env_value(&["CLOB_API_URL", "AI_POLYMARKET_CLOB_API_URL"]) {
        config.trade_execution.clob_api_url = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_PRIVATE_KEY_ENV") {
        config.trade_execution.private_key_env = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_FUNDER_ENV") {
        config.trade_execution.funder_env = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_CLOB_SIGNATURE_TYPE") {
        config.trade_execution.signature_type = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_CLEANUP_ENABLED") {
        config.cleanup.enabled = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_CLEANUP_PROVIDER") {
        config.cleanup.provider = value;
    }
    if let Some(value) = execution_mode_env_value("AI_POLYMARKET_CLEANUP_EXECUTION_MODE") {
        config.cleanup.execution_mode = value;
    }
    if let Some(value) = usize_env_value("AI_POLYMARKET_CLEANUP_MAX_ACTIONS_PER_CYCLE") {
        config.cleanup.max_actions_per_cycle = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_ALLOW_LIVE_CLEANUP") {
        config.cleanup.allow_live_cleanup = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_CLEANUP_RPC_URL_ENV") {
        config.cleanup.rpc_url_env = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_CLEANUP_PRIVATE_KEY_ENV") {
        config.cleanup.private_key_env = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_CLEANUP_FUNDER_ENV") {
        config.cleanup.funder_env = value;
    }
    if let Some(value) = u64_env_value("AI_POLYMARKET_CLEANUP_CHAIN_ID") {
        config.cleanup.chain_id = value;
    }
    if let Some(value) = env_value("AI_POLYMARKET_CLEANUP_COLLATERAL_TOKEN") {
        config.cleanup.collateral_token = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_ALLOW_PROXY_WALLET_DIRECT_CLEANUP") {
        config.cleanup.allow_proxy_wallet_direct_cleanup = value;
    }
    if let Some(value) = bool_env_value("AI_POLYMARKET_ALLOW_NEGATIVE_RISK_CLEANUP") {
        config.cleanup.allow_negative_risk_cleanup = value;
    }
}

fn normalize_config(config: &mut SystemConfig) {
    normalize_optional_string(&mut config.application.api_key_env);
    normalize_optional_string(&mut config.llm.reasoning_effort);
    normalize_optional_string(&mut config.account.user_address);
    normalize_optional_string(&mut config.account.funder_address);
    config.cleanup.provider = config.cleanup.provider.trim().to_string();
    config.cleanup.rpc_url_env = config.cleanup.rpc_url_env.trim().to_string();
    config.cleanup.private_key_env = config.cleanup.private_key_env.trim().to_string();
    config.cleanup.funder_env = config.cleanup.funder_env.trim().to_string();
    config.cleanup.collateral_token = config.cleanup.collateral_token.trim().to_string();
}

fn normalize_optional_string(value: &mut Option<String>) {
    *value = value
        .take()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
}

fn redact_optional_address(value: Option<&str>) -> String {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return "not_configured".to_string();
    };
    redact_address(value)
}

fn redact_address(value: &str) -> String {
    let value = value.trim();
    if value.len() <= 10 {
        return "configured".to_string();
    }
    format!("{}...{}", &value[..6], &value[value.len() - 4..])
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

fn u64_env_value(name: &str) -> Option<u64> {
    env_value(name).and_then(|value| value.parse::<u64>().ok())
}

fn usize_env_value(name: &str) -> Option<usize> {
    env_value(name).and_then(|value| value.parse::<usize>().ok())
}

fn execution_mode_env_value(name: &str) -> Option<ExecutionMode> {
    env_value(name).and_then(|value| match value.to_ascii_lowercase().as_str() {
        "research_only" | "research-only" | "research" => Some(ExecutionMode::ResearchOnly),
        "dry_run" | "dry-run" | "dryrun" => Some(ExecutionMode::DryRun),
        "live_trade" | "live-trade" | "live" => Some(ExecutionMode::LiveTrade),
        _ => None,
    })
}

const DEFAULT_OPENAI_BASE_URL: &str = "https://api.openai.com/v1/responses";
const DEFAULT_ANTHROPIC_BASE_URL: &str = "https://api.anthropic.com/v1/messages";
const DEFAULT_CHAT_COMPLETIONS_BASE_URL: &str = "https://integrate.api.nvidia.com/v1/chat/completions";

/// Build the LLM provider as a failover pool: the primary `[llm]` backend first,
/// then each `[[llm.fallback]]` in order. A single backend is returned directly;
/// two or more are wrapped in an [`LlmProviderPool`] so a failing backend falls
/// through to the next.
fn build_llm_provider(config: &SystemConfig) -> Result<Arc<dyn LlmProvider>> {
    let mut backends = Vec::with_capacity(1 + config.llm.fallback.len());
    backends.push(
        build_pooled_backend(
            &config.llm.provider,
            &config.llm.model,
            config.llm.reasoning_effort.clone(),
            Some(config.llm.api_key_env.clone()),
            Some(config.llm.base_url.clone()),
            false,
        )
        .context("failed to build primary LLM backend")?,
    );

    for (index, fallback) in config.llm.fallback.iter().enumerate() {
        backends.push(
            build_pooled_backend(
                &fallback.provider,
                &fallback.model,
                fallback.reasoning_effort.clone(),
                fallback.api_key_env.clone(),
                fallback.base_url.clone(),
                fallback.web_search,
            )
            .with_context(|| format!("failed to build LLM fallback backend #{}", index + 1))?,
        );
    }

    if backends.len() == 1 {
        Ok(backends
            .pop()
            .expect("pool has exactly one backend")
            .provider)
    } else {
        Ok(Arc::new(LlmProviderPool::new(backends)?))
    }
}

/// Construct one pool backend. `api_key_env`/`base_url` fall back to
/// provider-appropriate defaults when unset or blank, so a fallback table can be
/// as terse as `provider`/`model`.
fn build_pooled_backend(
    provider: &str,
    model: &str,
    reasoning_effort: Option<String>,
    api_key_env: Option<String>,
    base_url: Option<String>,
    web_search: bool,
) -> Result<PooledBackend> {
    let base_url = base_url.filter(|url| !url.trim().is_empty());

    match provider {
        "heuristic" => Ok(PooledBackend::new(
            "heuristic",
            Arc::new(HeuristicLlmProvider),
        )),
        "openai" => {
            let api_key_env = api_key_env.unwrap_or_else(|| "OPENAI_API_KEY".to_string());
            let api_key = read_api_key(provider, &api_key_env)?;
            let base_url = base_url.unwrap_or_else(|| DEFAULT_OPENAI_BASE_URL.to_string());
            Ok(PooledBackend::new(
                "openai",
                Arc::new(
                    OpenAiResponsesProvider::new(base_url, model.to_string(), api_key)
                        .with_reasoning_effort(reasoning_effort)
                        .with_web_search(web_search),
                ),
            ))
        }
        "anthropic" | "claudecode" | "claude" => {
            let api_key_env = api_key_env.unwrap_or_else(|| "ANTHROPIC_API_KEY".to_string());
            let api_key = read_api_key(provider, &api_key_env)?;
            let base_url = base_url.unwrap_or_else(|| DEFAULT_ANTHROPIC_BASE_URL.to_string());
            Ok(PooledBackend::new(
                "claudecode",
                Arc::new(
                    AnthropicMessagesProvider::new(base_url, model.to_string(), api_key)
                        .with_reasoning_effort(reasoning_effort),
                ),
            ))
        }
        // Classic OpenAI Chat Completions wire shape (not the Responses shape
        // "openai" uses above) — today only NVIDIA-hosted models (e.g.
        // Nemotron) use this, but the provider itself is shape-generic.
        "chat_completions" => {
            let api_key_env = api_key_env.unwrap_or_else(|| "NVIDIA_API_KEY".to_string());
            let api_key = read_api_key(provider, &api_key_env)?;
            let base_url = base_url.unwrap_or_else(|| DEFAULT_CHAT_COMPLETIONS_BASE_URL.to_string());
            Ok(PooledBackend::new(
                "chat_completions",
                Arc::new(ChatCompletionsProvider::new(base_url, model.to_string(), api_key)),
            ))
        }
        other => Err(anyhow!("unsupported LLM provider '{other}'")),
    }
}

fn read_api_key(provider: &str, api_key_env: &str) -> Result<String> {
    std::env::var(api_key_env).with_context(|| {
        format!("LLM provider is {provider} but environment variable {api_key_env} is not set")
    })
}

fn build_trade_executor(config: &SystemConfig) -> Result<Arc<dyn TradeExecutor>> {
    match config.trade_execution.provider.as_str() {
        "guarded" | "dry_run" => Ok(Arc::new(GuardedTradeEngine)),
        "polymarket_clob" | "clob" => Ok(Arc::new(PolymarketClobTradeEngine::new(
            config.trade_execution.clob_api_url.clone(),
            config.trade_execution.private_key_env.clone(),
            config.trade_execution.funder_env.clone(),
            ClobSignatureType::parse(&config.trade_execution.signature_type)?,
        ))),
        other => Err(anyhow!("unsupported trade execution provider '{other}'")),
    }
}

fn build_cleanup_executor(config: &SystemConfig) -> Result<Arc<dyn PositionCleanupExecutor>> {
    match config.cleanup.provider.as_str() {
        "guarded" | "dry_run" => Ok(Arc::new(GuardedPositionCleanupEngine)),
        "polymarket_ctf" | "ctf" => Ok(Arc::new(PolymarketCtfCleanupEngine::new(
            config.cleanup.rpc_url_env.clone(),
            config.cleanup.private_key_env.clone(),
            config.cleanup.funder_env.clone(),
            config.cleanup.chain_id,
            config.cleanup.collateral_token.clone(),
            config.cleanup.allow_live_cleanup,
            config.cleanup.allow_proxy_wallet_direct_cleanup,
            config.cleanup.allow_negative_risk_cleanup,
        ))),
        other => Err(anyhow!("unsupported cleanup provider '{other}'")),
    }
}

fn monitor_cleanup_notes(position: &AccountPositionSnapshot, base_note: &str) -> Vec<String> {
    let mut notes = vec![base_note.to_string()];
    notes.extend(monitor_usdc_conversion_notes(position));
    notes
}

fn monitor_usdc_conversion_notes(position: &AccountPositionSnapshot) -> Vec<String> {
    let mut notes = Vec::new();
    if position.redeemable == Some(true) {
        notes.push(
            "convert_to_usdc_required=true: position is redeemable according to account API"
                .to_string(),
        );
    }
    if position.mergeable == Some(true) {
        notes.push(
            "convert_to_usdc_required=true: position is mergeable according to account API"
                .to_string(),
        );
    }
    if monitor_account_position_is_closed_or_expired(position) {
        notes.push(
            "open_market_slot_released=true: account position is closed, inactive, or past endDate"
                .to_string(),
        );
    } else if !notes.is_empty() {
        notes.push(
            "open_market_slot_released=true: redeemable/mergeable positions are excluded from PortfolioSnapshot open-market limits".to_string(),
        );
    }
    notes
}

fn monitor_account_position_is_closed_or_expired(position: &AccountPositionSnapshot) -> bool {
    if read_bool_field(&position.raw, &["closed", "marketClosed"]) == Some(true) {
        return true;
    }
    if read_bool_field(&position.raw, &["active", "marketActive"]) == Some(false) {
        return true;
    }
    let Some(end_date) = read_string_field(
        &position.raw,
        &["endDate", "end_date", "marketEndDate", "market_end_date"],
    ) else {
        return false;
    };
    chrono::DateTime::parse_from_rfc3339(&end_date)
        .map(|end_date| end_date.with_timezone(&Utc) <= Utc::now())
        .unwrap_or(false)
}

fn read_string_field(value: &Value, fields: &[&str]) -> Option<String> {
    fields.iter().find_map(|field| {
        value
            .get(*field)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
    })
}

fn read_bool_field(value: &Value, fields: &[&str]) -> Option<bool> {
    fields.iter().find_map(|field| {
        value.get(*field).and_then(|value| {
            value.as_bool().or_else(|| {
                value
                    .as_str()
                    .and_then(|text| match text.trim().to_ascii_lowercase().as_str() {
                        "true" | "1" | "yes" => Some(true),
                        "false" | "0" | "no" => Some(false),
                        _ => None,
                    })
            })
        })
    })
}

fn failed_monitor_position_report(
    position: &AccountPositionSnapshot,
    note: String,
    limits: shared_types::RiskLimits,
) -> MonitorPositionReport {
    MonitorPositionReport {
        market_state: MonitorMarketState::Unmatched,
        market_id: position
            .condition_id
            .clone()
            .or_else(|| position.slug.clone())
            .unwrap_or_else(|| "unknown-market".to_string()),
        condition_id: position.condition_id.clone(),
        token_id: position.asset.clone(),
        side: side_from_account_position(position),
        title: position.title.clone(),
        size: position.size,
        average_price: position.average_price,
        current_price: position.current_price,
        total_pnl: position.realized_pnl + position.cash_pnl,
        decision: TradeDecision::conservative_no_trade(note.clone()),
        risk_result: RiskResult::rejected("monitor_position_failed", note.clone(), limits),
        order_request: None,
        order_response: None,
        cleanup_request: None,
        cleanup_response: None,
        audit_path: None,
        trading_record_path: None,
        cleanup_required: true,
        notes: vec![note],
    }
}

fn position_snapshot_from_account_position(
    position: &AccountPositionSnapshot,
) -> Option<PositionSnapshot> {
    let side = side_from_account_position(position)?;
    let token_id = position.asset.clone()?;
    let market_id = position
        .condition_id
        .clone()
        .or_else(|| position.slug.clone())
        .unwrap_or_else(|| "unknown-market".to_string());

    Some(PositionSnapshot {
        market_id,
        token_id,
        side,
        size: position.size,
        average_price: position.average_price,
        current_price: position.current_price,
        realized_pnl: position.realized_pnl,
        unrealized_pnl: position.cash_pnl,
        entry_held_side_probability: None,
        entry_edge: None,
        entry_decision_run_id: None,
        entry_source_tag_ids: Vec::new(),
    })
}

fn monitor_question_for_position(position: &AccountPositionSnapshot) -> String {
    position
        .title
        .clone()
        .or_else(|| position.slug.clone())
        .or_else(|| position.condition_id.clone())
        .unwrap_or_else(|| "held Polymarket position".to_string())
}

/// Looks up the Gamma `market_id` a still-held position was originally entered
/// under, scanning `trading_record_store`'s history for the most recent record
/// whose `selected_condition_id` matches. Cached per `condition_id` since the
/// mapping never changes and the history file only grows.
async fn recover_market_id_from_history(
    trading_record_store: &FileTradingRecordStore,
    cache: &Mutex<BTreeMap<String, String>>,
    account: &AccountIdentity,
    condition_id: &str,
) -> Option<String> {
    if let Some(cached) = cache.lock().await.get(condition_id).cloned() {
        return Some(cached);
    }

    let history = trading_record_store
        .list_trading_records(account, MARKET_ID_RECOVERY_HISTORY_LIMIT)
        .await
        .ok()?;
    let market_id = history
        .records
        .iter()
        .rev()
        .find(|record| record.selected_condition_id.as_deref() == Some(condition_id))
        .and_then(|record| record.selected_market_id.clone())?;

    cache
        .lock()
        .await
        .insert(condition_id.to_string(), market_id.clone());
    Some(market_id)
}

/// Recovers the Gamma tag_ids `condition_id`'s market was fetched under at
/// entry time from trading-record history — see
/// `TradingAgent::recover_entry_source_tag_ids` (a thin wrapper over this)
/// and `AiTradingRecord.selected_market_source_tag_ids` for why this exists.
/// Unlike `recover_market_id_from_history`, an unmatched condition_id
/// resolves to an empty `Vec` (not found is not an error — e.g. a position
/// opened before this field existed), and the cache always stores a hit
/// once looked up, positive or empty, since a rescan won't change the
/// answer for a condition_id no longer being actively traded.
async fn recover_entry_source_tag_ids_from_history(
    trading_record_store: &FileTradingRecordStore,
    cache: &Mutex<BTreeMap<String, Vec<i64>>>,
    account: &AccountIdentity,
    condition_id: &str,
) -> Vec<i64> {
    if let Some(cached) = cache.lock().await.get(condition_id).cloned() {
        return cached;
    }

    let tag_ids = trading_record_store
        .list_trading_records(account, MARKET_ID_RECOVERY_HISTORY_LIMIT)
        .await
        .ok()
        .and_then(|history| {
            history
                .records
                .iter()
                .rev()
                .find(|record| record.selected_condition_id.as_deref() == Some(condition_id))
                .map(|record| record.selected_market_source_tag_ids.clone())
        })
        .unwrap_or_default();

    cache
        .lock()
        .await
        .insert(condition_id.to_string(), tag_ids.clone());
    tag_ids
}

fn select_market_for_account_position(
    account_position: &AccountPositionSnapshot,
    position: &PositionSnapshot,
    candidates: &[MarketCandidate],
) -> Option<MarketCandidate> {
    // No `.or_else(|| candidates.first().cloned())` fallback here — that used
    // to silently accept whatever Polymarket's fuzzy title/keyword search
    // returned first even when NONE of the candidates actually matched this
    // position's condition_id/slug/token_id. Confirmed live: a held position
    // titled "England to win the second half?" got matched to an unrelated
    // "Bank of England interest rates" market this way (both titles contain
    // "England"; Gamma's public-search has no way to know these are
    // different events). Returning `None` here correctly falls through to
    // `refresh_market_from_trading_history` in `monitor_position`, which
    // recovers the market_id by an exact condition_id lookup against this
    // account's own entry history — the same disambiguation principle as
    // the search-plan fix, applied to position resolution instead of
    // evidence gathering.
    candidates
        .iter()
        .find(|candidate| market_candidate_matches_position(account_position, position, candidate))
        .cloned()
}

fn market_candidate_matches_position(
    account_position: &AccountPositionSnapshot,
    position: &PositionSnapshot,
    candidate: &MarketCandidate,
) -> bool {
    account_position
        .condition_id
        .as_deref()
        .is_some_and(|condition_id| candidate.condition_id.as_deref() == Some(condition_id))
        || account_position
            .slug
            .as_deref()
            .is_some_and(|slug| candidate.slug.as_deref() == Some(slug))
        || candidate.yes_token_id.as_deref() == Some(position.token_id.as_str())
        || candidate.no_token_id.as_deref() == Some(position.token_id.as_str())
}

fn monitor_market_state(market: &MarketCandidate) -> MonitorMarketState {
    if market.closed || !market.active || market.accepting_orders == Some(false) {
        return MonitorMarketState::Closed;
    }
    if market
        .end_date
        .is_some_and(|end_date| end_date <= Utc::now())
    {
        return MonitorMarketState::Expired;
    }
    MonitorMarketState::Active
}

fn position_context_for_monitor(
    account_position: &AccountPositionSnapshot,
    position: &PositionSnapshot,
    limits: &shared_types::RiskLimits,
    stop_loss_review_eligible: bool,
) -> String {
    let held_side = match position.side {
        TradeSide::Yes => "YES",
        TradeSide::No => "NO",
    };
    let total_pnl = account_position.realized_pnl + account_position.cash_pnl;
    let stop_loss = monitor_stop_loss_reason(position, limits)
        .unwrap_or_else(|| "stop_loss_triggered=false".to_string());
    // Only appended for tag-listed markets (`stop_loss_llm_review_tag_ids`,
    // today just weather/84) — a price move against the position here can be
    // normal NegRisk multi-bucket probability redistribution, not evidence
    // the original call was wrong. Confirmed live 2026-07-27: the
    // forecast-informed call was correct 65.5% of the time at resolution,
    // but the deterministic stop-loss alone was tripping far more often.
    let review_note = if stop_loss_review_eligible {
        " This market is one of several mutually-exclusive sibling brackets \
        for the same underlying question (e.g. temperature buckets for the \
        same city/date) — its price can swing significantly as probability \
        redistributes across those siblings even when the forecast/evidence \
        for this specific bracket hasn't changed. Decide based on the fresh \
        evidence below, not the price move by itself."
    } else {
        ""
    };
    format!(
        "Existing position: held_side={held_side}, token_id={}, size={:.4}, average_price={:.4}, current_price={:.4}, realized_pnl={:.4}, unrealized_pnl={:.4}, total_pnl={:.4}. {stop_loss}.{review_note} If the held side is no longer supported, recommend sell_{}; do not recommend buying the opposite side.",
        position.token_id,
        position.size,
        position.average_price,
        position.current_price,
        position.realized_pnl,
        position.unrealized_pnl,
        total_pnl,
        match position.side {
            TradeSide::Yes => "yes",
            TradeSide::No => "no",
        }
    )
}

fn monitor_risk_only_decision(
    position: &PositionSnapshot,
    limits: &shared_types::RiskLimits,
    monitor: &shared_types::MonitorConfig,
) -> (TradeDecision, Vec<String>) {
    let mut decision = TradeDecision::conservative_no_trade(
        "Position monitor AI analysis is disabled; holding unless deterministic stop-loss or take-profit risk limits require an exit.",
    );
    let mut notes = vec![
        "monitor_ai_analysis_enabled=false; skipped search evidence and LLM position analysis"
            .to_string(),
    ];

    if let Some(reason) = monitor_stop_loss_reason(position, limits) {
        notes.push(reason.clone());
        if monitor.exit_on_stop_loss {
            force_exit_decision(&mut decision, position, reason);
        }
    } else if let Some(reason) = monitor_take_profit_reason(position, limits) {
        notes.push(reason.clone());
        if monitor.exit_on_take_profit {
            force_exit_decision(&mut decision, position, reason);
        }
    } else {
        notes.push(
            "stop_loss_triggered=false; take_profit_triggered=false; no AI probability-deterioration check was run"
                .to_string(),
        );
    }

    (decision, notes)
}

/// Build a minimal `MarketCandidate` directly from an already-held position's
/// own account-API data (no Gamma call needed), so a deterministic stop-loss
/// or take-profit exit can still be attempted when the market cannot be
/// matched via search or id-based refresh at all. `price_updated_at` is
/// stamped `now` since it reflects the freshly-fetched account/CLOB position
/// price, not a stale Gamma quote.
fn placeholder_market_from_position(
    account_position: &AccountPositionSnapshot,
    position: &PositionSnapshot,
) -> MarketCandidate {
    let (yes_token_id, yes_price, no_token_id, no_price) = match position.side {
        TradeSide::Yes => (
            Some(position.token_id.clone()),
            Some(position.current_price),
            None,
            None,
        ),
        TradeSide::No => (
            None,
            None,
            Some(position.token_id.clone()),
            Some(position.current_price),
        ),
    };
    MarketCandidate {
        market_id: position.market_id.clone(),
        condition_id: account_position.condition_id.clone(),
        question: monitor_question_for_position(account_position),
        slug: account_position.slug.clone(),
        yes_token_id,
        no_token_id,
        yes_price,
        no_price,
        liquidity: None,
        active: true,
        closed: false,
        accepting_orders: None,
        price_updated_at: Some(Utc::now()),
        end_date: None,
        match_score: 0.0,
        rationale: "synthesized from held position's own account-snapshot price after market-matching failed via search and id-based refresh; used only to evaluate/execute a deterministic stop-loss or take-profit exit".to_string(),
        raw_market: Value::Null,
        source_tag_ids: Vec::new(),
    }
}

/// Unconditional loss checks — always force an exit regardless of any LLM
/// stop-loss review (`monitor.stop_loss_llm_review_tag_ids`), no debounce.
/// The backstop that guarantees a reviewed position can never ride a loss
/// past this point no matter what the review decides (see
/// `RiskLimits::stop_loss_hard_ceiling_fraction`).
fn monitor_hard_stop_loss_reason(
    position: &PositionSnapshot,
    limits: &shared_types::RiskLimits,
) -> Option<String> {
    if position.unrealized_pnl <= -limits.max_unrealized_loss_per_market {
        return Some(format!(
            "stop_loss_triggered=true: unrealized_pnl {:.4} breached max_unrealized_loss_per_market {:.4}",
            position.unrealized_pnl, limits.max_unrealized_loss_per_market
        ));
    }
    if position.unrealized_loss_fraction() >= limits.stop_loss_hard_ceiling_fraction {
        return Some(format!(
            "stop_loss_triggered=true: unrealized loss fraction {:.4} breached stop_loss_hard_ceiling_fraction {:.4}",
            position.unrealized_loss_fraction(),
            limits.stop_loss_hard_ceiling_fraction
        ));
    }
    None
}

/// Soft threshold — for positions not eligible for the LLM stop-loss review
/// (or not tagged into it), this still forces an immediate exit exactly as
/// before. For eligible positions, crossing this is what triggers a review
/// instead of an immediate exit — see `is_stop_loss_review_eligible`.
fn monitor_stop_loss_reason(
    position: &PositionSnapshot,
    limits: &shared_types::RiskLimits,
) -> Option<String> {
    if position.unrealized_loss_fraction() >= limits.stop_loss_fraction {
        return Some(format!(
            "stop_loss_triggered=true: unrealized loss fraction {:.4} breached stop_loss_fraction {:.4}",
            position.unrealized_loss_fraction(),
            limits.stop_loss_fraction
        ));
    }
    None
}

fn monitor_take_profit_reason(
    position: &PositionSnapshot,
    limits: &shared_types::RiskLimits,
) -> Option<String> {
    if position.unrealized_gain_fraction() >= limits.take_profit_fraction {
        return Some(format!(
            "take_profit_triggered=true: unrealized gain fraction {:.4} reached take_profit_fraction {:.4}",
            position.unrealized_gain_fraction(),
            limits.take_profit_fraction
        ));
    }
    // A position entered at a high price (e.g. 0.80) can never reach a large
    // take_profit_fraction since price is capped at 1.0, even once the market
    // is effectively decided. This second, independent trigger fires purely
    // off the held token's own price approaching its terminal value, with no
    // minimum-gain requirement.
    if position.current_price >= limits.take_profit_price_threshold {
        return Some(format!(
            "take_profit_triggered=true: current_price {:.4} reached near-certain take_profit_price_threshold {:.4}",
            position.current_price, limits.take_profit_price_threshold
        ));
    }
    None
}

fn monitor_probability_exit_reason(
    position: &PositionSnapshot,
    decision: &TradeDecision,
    limits: &shared_types::RiskLimits,
) -> Option<String> {
    if !decision.confidence.is_finite() || decision.confidence < limits.min_confidence {
        return None;
    }
    let held_side_probability = held_side_probability_for(&position.side, decision.probability)?;
    if held_side_probability < limits.min_held_side_probability {
        return Some(format!(
            "held-side probability {:.4} is below configured floor {:.4}",
            held_side_probability, limits.min_held_side_probability
        ));
    }
    let min_probability_at_cost = (position.average_price + limits.min_held_position_edge).min(1.0);
    if held_side_probability < min_probability_at_cost {
        return Some(format!(
            "held-side probability {:.4} is below average entry price {:.4} plus required held-position edge {:.4}",
            held_side_probability, position.average_price, limits.min_held_position_edge
        ));
    }
    if let Some(entry_held_side_probability) = position.entry_held_side_probability {
        let deterioration = entry_held_side_probability - held_side_probability;
        if deterioration > limits.max_probability_deterioration {
            return Some(format!(
                "held-side probability deteriorated from {:.4} to {:.4}, exceeding limit {:.4}",
                entry_held_side_probability,
                held_side_probability,
                limits.max_probability_deterioration
            ));
        }
    }
    None
}

fn normalize_monitor_decision(decision: &mut TradeDecision, position: &PositionSnapshot) {
    if decision.action.is_buy() {
        decision.action = TradeAction::NoTrade;
        decision
            .reasoning
            .push_str(" Position monitor does not average into held positions; buy action downgraded to no_trade.");
        return;
    }

    match (&decision.action, &position.side) {
        (TradeAction::SellYes, TradeSide::Yes) | (TradeAction::SellNo, TradeSide::No) => {}
        (TradeAction::SellYes | TradeAction::SellNo, _) => {
            decision.action = TradeAction::NeedsReview;
            decision
                .reasoning
                .push_str(" Sell action did not match held side; downgraded to needs_review.");
        }
        _ => {}
    }
}

fn force_exit_decision(decision: &mut TradeDecision, position: &PositionSnapshot, reason: String) {
    decision.action = sell_action_for_position(position);
    decision.confidence = decision.confidence.max(1.0);
    decision.reasoning = format!(
        "{} Position monitor forced an exit for capital preservation: {}.",
        decision.reasoning, reason
    );
}

fn sell_action_for_position(position: &PositionSnapshot) -> TradeAction {
    match position.side {
        TradeSide::Yes => TradeAction::SellYes,
        TradeSide::No => TradeAction::SellNo,
    }
}

/// Randomly pick up to `k` markets from `universe`. Uses a time-seeded LCG
/// Fisher-Yates shuffle so each scanner round samples a different subset (the
/// whole point: top-N by volume would re-check the same markets forever). No
/// crypto strength needed — this only decides which markets to analyze, and
/// every analysis is independently risk-gated.
/// Whether a market is worth spending a scanner analysis on based on price.
/// A side already priced at an extreme (yes_price <= 0.05 or >= 0.95) is
/// effectively resolved: no tradable edge remains and the risk layer would
/// reject any order, so the scanner drops it before sampling. Markets with no
/// usable price are also skipped since they cannot be priced or traded.
fn is_tradable_scanner_price(yes_price: Option<f64>) -> bool {
    matches!(yes_price, Some(price) if price > 0.05 && price < 0.95)
}

/// Whether a market's question belongs to a category the search backend
/// structurally cannot source evidence for. Confirmed against a day of
/// production audit records: narrow-window crypto price-bracket questions
/// ("will the price of Bitcoin be between/above/below $X on <near date>") and
/// individual-player statistical prop bets ("Name: N+ shots/assists/...")
/// returned 0-3 relevant evidence items (risk gate requires
/// `min_evidence_items`, 5 in production) in every sampled case that day,
/// even after the escalation judge's own supplemental search round — no news
/// or odds source publishes ahead-of-time coverage for a specific price
/// bracket or an individual prop stat, so a second search attempt doesn't
/// help. These made up over a third of that day's scanned candidates and a
/// third of judge-escalation calls while producing zero executable trades,
/// so the scanner drops them before spending any screener/judge call.
fn is_evidence_starved_category(question: &str) -> bool {
    let q = question.to_lowercase();
    // 2026-07-23: broadened after a 6-day/1,789-candidate audit review found
    // 220 occurrences of this same evidence-starved shape slipping through
    // the original narrower check — "reach $X"/"dip to $X" phrasing (not
    // gated behind "price of", unlike between/above/below) and altcoins
    // beyond BTC/ETH (confirmed live: Solana, XRP) — 0 of those 220 ever
    // traded, and 79 wasted a full judge-escalation call. Coin names are
    // matched in full ("solana", not "sol") to avoid colliding with unrelated
    // words; "reach $"/"dip to $" require the dollar sign immediately after
    // so a legitimate question like "will regulators reach a decision on
    // Bitcoin ETF approval?" isn't caught by the bare word "reach".
    let mentions_crypto = q.contains("bitcoin")
        || q.contains("ethereum")
        || q.contains("btc")
        || q.contains("eth")
        || q.contains("solana")
        || q.contains("xrp")
        || q.contains("dogecoin")
        || q.contains("cardano");
    let crypto_price_bracket = q.contains("price of")
        && (q.contains("between") || q.contains("above") || q.contains("below"));
    let crypto_price_target = q.contains("reach $") || q.contains("dip to $");
    if mentions_crypto && (crypto_price_bracket || crypto_price_target) {
        return true;
    }
    // Sports/esports betting-proposition lines (spreads, totals, exact scores,
    // esports best-of-N matches): a 2026-07-21 audit review found these also
    // consistently returned 0 evidence items — general web/news search has no
    // coverage for a specific point-spread line or a single esports match's
    // odds, only final results after the fact. Deliberately narrower than a
    // bare "o/u"/"over/under" substring check: the existing test below asserts
    // a named-matchup O/U market ("France vs. England: O/U ... Total Corners")
    // should NOT be pre-filtered, since a high-profile matchup can still have
    // enough general match-preview coverage even for a specific total line —
    // only the label prefixes and esports best-of-N marker below are reliable
    // enough on their own to skip the call.
    let sports_betting_prop = q.starts_with("spread:")
        || q.starts_with("exact score:")
        || q.starts_with("map ")
        || q.starts_with("games total:")
        || q.contains("(bo1)")
        || q.contains("(bo3)")
        || q.contains("(bo5)")
        || q.contains("(bo7)");
    if sports_betting_prop {
        return true;
    }
    // Individual player prop: "<Name>: N+ <stat>", e.g. "Lamine Yamal: 3+ shots".
    if let Some((_, stat_clause)) = question.split_once(": ") {
        let stat_clause = stat_clause.trim();
        let digits_end = stat_clause
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(0);
        if digits_end > 0 && stat_clause[digits_end..].starts_with('+') {
            return true;
        }
    }
    // Social-media post-count bracket props ("Will <person> post N-M tweets
    // from <date> to <date>?"): a 2026-07-22 universe audit (Gamma events,
    // filtered to the scanner's own liquidity/close-window criteria) found
    // this single question pattern produced 31 of 224 matching markets —
    // 14% of the whole real candidate pool — all guaranteed 0-evidence, same
    // reasoning as the player-prop pattern above: nobody publishes a forecast
    // of someone's exact tweet count.
    if q.contains("tweets from") {
        return true;
    }
    false
}

/// Whether a market's resolution hinges on a single discrete real-world event
/// happening or not, rather than a measurable quantity crossing a threshold.
/// Distinguishes "one event decides everything, the losing side goes to ~0"
/// markets (a sports match/fight winner, a geopolitical action-or-not
/// question) from quantitative-bracket markets (weather, crypto price,
/// shipping counts) that have an ongoing data feed to check an estimate
/// against — the latter are deliberately NOT matched here (user request
/// 2026-07-23: keep the stricter single-event bar off categories with real
/// quantitative backing). Narrower than `is_single_match_win_on_date_market`
/// (which excludes ONE exact template from ever being scanned at all): this
/// only tightens the confidence/edge bar for a broader set of single-event
/// phrasings, it does not block them outright.
fn is_binary_single_event_market(question: &str) -> bool {
    let q = question.to_lowercase();
    // Bare matchup markets (UFC, WNBA, esports, etc. — "Team/Fighter A vs.
    // Team/Fighter B") and "to win"-phrased single-match/portion-of-match or
    // method-of-victory props, beyond the exact "Will <Team> win on <date>?"
    // template already excluded from new entries entirely.
    if q.contains(" vs. ") || q.contains(" vs ") {
        return true;
    }
    if q.contains("to win the") || q.contains("method of victory") || q.ends_with("to win?") {
        return true;
    }
    // Recurring single-instance geopolitical/military action questions
    // ("Will/is <actor> take military action against/on <target> by <date>?")
    // are a discrete yes/no event with no quantitative signal to check an
    // estimate against — confirmed live as a weekly-repeating bracket (Iran
    // vs. a Gulf State, 7 occurrences in one week) that is structurally no
    // more predictable than a coin flip from one week to the next.
    if q.contains("military action") {
        return true;
    }
    false
}

/// Parses the confirmed weather-bracket template "Will the highest
/// temperature in `<City>` be `<N>`°C on `<Date>`?" — city/extremum/threshold
/// only. Deliberately does NOT parse the date from this text: `end_date` is
/// authoritative (has a year; the bare "on July 22" fragment doesn't) and
/// confirmed live to always be exactly `<the stated date>T12:00:00Z` UTC —
/// see `build_weather_hint`. Defensively also matches "lowest temperature"
/// and °F, though only "highest temperature" + °C is confirmed live. Returns
/// `None` for any question that doesn't match this shape.
fn parse_weather_bracket_question(
    question: &str,
) -> Option<(String, shared_types::WeatherExtremum, f64)> {
    let lower = question.to_lowercase();
    let extremum = if lower.contains("highest temperature") {
        shared_types::WeatherExtremum::Highest
    } else if lower.contains("lowest temperature") {
        shared_types::WeatherExtremum::Lowest
    } else {
        return None;
    };

    let in_at = lower.find(" in ")?;
    let be_at = lower[in_at + 4..].find(" be ")? + in_at + 4;
    // Sliced from the ORIGINAL (not lowercased) string so multi-word city
    // casing (e.g. "Hong Kong") survives for geocoding.
    let city = question[in_at + 4..be_at].trim();
    if city.is_empty() {
        return None;
    }

    let after_be = question[be_at + 4..].trim_start();
    let digits_end = after_be
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == '.' || *c == '-'))
        .map(|(idx, _)| idx)
        .unwrap_or(after_be.len());
    if digits_end == 0 {
        return None;
    }
    let value: f64 = after_be[..digits_end].parse().ok()?;
    let unit_char = after_be[digits_end..]
        .trim_start_matches('°')
        .chars()
        .next()?
        .to_ascii_uppercase();
    let threshold_celsius = match unit_char {
        'C' => value,
        'F' => (value - 32.0) * 5.0 / 9.0,
        _ => return None,
    };

    Some((city.to_string(), extremum, threshold_celsius))
}

/// Builds a `WeatherHint` for the search-API backend, whenever this
/// candidate is a weather-bracket market (see `is_weather_market`) and its
/// question parses. Originally gated on the Weather Gamma tag (84) alone,
/// but confirmed live 2026-07-27 (a Taipei position rode a loss to 34.55%,
/// well past the 15% soft threshold, before being force-exited) that the
/// position monitor's own market re-match — `market_finder.find_markets`,
/// a keyword/public-search lookup, not the tag-based scanner fetch — never
/// populates `source_tag_ids` at all. That silently broke the weather hint,
/// the weather-specific search prompt, and the LLM stop-loss review for
/// every currently-held weather position, despite all three working
/// correctly at scan/entry time. See `is_weather_market` for the fix.
fn build_weather_hint(candidate: &MarketCandidate) -> Option<shared_types::WeatherHint> {
    if !is_weather_market(candidate) {
        return None;
    }
    let (city, extremum, threshold_celsius) = parse_weather_bracket_question(&candidate.question)?;
    let market_end_date_utc = candidate.end_date?;
    Some(shared_types::WeatherHint {
        city,
        market_end_date_utc,
        extremum,
        threshold_celsius,
    })
}

/// Whether this candidate is a weather-bracket market: either fetched under
/// the Weather Gamma tag (84) during scanning, or — since that tag is
/// unavailable whenever a held position's market is re-matched during
/// monitoring (confirmed live 2026-07-27: `source_tag_ids` comes back empty
/// from `market_finder.find_markets`'s public-search lookup, unlike the
/// tag-based scanner fetch) — its question alone matches the
/// weather-bracket template. That template ("Will the highest/lowest
/// temperature in <city> be <N>°<unit> on <date>?") is specific enough that
/// a false positive from an unrelated market is effectively impossible, so
/// this fallback is safe even without the tag confirming it.
fn is_weather_market(candidate: &MarketCandidate) -> bool {
    candidate
        .source_tag_ids
        .contains(&shared_types::WEATHER_GAMMA_TAG_ID)
        || parse_weather_bracket_question(&candidate.question).is_some()
}

/// Whether `candidate`'s market is tagged into the LLM stop-loss review
/// (`monitor.stop_loss_llm_review_tag_ids`) — tag-driven so extending this
/// review mechanism to another category later is a config change, not a
/// code change. Empty list (default) means no positions are eligible and
/// every soft stop-loss trigger forces an immediate exit exactly as before.
/// For the weather tag specifically, falls back to `is_weather_market`'s
/// text-template match when the tag itself is unavailable — see that
/// function's doc comment for why (this is exactly the gap that let the
/// Taipei position above skip the review entirely).
fn is_stop_loss_review_eligible(
    candidate: &MarketCandidate,
    monitor: &shared_types::MonitorConfig,
) -> bool {
    monitor.stop_loss_llm_review_tag_ids.iter().any(|&tag_id| {
        candidate.source_tag_ids.contains(&tag_id)
            || (tag_id == shared_types::WEATHER_GAMMA_TAG_ID && is_weather_market(candidate))
    })
}

/// Pure debounce logic behind `should_review_stop_loss_with_llm`: `true` the
/// first time `key` is seen, or once its loss has worsened by at least
/// `min_move_fraction` since the last recorded checkpoint; `false`
/// otherwise. Read-only — deliberately does NOT record a checkpoint itself.
///
/// Confirmed live 2026-07-27: an earlier version recorded the checkpoint
/// here, before the LLM review was actually attempted. When the review call
/// itself failed (that day: the LLM backend's DNS resolution was down), the
/// checkpoint had already been written, so the position was considered
/// "recently reviewed" on every subsequent cycle despite no review ever
/// having completed — silently skipping all protection until the position
/// happened to cross the hard ceiling on its own, by which point a Karachi
/// weather position had lost 56% instead of being caught near 15-35%. The
/// checkpoint must only be recorded on confirmed success — see
/// `record_stop_loss_review_completed`.
fn should_review_stop_loss(
    state: &BTreeMap<String, f64>,
    key: &str,
    current_loss_fraction: f64,
    min_move_fraction: f64,
) -> bool {
    match state.get(key) {
        Some(&last_reviewed_fraction) => {
            current_loss_fraction - last_reviewed_fraction >= min_move_fraction
        }
        None => true,
    }
}

/// Snippet of a weather market's own Gamma `description` (naming its real
/// resolution station, e.g. "London City Airport Station") for the
/// weather-specific search-plan prompt — see `WeatherPromptContext`. Tag-84
/// gated like `build_weather_hint`, but independent of it: this only needs
/// the raw description text, not a full parsed hint, so it stays available
/// even when `parse_weather_bracket_question` can't parse the question.
/// 400 chars reliably covers the resolution-source sentence, which appears
/// first in every real example seen live this session.
fn weather_resolution_context(candidate: &MarketCandidate) -> Option<String> {
    if !is_weather_market(candidate) {
        return None;
    }
    candidate
        .raw_market
        .get("description")
        .and_then(Value::as_str)
        .map(|description| description.chars().take(400).collect())
}

/// Single-fixture "Will `<Team>` win on `<YYYY-MM-DD>`?" markets: root-caused
/// live on 2026-07-22/23 as the exact template behind three positions (SE
/// Palmeiras, Zirə FK, Rīga FC) that lost 99.9-100% of their value —
/// stop-loss never fired because the position monitor could not match the
/// held market for minutes to hours right around each one's recorded
/// `end_date` (the match's kickoff), so this pattern is excluded from new
/// entries entirely rather than relying on the reactive stop-loss fallback
/// alone (see `placeholder_market_from_position`) to protect it after the
/// fact. Deliberately narrow — matches only this exact template, not sports
/// questions in general, per the standing instruction not to over-filter.
fn is_single_match_win_on_date_market(question: &str) -> bool {
    let lower = question.trim().to_lowercase();
    let Some((_, after)) = lower.rsplit_once(" win on ") else {
        return false;
    };
    let date_part = after.trim_end_matches('?').trim();
    date_part.len() == 10
        && date_part
            .bytes()
            .enumerate()
            .all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

/// Whether the risk engine's one-entry-per-market rule would already reject
/// buying this candidate: a position (either side, any size) is open on it.
/// Mirrors risk-engine's own `market_id`-or-`condition_id` identity match
/// (`market_identity_keys`/`position_matches_any_market_id`) so a candidate
/// only ever matches the position the risk gate itself would find.
fn candidate_market_is_already_held(candidate: &MarketCandidate, portfolio: &PortfolioSnapshot) -> bool {
    let keys = [
        Some(candidate.market_id.as_str()).filter(|id| !id.trim().is_empty()),
        candidate
            .condition_id
            .as_deref()
            .filter(|id| !id.trim().is_empty()),
    ];
    portfolio.positions.iter().any(|position| {
        position.is_open()
            && keys
                .iter()
                .flatten()
                .any(|key| position.market_id == *key)
    })
}

/// A market is a "fresh mover" if its price moved at least this much in the last
/// day — a proxy for a recent decisive event the book may not have fully priced.
const SCANNER_FRESH_MOVE_THRESHOLD: f64 = 0.03;

/// Recent-movement score for scanner market selection: absolute one-day price
/// change from the raw Gamma market. Markets that just moved are where a
/// "winning side is underpriced" edge is most likely to still exist. Returns 0
/// when the field is absent (treated as a calm market).
fn market_movement_score(candidate: &MarketCandidate) -> f64 {
    candidate
        .raw_market
        .get("oneDayPriceChange")
        .and_then(|value| value.as_f64())
        .map(f64::abs)
        .unwrap_or(0.0)
}

fn sample_markets(universe: &[MarketCandidate], k: usize) -> Vec<MarketCandidate> {
    if universe.len() <= k {
        return universe.to_vec();
    }
    let mut seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15)
        | 1;
    let mut indices: Vec<usize> = (0..universe.len()).collect();
    for i in (1..indices.len()).rev() {
        // LCG (Knuth MMIX constants), take high bits for better distribution.
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = ((seed >> 33) as usize) % (i + 1);
        indices.swap(i, j);
    }
    indices
        .into_iter()
        .take(k)
        .map(|index| universe[index].clone())
        .collect()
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

/// Outcome of running the `[[llm.pre_screeners]]` chain for one market:
/// `action` is `Some` only when every stage that ran agreed on the same
/// buy_yes/buy_no direction (`None` with an empty chain, or if the chain was
/// aborted before any stage produced a usable decision); `skip_reason` is
/// `Some` the moment any stage errors, declines to trade, or disagrees with
/// the prior stage — its presence means the caller must not run the base
/// screener/escalation for this market. `prompts`/`llm_outputs` carry every
/// stage's audit record regardless of outcome, so a skip is visible in the
/// audit trail rather than silently dropped.
struct PreScreenerChainResult {
    action: Option<TradeAction>,
    skip_reason: Option<String>,
    prompts: Vec<PromptRecord>,
    llm_outputs: Vec<Value>,
}

/// Runs each configured pre-screener stage in order against identical
/// evidence, requiring unanimous buy_yes/buy_no agreement. Stops at the first
/// error, non-buy decision, or disagreement — later stages are never called
/// once that happens (fail-closed, no fallback). An empty `engines` slice is
/// a no-op: returns `action: None, skip_reason: None` immediately, so the
/// caller's existing single-screener behavior is unaffected.
async fn run_pre_screener_chain(
    run_id: &str,
    engines: &[ReasoningEngine],
    question: &str,
    market: Option<&MarketCandidate>,
    evidence: &[SearchResult],
) -> PreScreenerChainResult {
    let mut chain_action: Option<TradeAction> = None;
    let mut chain_skip_reason: Option<String> = None;
    let mut collected_prompts = Vec::new();
    let mut collected_outputs = Vec::new();

    for (stage_index, engine) in engines.iter().enumerate() {
        tracing::info!(
            run_id = %run_id,
            stage = stage_index,
            "pre_screener[{stage_index}]: calling"
        );
        match engine.analyze_evidence(question, market, evidence).await {
            Err(error) => {
                tracing::warn!(
                    run_id = %run_id,
                    stage = stage_index,
                    error = %format!("{error:#}"),
                    "pre_screener[{stage_index}]: call failed"
                );
                chain_skip_reason = Some(format!(
                    "pre_screener[{stage_index}] unavailable: {error:#}"
                ));
                break;
            }
            Ok((decision, prompt, raw)) => {
                tracing::info!(
                    run_id = %run_id,
                    stage = stage_index,
                    action = ?decision.action,
                    probability = decision.probability,
                    confidence = decision.confidence,
                    reasoning = %decision.reasoning,
                    "pre_screener[{stage_index}]: decision received"
                );
                collected_prompts.push(prompt);
                collected_outputs.push(raw);
                if !matches!(decision.action, TradeAction::BuyYes | TradeAction::BuyNo) {
                    chain_skip_reason = Some(format!(
                        "pre_screener[{stage_index}] declined to trade: {:?}",
                        decision.action
                    ));
                    break;
                }
                if let Some(prev_action) = chain_action.as_ref() {
                    if *prev_action != decision.action {
                        chain_skip_reason = Some(format!(
                            "pre_screener[{stage_index}] disagreement: {:?} vs prior {:?}",
                            decision.action, prev_action
                        ));
                        break;
                    }
                }
                chain_action = Some(decision.action);
            }
        }
    }

    if chain_skip_reason.is_none() {
        if let Some(action) = chain_action.as_ref() {
            tracing::info!(
                run_id = %run_id,
                stages = engines.len(),
                agreed_action = ?action,
                "pre-screener chain: all stages agreed; proceeding to base screener"
            );
        }
    }

    PreScreenerChainResult {
        action: chain_action,
        skip_reason: chain_skip_reason,
        prompts: collected_prompts,
        llm_outputs: collected_outputs,
    }
}

fn evidence_coverage_for_market(
    search_evidence: &SearchEvidenceBundle,
    selected_market: Option<&MarketCandidate>,
) -> EvidenceCoverage {
    let all_results = search_evidence.all_results();
    let mut total_results = 0usize;
    let mut sources = BTreeSet::<String>::new();

    for result in all_results {
        if !evidence_result_matches_market(&result, selected_market) {
            continue;
        }

        total_results += 1;
        let source = result.source.trim();
        if !source.is_empty() {
            sources.insert(source.to_ascii_lowercase());
        }
    }

    EvidenceCoverage {
        total_results,
        source_count: sources.len(),
    }
}

fn evidence_result_matches_market(
    result: &SearchResult,
    selected_market: Option<&MarketCandidate>,
) -> bool {
    let Some(market) = selected_market else {
        return true;
    };

    let market_tokens = discriminating_tokens(&market.question);
    if market_tokens.is_empty() {
        return true;
    }

    let evidence_text = format!("{} {} {}", result.title, result.content, result.url);
    let evidence_text = evidence_text.to_ascii_lowercase();
    let overlap = market_tokens
        .iter()
        .filter(|token| evidence_text.contains(token.as_str()))
        .count();
    let required_overlap = market_tokens.len().div_ceil(3).clamp(1, 2);

    overlap >= required_overlap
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
    // side we would buy/sell:
    //   BuyYes: P(yes) - yes_price
    //   BuyNo:  P(no) - no_price = (1 - P(yes)) - no_price
    //   SellYes: yes_price - P(yes)
    //   SellNo:  no_price - P(no)
    decision.edge = market_probability.map(|market_price| match decision.action {
        TradeAction::BuyNo => (1.0 - decision.probability) - market_price,
        TradeAction::SellYes => market_price - decision.probability,
        TradeAction::SellNo => market_price - (1.0 - decision.probability),
        TradeAction::BuyYes | TradeAction::NoTrade | TradeAction::NeedsReview => {
            decision.probability - market_price
        }
    });
}

/// Largest winning-side edge on which the deterministic promotion will override a
/// no_trade. Beyond this, the model/market gap is implausibly large on a liquid
/// market and almost always signals a model error, so we defer to the judge's
/// no_trade rather than auto-buy into a likely mistake.
const WINNING_SIDE_PROMOTION_MAX_EDGE: f64 = 0.25;

/// Deterministic winning-side enforcement (user rule 2026-07-11).
///
/// If analysis returned `no_trade` but its OWN numbers show the WINNING side —
/// the outcome it judges more likely (probability >= 0.50 → YES, else NO) — is
/// underpriced by at least `min_edge` with confidence >= `min_conf` on a
/// non-extreme market, convert the decision to the matching buy. This stops the
/// model from narrating its way out of a trade that mechanically clears the
/// user's bars ("buy the winning side when it is underpriced, with >= 0.60
/// conviction"). It never buys the losing side and never touches an existing
/// buy/sell/needs_review. The risk engine still applies every gate (evidence
/// coverage, liquidity, near-close, one-entry-per-market, exposure) to the
/// resulting order, so this only promotes a qualifying setup into a candidate
/// order — it does not bypass risk. Returns true if it converted.
fn enforce_winning_side_buy(
    decision: &mut TradeDecision,
    market: &MarketCandidate,
    min_edge: f64,
    min_conf: f64,
) -> bool {
    if !matches!(decision.action, TradeAction::NoTrade) {
        return false;
    }
    let prob = decision.probability;
    if !prob.is_finite() || decision.confidence < min_conf {
        return false;
    }
    let (Some(yes_price), Some(no_price)) = (market.yes_price, market.no_price) else {
        return false;
    };
    // Non-extreme guard mirrors the effectively-resolved rule.
    if yes_price <= 0.05 || yes_price >= 0.95 {
        return false;
    }
    // Only OVERRIDE a no_trade on a MODEST edge — the band where the judge's
    // no_trade is likely over-conservatism worth correcting. A huge gap between
    // our probability and the market price (e.g. we say 0.88 while the book prices
    // 0.067) on a liquid, freshly-priced market almost always means the model
    // misread the market, not a real 80-point edge; there the judge's no_trade
    // probably reflects genuine doubt, so respect it and do NOT auto-buy. (The
    // judge can still place a large-edge buy itself; this cap only limits the
    // deterministic promotion.)
    let winning_edge = if prob >= 0.5 {
        prob - yes_price
    } else {
        (1.0 - prob) - no_price
    };
    if winning_edge > WINNING_SIDE_PROMOTION_MAX_EDGE {
        return false;
    }
    let action = if prob >= 0.5 {
        if prob - yes_price >= min_edge {
            TradeAction::BuyYes
        } else {
            return false;
        }
    } else if (1.0 - prob) - no_price >= min_edge {
        TradeAction::BuyNo
    } else {
        return false;
    };
    decision.reasoning.push_str(
        " [winning-side rule: the more-likely outcome is underpriced beyond the minimum edge at/above the confidence bar, so no_trade was converted to a buy of the winning side].",
    );
    decision.action = action;
    true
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
        position.entry_source_tag_ids = record.selected_market_source_tag_ids.clone();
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

/// Truncates reasoning text for Slack messages so a verbose judge output
/// doesn't blow up the message size; keeps the head of the text (that's where
/// the verdict/summary tends to be).
fn truncate_for_slack(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut truncated: String = text.chars().take(max_chars).collect();
        truncated.push_str("...(截断)");
        truncated
    }
}

fn order_status_label(status: &OrderStatus) -> &'static str {
    match status {
        OrderStatus::Accepted => "✅ 已提交",
        OrderStatus::DryRun => "🧪 模拟(DryRun)",
        OrderStatus::Rejected => "⚠️ 被交易所拒绝",
        OrderStatus::Failed => "❌ 执行失败",
    }
}

fn build_buy_notification(
    decision: &TradeDecision,
    market: Option<&MarketCandidate>,
    order_amount: f64,
    order: &OrderResponse,
) -> String {
    let title = market
        .map(|m| m.question.clone())
        .unwrap_or_else(|| "未知市场".to_string());
    let side = match decision.action {
        TradeAction::BuyYes => "YES",
        TradeAction::BuyNo => "NO",
        _ => "?",
    };
    let polymarket_price = market.and_then(|m| match decision.action {
        TradeAction::BuyYes => m.yes_price,
        TradeAction::BuyNo => m.no_price,
        _ => None,
    });
    let polymarket_price_text = polymarket_price
        .map(|p| format!("{:.4} ({:.1}%)", p, p * 100.0))
        .unwrap_or_else(|| "未知".to_string());

    format!(
        "*🟢 买入 {}*\n\
        市场: {}\n\
        Polymarket 当时价格/隐含胜率: {}\n\
        AI 判断: 概率 {:.4} | 置信度 {:.4} | edge {}\n\
        AI 理由: {}\n\
        下单状态: {}\n\
        金额: {:.2} | 交易所订单号: {}\n\
        备注: {}",
        side,
        title,
        polymarket_price_text,
        decision.probability,
        decision.confidence,
        decision
            .edge
            .map(|e| format!("{:.4}", e))
            .unwrap_or_else(|| "未知".to_string()),
        truncate_for_slack(&decision.reasoning, 500),
        order_status_label(&order.status),
        order_amount,
        order.exchange_order_id.as_deref().unwrap_or("无"),
        order.message,
    )
}

fn cleanup_status_label(status: &CleanupStatus) -> &'static str {
    match status {
        CleanupStatus::NotRequired | CleanupStatus::Pending => "⏳ 等待中",
        CleanupStatus::DryRun => "🧪 模拟(DryRun)",
        CleanupStatus::Completed => "✅ 已完成",
        CleanupStatus::Rejected => "⚠️ 被拒绝",
        CleanupStatus::Failed => "❌ 执行失败",
        CleanupStatus::ManualReview => "⚠️ 需人工处理",
    }
}

/// Maps the monitor's `notes` (see `monitor_stop_loss_reason`,
/// `monitor_take_profit_reason`, `close_positions`, `run_cleanup`) to a short
/// Chinese label describing why the position was sold, without inventing any
/// new reason markers beyond what those functions already emit.
fn sell_reason_label(notes: &[String], decision: &TradeDecision) -> &'static str {
    if notes
        .iter()
        .any(|note| note.contains("stop_loss_triggered=true"))
    {
        "止损 Stop-Loss"
    } else if notes
        .iter()
        .any(|note| note.contains("take_profit_triggered=true"))
    {
        "止盈 Take-Profit"
    } else if notes
        .iter()
        .any(|note| note.contains("manual_close_requested=true"))
    {
        "人工平仓 Manual Close"
    } else if notes.iter().any(|note| note.contains("cleanup_status=")) {
        "市场结算/清算 Resolution Cleanup"
    } else if decision.action.is_sell() {
        "AI判断退出 AI Exit"
    } else {
        "未知原因 Unknown"
    }
}

/// DryRun outcomes are excluded: they represent no real state change, so a
/// position stuck in dry-run cleanup (e.g. `cleanup.execution_mode =
/// "dry_run"`) would otherwise re-notify identically every monitor cycle
/// (every `monitor.interval_seconds`) for as long as it stays redeemable.
fn should_notify_sell(
    order_response: Option<&OrderResponse>,
    cleanup_response: Option<&PositionCleanupResponse>,
) -> bool {
    order_response.is_some_and(|order| order.status != OrderStatus::DryRun)
        || cleanup_response.is_some_and(|cleanup| {
            !matches!(
                cleanup.status,
                CleanupStatus::NotRequired | CleanupStatus::Pending | CleanupStatus::DryRun
            )
        })
}

fn build_sell_notification(
    position: &AccountPositionSnapshot,
    decision: &TradeDecision,
    notes: &[String],
    order: Option<&OrderResponse>,
    cleanup: Option<&PositionCleanupResponse>,
) -> String {
    let title = position
        .title
        .clone()
        .or_else(|| position.slug.clone())
        .unwrap_or_else(|| "未知市场".to_string());
    let reason = sell_reason_label(notes, decision);
    let notes_text = if notes.is_empty() {
        "无".to_string()
    } else {
        notes.join("; ")
    };
    let total_pnl = position.realized_pnl + position.cash_pnl;

    let (result_label, result_message, reference_id) = if let Some(order) = order {
        (
            order_status_label(&order.status),
            order.message.clone(),
            order.exchange_order_id.clone(),
        )
    } else if let Some(cleanup) = cleanup {
        (
            cleanup_status_label(&cleanup.status),
            cleanup.message.clone(),
            cleanup.transaction_hash.clone(),
        )
    } else {
        ("未知", String::new(), None)
    };

    format!(
        "*🔴 卖出/平仓 {}*\n\
        市场: {}\n\
        持仓均价: {:.4} | 当前价格: {:.4} | 累计盈亏: {:.4}\n\
        AI 理由: {}\n\
        备注: {}\n\
        结果: {}\n\
        订单号/交易哈希: {} | 详情: {}",
        reason,
        title,
        position.average_price,
        position.current_price,
        total_pnl,
        truncate_for_slack(&decision.reasoning, 500),
        notes_text,
        result_label,
        reference_id.as_deref().unwrap_or("无"),
        result_message,
    )
}

fn failed_order_response(message: impl Into<String>) -> OrderResponse {
    OrderResponse {
        status: OrderStatus::Failed,
        exchange_order_id: None,
        message: message.into(),
        submitted_at: Utc::now(),
    }
}

fn failed_cleanup_response(
    request: &PositionCleanupRequest,
    message: impl Into<String>,
) -> PositionCleanupResponse {
    PositionCleanupResponse::new(request, CleanupStatus::Failed, message)
}

fn cleanup_response_failed(response: &PositionCleanupResponse) -> bool {
    matches!(
        response.status,
        CleanupStatus::Rejected | CleanupStatus::Failed
    )
}

fn cleanup_risk_result(
    response: &PositionCleanupResponse,
    limits: shared_types::RiskLimits,
) -> RiskResult {
    match response.status {
        CleanupStatus::Completed | CleanupStatus::DryRun => {
            RiskResult::allowed("cleanup_to_usdc", response.message.clone(), limits)
        }
        CleanupStatus::Pending => RiskResult::rejected(
            "cleanup_pending_resolution",
            response.message.clone(),
            limits,
        ),
        CleanupStatus::ManualReview => {
            RiskResult::rejected("cleanup_manual_review", response.message.clone(), limits)
        }
        CleanupStatus::Rejected | CleanupStatus::Failed => {
            RiskResult::rejected("cleanup_failed", response.message.clone(), limits)
        }
        CleanupStatus::NotRequired => {
            RiskResult::allowed("cleanup_not_required", response.message.clone(), limits)
        }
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
        selected_market_source_tag_ids: audit_record
            .selected_market
            .as_ref()
            .map(|market| market.source_tag_ids.clone())
            .unwrap_or_default(),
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
    use shared_types::{
        AccountIdentity, OrderDirection, OrderRequest, OrderType, PositionSnapshot, TradeSide,
    };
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
            source_tag_ids: Vec::new(),
        }
    }

    fn account_position_with_condition(condition_id: &str) -> AccountPositionSnapshot {
        AccountPositionSnapshot {
            proxy_wallet: Some("0xabc".to_string()),
            asset: Some("held-token".to_string()),
            condition_id: Some(condition_id.to_string()),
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
            title: Some("England to win the second half?".to_string()),
            slug: Some("england-second-half".to_string()),
            redeemable: None,
            mergeable: None,
            negative_risk: None,
            raw: json!({}),
        }
    }

    #[test]
    fn select_market_for_account_position_matches_by_condition_id_regardless_of_order() {
        let account_position = account_position_with_condition("0xreal");
        let position = position_snapshot_from_account_position(&account_position)
            .expect("position should map");
        let wrong = MarketCandidate {
            condition_id: Some("0xunrelated".to_string()),
            question: "No change in Bank of England's interest rates after July 2026 meeting?"
                .to_string(),
            yes_token_id: Some("boe-yes".to_string()),
            no_token_id: Some("boe-no".to_string()),
            ..candidate("2125725", 1.0)
        };
        let right = MarketCandidate {
            condition_id: Some("0xreal".to_string()),
            question: "England to win the second half?".to_string(),
            yes_token_id: Some("real-yes".to_string()),
            no_token_id: Some("real-no".to_string()),
            ..candidate("2941982", 0.1)
        };
        // The unrelated (higher-scoring) candidate is listed first — a naive
        // "just take the first result" fallback would pick it.
        let candidates = vec![wrong, right.clone()];

        let selected =
            select_market_for_account_position(&account_position, &position, &candidates);

        assert_eq!(selected, Some(right));
    }

    #[test]
    fn select_market_for_account_position_returns_none_when_nothing_matches() {
        // Regression test: confirmed live that a fuzzy Gamma title search for
        // "England to win the second half?" surfaced only unrelated
        // "England"-titled markets (none matching this position's
        // condition_id/slug/token_id) — the old `.or_else(|| candidates.first())`
        // fallback would have silently picked one of them anyway.
        let account_position = account_position_with_condition("0xreal");
        let position = position_snapshot_from_account_position(&account_position)
            .expect("position should map");
        let candidates = vec![
            MarketCandidate {
                condition_id: Some("0xunrelated-1".to_string()),
                yes_token_id: Some("other-yes-1".to_string()),
                no_token_id: Some("other-no-1".to_string()),
                ..candidate("2125725", 1.0)
            },
            MarketCandidate {
                condition_id: Some("0xunrelated-2".to_string()),
                yes_token_id: Some("other-yes-2".to_string()),
                no_token_id: Some("other-no-2".to_string()),
                ..candidate("2470848", 0.9)
            },
        ];

        let selected =
            select_market_for_account_position(&account_position, &position, &candidates);

        assert_eq!(selected, None);
    }

    #[test]
    fn exit_retry_backoff_escalates_then_caps() {
        assert_eq!(exit_retry_backoff_minutes(1), 15);
        assert_eq!(exit_retry_backoff_minutes(2), 30);
        assert_eq!(exit_retry_backoff_minutes(3), 60);
        assert_eq!(exit_retry_backoff_minutes(4), 120);
        assert_eq!(exit_retry_backoff_minutes(5), 240);
        // Caps rather than growing unbounded past the last configured step.
        assert_eq!(exit_retry_backoff_minutes(6), 240);
        assert_eq!(exit_retry_backoff_minutes(100), 240);
    }

    #[test]
    fn notes_indicate_forced_risk_exit_only_matches_deterministic_triggers() {
        assert!(notes_indicate_forced_risk_exit(&[
            "stop_loss_triggered=true: unrealized_pnl -1.0 breached max_unrealized_loss_per_market 0.75".to_string()
        ]));
        assert!(notes_indicate_forced_risk_exit(&[
            "take_profit_triggered=true: unrealized gain fraction 0.4 reached take_profit_fraction 0.3".to_string()
        ]));
        assert!(!notes_indicate_forced_risk_exit(&[
            "manual_close_requested=true".to_string()
        ]));
        assert!(!notes_indicate_forced_risk_exit(&[
            "stop_loss_triggered=false; take_profit_triggered=false; no AI probability-deterioration check was run".to_string()
        ]));
        assert!(!notes_indicate_forced_risk_exit(&[]));
    }

    #[test]
    fn placeholder_market_from_position_derives_exit_price_from_held_side() {
        // Regression test for the `held_market_unmatched` stop-loss gap: when
        // Gamma search and id-based refresh both miss, the position monitor
        // must still be able to build a sellable market straight from the
        // account API's own held-position data, with no Gamma call at all.
        let account_position = account_position_with_condition("0xreal");
        let position = position_snapshot_from_account_position(&account_position)
            .expect("position should map");

        let placeholder = placeholder_market_from_position(&account_position, &position);

        assert_eq!(placeholder.condition_id.as_deref(), Some("0xreal"));
        assert_eq!(placeholder.yes_token_id.as_deref(), Some("held-token"));
        assert_eq!(placeholder.yes_price, Some(0.45));
        assert_eq!(placeholder.no_token_id, None);
        assert_eq!(placeholder.no_price, None);
        assert!(placeholder.active);
        assert!(!placeholder.closed);
        assert!(placeholder.price_updated_at.is_some());
        assert!(placeholder.end_date.is_none());
    }

    #[test]
    fn disambiguated_search_question_includes_market_end_date() {
        let market = MarketCandidate {
            end_date: Some(
                DateTime::parse_from_rfc3339("2026-07-18T21:00:00Z")
                    .expect("end date")
                    .with_timezone(&Utc),
            ),
            ..candidate("2941982", 1.0)
        };

        let question = disambiguated_search_question("England to win the second half?", &market);

        assert!(question.contains("England to win the second half?"));
        assert!(question.contains("2026-07-18T21:00:00+00:00"));
        assert!(question.contains("not a similarly-titled one for a different event"));
    }

    #[test]
    fn disambiguated_search_question_handles_missing_end_date() {
        let market = candidate("2941982", 1.0);

        let question = disambiguated_search_question("England to win the second half?", &market);

        assert!(question.contains("Market end date: unknown"));
    }

    #[test]
    fn escalation_review_search_question_includes_market_end_date() {
        let market = MarketCandidate {
            end_date: Some(
                DateTime::parse_from_rfc3339("2026-07-18T21:00:00Z")
                    .expect("end date")
                    .with_timezone(&Utc),
            ),
            ..candidate("2941982", 1.0)
        };

        let question =
            escalation_review_search_question("England to win the second half?", &market);

        assert!(question.contains("2026-07-18T21:00:00+00:00"));
        assert!(question.contains("Review the exact Polymarket market"));
    }

    #[test]
    fn llm_output_error_distinguishes_fallback_from_real_response() {
        assert_eq!(
            llm_output_error(&json!({"error": "backend failed"})),
            Some("backend failed")
        );
        assert_eq!(llm_output_error(&json!({"model": "gpt-5.6-terra"})), None);
    }

    #[test]
    fn sample_markets_caps_at_k_and_returns_all_when_small() {
        let universe: Vec<MarketCandidate> = (0..20)
            .map(|index| candidate(&format!("m{index}"), 0.5))
            .collect();

        let sample = sample_markets(&universe, 8);
        assert_eq!(sample.len(), 8);
        // No duplicates in the sample.
        let unique: std::collections::BTreeSet<_> = sample
            .iter()
            .map(|market| market.market_id.clone())
            .collect();
        assert_eq!(unique.len(), 8);

        // When the universe is at or below k, return everything.
        let small: Vec<MarketCandidate> =
            (0..5).map(|i| candidate(&format!("s{i}"), 0.5)).collect();
        assert_eq!(sample_markets(&small, 8).len(), 5);
        assert_eq!(sample_markets(&[], 8).len(), 0);
    }

    #[test]
    fn scanner_price_filter_drops_effectively_resolved_and_priceless_markets() {
        // Tradable band (0.05, 0.95) exclusive.
        assert!(is_tradable_scanner_price(Some(0.40)));
        assert!(is_tradable_scanner_price(Some(0.06)));
        assert!(is_tradable_scanner_price(Some(0.94)));
        // Extreme / effectively resolved.
        assert!(!is_tradable_scanner_price(Some(0.05)));
        assert!(!is_tradable_scanner_price(Some(0.0005)));
        assert!(!is_tradable_scanner_price(Some(0.95)));
        assert!(!is_tradable_scanner_price(Some(0.999)));
        // No usable price.
        assert!(!is_tradable_scanner_price(None));

        // Applied as a filter, only the mid-priced markets survive.
        let mut extreme = candidate("extreme", 0.5);
        extreme.yes_price = Some(0.0005);
        let mut priceless = candidate("priceless", 0.5);
        priceless.yes_price = None;
        let good = candidate("good", 0.5); // default yes_price = 0.4
        let universe = vec![extreme, priceless, good];
        let kept: Vec<_> = universe
            .into_iter()
            .filter(|m| is_tradable_scanner_price(m.yes_price))
            .collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].market_id, "good");
    }

    #[test]
    fn evidence_starved_category_matches_crypto_price_ranges_and_player_props() {
        // Narrow-window crypto price-bracket questions: no news source covers
        // a specific bracket ahead of time.
        assert!(is_evidence_starved_category(
            "Will the price of Bitcoin be between $62,000 and $64,000 on July 20?"
        ));
        assert!(is_evidence_starved_category(
            "Will the price of Bitcoin be above $64,000 on July 20?"
        ));
        assert!(is_evidence_starved_category(
            "Will the price of Ethereum be between $1,800 and $1,900 on July 20?"
        ));
        // "reach $X"/"dip to $X" phrasing and altcoins, not just BTC/ETH
        // between/above/below.
        assert!(is_evidence_starved_category(
            "Will Bitcoin reach $66,000 by July 25?"
        ));
        assert!(is_evidence_starved_category(
            "Will Ethereum dip to $1,800 by July 25?"
        ));
        assert!(is_evidence_starved_category(
            "Will the price of Solana be above $70 on July 20?"
        ));
        assert!(is_evidence_starved_category(
            "Will the price of XRP be above $1.20 on July 20?"
        ));
        // Individual-player prop stats: "<Name>: N+ <stat>".
        assert!(is_evidence_starved_category("Lamine Yamal: 3+ shots"));
        assert!(is_evidence_starved_category("Lionel Messi: 3+ shots"));
        assert!(is_evidence_starved_category("Manu Koné: 2+ assists"));

        // Legitimate markets should NOT be caught.
        assert!(!is_evidence_starved_category(
            "Will Scottie Scheffler win the 2026 The Open Championship?"
        ));
        assert!(!is_evidence_starved_category(
            "Will a Bitcoin spot ETF be approved in 2026?"
        ));
        assert!(!is_evidence_starved_category(
            "France vs. England: O/U 10.5 Total Corners"
        ));
        assert!(!is_evidence_starved_category(
            "Iran military action against a Gulf State on July 18?"
        ));
        // "reach" alone, without an adjacent dollar amount, is a normal word
        // and must not trigger the crypto filter.
        assert!(!is_evidence_starved_category(
            "Will regulators reach a decision on a Bitcoin ETF by July 2026?"
        ));
    }

    #[test]
    fn parses_weather_bracket_question_city_extremum_and_threshold() {
        assert_eq!(
            parse_weather_bracket_question("Will the highest temperature in Seoul be 29°C on July 22?"),
            Some((
                "Seoul".to_string(),
                shared_types::WeatherExtremum::Highest,
                29.0
            ))
        );
        // Multi-word city names survive the " in "/" be " delimiters intact.
        assert_eq!(
            parse_weather_bracket_question("Will the highest temperature in Hong Kong be 33°C on July 23?"),
            Some((
                "Hong Kong".to_string(),
                shared_types::WeatherExtremum::Highest,
                33.0
            ))
        );
        // "lowest temperature" and °F are unconfirmed-but-plausible variants;
        // °F converts to Celsius at parse time.
        assert_eq!(
            parse_weather_bracket_question("Will the lowest temperature in Oslo be 14°F on January 5?"),
            Some((
                "Oslo".to_string(),
                shared_types::WeatherExtremum::Lowest,
                -10.0
            ))
        );
        // Not a weather-bracket question at all.
        assert_eq!(
            parse_weather_bracket_question("Will Scottie Scheffler win the 2026 The Open Championship?"),
            None
        );
    }

    #[test]
    fn builds_weather_hint_when_tagged_or_template_matches() {
        let end_date = Utc::now() + chrono::Duration::days(2);
        let tagged_and_parseable = MarketCandidate {
            end_date: Some(end_date),
            source_tag_ids: vec![shared_types::WEATHER_GAMMA_TAG_ID],
            ..candidate(
                "weather",
                1.0,
            )
        };
        let hint = build_weather_hint(&MarketCandidate {
            question: "Will the highest temperature in Seoul be 29°C on July 22?".to_string(),
            ..tagged_and_parseable.clone()
        })
        .expect("should build a hint");
        assert_eq!(hint.city, "Seoul");
        assert_eq!(hint.extremum, shared_types::WeatherExtremum::Highest);
        assert_eq!(hint.threshold_celsius, 29.0);
        assert_eq!(hint.market_end_date_utc, end_date);

        // Tagged but the question doesn't match the template -> None.
        assert!(build_weather_hint(&MarketCandidate {
            question: "Will Scottie Scheffler win the 2026 The Open Championship?".to_string(),
            ..tagged_and_parseable.clone()
        })
        .is_none());

        // Matches the template but was never fetched under the weather tag ->
        // still builds the hint. Confirmed live 2026-07-27: the position
        // monitor's own market re-match (market_finder.find_markets, a
        // public-search lookup) never populates source_tag_ids at all,
        // unlike the tag-based scanner fetch — without this fallback, a
        // held weather position's hint/review silently stops working the
        // moment it's re-matched during monitoring, despite working
        // correctly at entry time.
        let hint = build_weather_hint(&MarketCandidate {
            question: "Will the highest temperature in Seoul be 29°C on July 22?".to_string(),
            source_tag_ids: Vec::new(),
            ..tagged_and_parseable.clone()
        })
        .expect("should build a hint from the template match alone");
        assert_eq!(hint.city, "Seoul");

        // Neither tagged nor template-matching -> None.
        assert!(build_weather_hint(&MarketCandidate {
            question: "Will Scottie Scheffler win the 2026 The Open Championship?".to_string(),
            source_tag_ids: Vec::new(),
            ..tagged_and_parseable
        })
        .is_none());
    }

    #[test]
    fn weather_resolution_context_extracts_description_only_for_tag_84() {
        let weather_market = MarketCandidate {
            source_tag_ids: vec![shared_types::WEATHER_GAMMA_TAG_ID],
            raw_market: json!({
                "description": "This market will resolve to the temperature range that contains \
                    the highest temperature recorded at the London City Airport Station."
            }),
            ..candidate("weather", 1.0)
        };
        assert!(is_weather_market(&weather_market));
        let context = weather_resolution_context(&weather_market).expect("should extract");
        assert!(context.contains("London City Airport Station"));

        // Same description, but never fetched under the weather tag -> None,
        // even though the raw_market description text is present.
        let non_weather_market = MarketCandidate {
            source_tag_ids: Vec::new(),
            ..weather_market.clone()
        };
        assert!(!is_weather_market(&non_weather_market));
        assert!(weather_resolution_context(&non_weather_market).is_none());

        // Weather-tagged but no description field -> None, not a panic.
        let no_description = MarketCandidate {
            raw_market: json!({}),
            ..weather_market
        };
        assert!(weather_resolution_context(&no_description).is_none());
    }

    #[test]
    fn is_stop_loss_review_eligible_matches_configured_tag_ids_only() {
        let monitor = shared_types::MonitorConfig {
            stop_loss_llm_review_tag_ids: vec![shared_types::WEATHER_GAMMA_TAG_ID],
            ..Default::default()
        };
        let weather_market = MarketCandidate {
            source_tag_ids: vec![shared_types::WEATHER_GAMMA_TAG_ID],
            ..candidate("weather", 1.0)
        };
        let sports_market = MarketCandidate {
            source_tag_ids: vec![1],
            ..candidate("sports", 1.0)
        };

        assert!(is_stop_loss_review_eligible(&weather_market, &monitor));
        assert!(!is_stop_loss_review_eligible(&sports_market, &monitor));

        // Empty list (the struct default) makes every position ineligible,
        // regardless of tag — today's exact behavior preserved.
        let no_review_configured = shared_types::MonitorConfig::default();
        assert!(!is_stop_loss_review_eligible(
            &weather_market,
            &no_review_configured
        ));
    }

    #[test]
    fn is_stop_loss_review_eligible_falls_back_to_weather_template_when_tag_is_missing() {
        // Regression test for a live incident 2026-07-27: a held Taipei
        // weather position rode a loss to 34.55% (well past the 15% soft
        // threshold) with zero LLM review, because the position monitor's
        // own market re-match (market_finder.find_markets, a public-search
        // lookup) returned `source_tag_ids: []` for a market that genuinely
        // is tagged weather (84) in Gamma — the tag-based scanner fetch is a
        // completely different code path this one doesn't share. Without
        // this fallback, is_stop_loss_review_eligible silently evaluates to
        // false for every currently-held weather position, every time.
        let monitor = shared_types::MonitorConfig {
            stop_loss_llm_review_tag_ids: vec![shared_types::WEATHER_GAMMA_TAG_ID],
            ..Default::default()
        };
        let untagged_but_weather_question = MarketCandidate {
            source_tag_ids: Vec::new(),
            question: "Will the highest temperature in Taipei be 35°C on July 27?".to_string(),
            ..candidate("weather", 1.0)
        };

        assert!(is_stop_loss_review_eligible(
            &untagged_but_weather_question,
            &monitor
        ));

        // A genuinely non-weather market with empty tags still correctly
        // stays ineligible — the fallback is template-specific, not a blanket
        // "no tags -> assume eligible" rule.
        let untagged_non_weather = MarketCandidate {
            source_tag_ids: Vec::new(),
            ..candidate("sports", 1.0)
        };
        assert!(!is_stop_loss_review_eligible(&untagged_non_weather, &monitor));
    }

    #[test]
    fn should_review_stop_loss_debounces_until_loss_worsens_by_min_move() {
        // should_review_stop_loss is now read-only (see its doc comment for
        // why) — the caller must explicitly commit a checkpoint only after a
        // review actually succeeds, simulated here via direct `insert`s.
        let mut state = BTreeMap::new();
        let key = "position-1";
        let min_move = 0.05;

        // First check at 16% loss: never reviewed before -> true.
        assert!(should_review_stop_loss(&state, key, 0.16, min_move));
        state.insert(key.to_string(), 0.16);

        // Still ~16-17%: hasn't moved a full 5 points since the checkpoint -> false.
        assert!(!should_review_stop_loss(&state, key, 0.17, min_move));

        // Loss worsens comfortably past 0.16 + 0.05 -> true again.
        assert!(should_review_stop_loss(&state, key, 0.22, min_move));
        state.insert(key.to_string(), 0.22);
        assert_eq!(state.get(key), Some(&0.22));

        // A different position key starts fresh regardless of other keys' state.
        assert!(should_review_stop_loss(&state, "position-2", 0.16, min_move));
    }

    #[test]
    fn should_review_stop_loss_stays_true_if_checkpoint_was_never_committed() {
        // Regression test for the live 2026-07-27 incident: a review attempt
        // that fails (e.g. the LLM backend is unreachable) must NOT leave
        // the position looking "recently reviewed" — only a successful
        // review (an explicit commit) may do that. Without a commit,
        // repeated checks at the same loss fraction must keep returning
        // true so the next cycle retries instead of silently skipping
        // protection.
        let state = BTreeMap::new();
        let key = "position-1";
        let min_move = 0.05;

        assert!(should_review_stop_loss(&state, key, 0.16, min_move));
        // No commit happened (simulating a failed review) — checking again
        // at the exact same loss fraction must still return true.
        assert!(should_review_stop_loss(&state, key, 0.16, min_move));
    }

    #[test]
    fn hard_stop_loss_reason_covers_ceiling_and_absolute_dollar_but_soft_does_not() {
        let limits = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 0.75,
            stop_loss_fraction: 0.15,
            stop_loss_hard_ceiling_fraction: 0.35,
            ..Default::default()
        };

        // cost_basis = 100.0 * 0.50 = 50.0, kept large so a position can
        // breach the small absolute-dollar cap (0.75) while its loss
        // *fraction* stays comfortably under the 15% soft threshold.
        let base = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "yes".to_string(),
            side: TradeSide::Yes,
            size: 100.0,
            average_price: 0.50,
            current_price: 0.49,
            realized_pnl: 0.0,
            unrealized_pnl: -0.8,
            entry_held_side_probability: None,
            entry_edge: None,
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };

        // Breaches the absolute-dollar cap (-0.8 <= -0.75) but loss fraction
        // is only 0.8/50 = 1.6%, nowhere near either the soft (15%) or hard
        // (35%) percentage thresholds — still a hard, unconditional trigger,
        // and the soft check must NOT fire here at all.
        assert!(monitor_hard_stop_loss_reason(&base, &limits).is_some());
        assert!(monitor_stop_loss_reason(&base, &limits).is_none());

        // Crosses the hard percentage ceiling (40% > 35%), independent of
        // the absolute-dollar cap (set high enough here to not fire).
        let hard_ceiling_breach = PositionSnapshot {
            unrealized_pnl: -20.0, // cost_basis 50.0 -> 40% loss
            ..base.clone()
        };
        let generous_dollar_cap = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 100.0,
            ..limits.clone()
        };
        assert!(monitor_hard_stop_loss_reason(&hard_ceiling_breach, &generous_dollar_cap).is_some());

        // Between soft (15%) and hard (35%) with a generous dollar cap:
        // soft fires, hard does not — this is exactly the review-eligible band.
        let soft_only_breach = PositionSnapshot {
            unrealized_pnl: -10.0, // cost_basis 50.0 -> 20% loss
            ..base
        };
        assert!(monitor_hard_stop_loss_reason(&soft_only_breach, &generous_dollar_cap).is_none());
        assert!(monitor_stop_loss_reason(&soft_only_breach, &generous_dollar_cap).is_some());
    }

    #[test]
    fn binary_single_event_market_matches_bare_matchups_win_props_and_geopolitical_brackets() {
        assert!(is_binary_single_event_market(
            "UFC Fight Night: Alberto Montes vs. Tommy McMillen"
        ));
        assert!(is_binary_single_event_market(
            "New York Liberty vs Las Vegas Aces"
        ));
        assert!(is_binary_single_event_market(
            "England to win the second half?"
        ));
        assert!(is_binary_single_event_market(
            "Will the method of victory for the 2026 FIFA World Cup Final be Argentina Win: Penalty Shootout?"
        ));
        assert!(is_binary_single_event_market(
            "Iran military action against a Gulf State on July 23?"
        ));

        // Quantitative-bracket markets (real ongoing data feed to check the
        // estimate against) must NOT be caught by this stricter bar.
        assert!(!is_binary_single_event_market(
            "Will the highest temperature in Seoul be 29°C on July 22?"
        ));
        assert!(!is_binary_single_event_market(
            "Will the price of Bitcoin be above $64,000 on July 20?"
        ));
        assert!(!is_binary_single_event_market(
            "Will 50-74 ships transit the Strait of Hormuz between July 20-July 26?"
        ));
        // Legitimate multi-source, well-covered single-outcome markets that
        // are not a bare matchup/win-prop/military-action question stay
        // un-flagged.
        assert!(!is_binary_single_event_market(
            "Will Scottie Scheffler win the 2026 The Open Championship?"
        ));
        assert!(!is_binary_single_event_market(
            "Will a Bitcoin spot ETF be approved in 2026?"
        ));
    }

    #[test]
    fn single_match_win_on_date_market_matches_the_confirmed_loss_template() {
        // The exact template behind three unprotected 99.9-100% losses
        // (SE Palmeiras, Zirə FK, Rīga FC) — see
        // `is_single_match_win_on_date_market`.
        assert!(is_single_match_win_on_date_market(
            "Will SE Palmeiras win on 2026-07-22?"
        ));
        assert!(is_single_match_win_on_date_market(
            "Will Zirə FK win on 2026-07-16?"
        ));
        assert!(is_single_match_win_on_date_market(
            "Will Rīga FC win on 2026-07-22?"
        ));
        assert!(is_single_match_win_on_date_market(
            "will eto fc win on 2026-07-14?"
        ));

        // Legitimate markets, including other "win"-phrased questions with a
        // date elsewhere, should NOT be caught.
        assert!(!is_single_match_win_on_date_market(
            "Will Scottie Scheffler win the 2026 The Open Championship?"
        ));
        assert!(!is_single_match_win_on_date_market(
            "Will a Bitcoin spot ETF be approved in 2026?"
        ));
        assert!(!is_single_match_win_on_date_market(
            "Will the Democratic nominee win in 2028?"
        ));
        assert!(!is_single_match_win_on_date_market(
            "Will SE Palmeiras win on July 22?"
        ));
    }

    #[test]
    fn evidence_starved_category_matches_sports_and_esports_betting_props() {
        assert!(is_evidence_starved_category("Spread: Las Vegas Aces (-5.5)"));
        assert!(is_evidence_starved_category(
            "Exact Score: Charlotte FC 1 - 1 Atlanta United FC?"
        ));
        assert!(is_evidence_starved_category(
            "Map Handicap: FAL (-1.5) vs 100 Thieves (+1.5)"
        ));
        assert!(is_evidence_starved_category(
            "Map 3 Total Rounds: Over/Under 22.5"
        ));
        assert!(is_evidence_starved_category("Games Total: O/U 2.5"));
        assert!(is_evidence_starved_category(
            "LoL: Anyone's Legend vs Bilibili Gaming (BO3) - LPL Group Ascend"
        ));
        assert!(is_evidence_starved_category(
            "Counter-Strike: magic vs 3DMAX (BO3) - BLAST Bounty Qualifier"
        ));

        // A named-matchup O/U line stays legitimate (see the other test) —
        // this one is only caught when it also carries one of the label
        // prefixes/markers above.
        assert!(!is_evidence_starved_category(
            "CF Montréal vs. Inter Miami CF: O/U 3.5"
        ));
    }

    #[test]
    fn evidence_starved_category_matches_tweet_count_brackets() {
        assert!(is_evidence_starved_category(
            "Will Elon Musk post 140-159 tweets from July 17 to July 24, 2026?"
        ));
        assert!(is_evidence_starved_category(
            "Will Elon Musk post <40 tweets from July 23 to July 25, 2026?"
        ));

        // A legitimate, non-bracket question about the same person shouldn't
        // be caught just for mentioning them.
        assert!(!is_evidence_starved_category(
            "Will Elon Musk step down as Tesla CEO in 2026?"
        ));
    }

    fn position_snapshot_for_market(market_id: &str, size: f64) -> shared_types::PositionSnapshot {
        shared_types::PositionSnapshot {
            market_id: market_id.to_string(),
            token_id: "token".to_string(),
            side: TradeSide::Yes,
            size,
            average_price: 0.5,
            current_price: 0.5,
            realized_pnl: 0.0,
            unrealized_pnl: 0.0,
            entry_held_side_probability: None,
            entry_edge: None,
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        }
    }

    #[test]
    fn candidate_market_is_already_held_matches_market_id_or_condition_id() {
        let mut candidate = candidate("market-1", 0.5);
        candidate.condition_id = Some("condition-1".to_string());

        let held_by_market_id = PortfolioSnapshot {
            positions: vec![position_snapshot_for_market("market-1", 5.0)],
            ..Default::default()
        };
        assert!(candidate_market_is_already_held(
            &candidate,
            &held_by_market_id
        ));

        let held_by_condition_id = PortfolioSnapshot {
            positions: vec![position_snapshot_for_market("condition-1", 5.0)],
            ..Default::default()
        };
        assert!(candidate_market_is_already_held(
            &candidate,
            &held_by_condition_id
        ));

        // A closed (zero-size) position doesn't count as held.
        let closed_position = PortfolioSnapshot {
            positions: vec![position_snapshot_for_market("market-1", 0.0)],
            ..Default::default()
        };
        assert!(!candidate_market_is_already_held(
            &candidate,
            &closed_position
        ));

        let no_overlap = PortfolioSnapshot {
            positions: vec![position_snapshot_for_market("other-market", 5.0)],
            ..Default::default()
        };
        assert!(!candidate_market_is_already_held(&candidate, &no_overlap));
    }

    fn no_trade_decision(probability: f64, confidence: f64) -> TradeDecision {
        TradeDecision {
            action: TradeAction::NoTrade,
            probability,
            market_probability: None,
            edge: None,
            confidence,
            reasoning: "test".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        }
    }

    fn market_with_prices(yes: f64, no: f64) -> MarketCandidate {
        let mut m = candidate("m", 0.5);
        m.yes_price = Some(yes);
        m.no_price = Some(no);
        m
    }

    #[test]
    fn winning_side_rule_promotes_no_when_no_is_underpriced_winner() {
        // Judge thinks YES 0.30 (so NO is the winner at 0.70); NO priced 0.60 ->
        // NO underpriced by 0.10. conf 0.60. Should become buy_no.
        let mut d = no_trade_decision(0.30, 0.60);
        let m = market_with_prices(0.40, 0.60);
        assert!(enforce_winning_side_buy(&mut d, &m, 0.03, 0.60));
        assert_eq!(d.action, TradeAction::BuyNo);
    }

    #[test]
    fn winning_side_rule_promotes_yes_when_yes_is_underpriced_winner() {
        let mut d = no_trade_decision(0.62, 0.60);
        let m = market_with_prices(0.55, 0.45); // YES winner (0.62) underpriced by 0.07
        assert!(enforce_winning_side_buy(&mut d, &m, 0.03, 0.60));
        assert_eq!(d.action, TradeAction::BuyYes);
    }

    #[test]
    fn winning_side_rule_ignores_implausibly_large_edges() {
        // Model says YES 0.88 but market prices YES 0.06 (an 82-point gap) — almost
        // certainly a model error, not a real edge. Must NOT auto-promote; respect
        // the judge's no_trade.
        let mut d = no_trade_decision(0.88, 0.70);
        let m = market_with_prices(0.06, 0.94);
        assert!(!enforce_winning_side_buy(&mut d, &m, 0.03, 0.55));
        assert_eq!(d.action, TradeAction::NoTrade);
    }

    #[test]
    fn winning_side_rule_never_buys_the_losing_side() {
        // Judge thinks YES 0.72 (YES is the winner) but YES is OVERpriced at
        // 0.915, so NO looks cheap (0.085). Must NOT buy the losing NO side.
        let mut d = no_trade_decision(0.72, 0.70);
        let m = market_with_prices(0.915, 0.085);
        assert!(!enforce_winning_side_buy(&mut d, &m, 0.03, 0.60));
        assert_eq!(d.action, TradeAction::NoTrade);
    }

    #[test]
    fn winning_side_rule_respects_confidence_and_edge_and_extreme_bars() {
        // Winner underpriced but confidence below bar -> no promotion.
        let mut low_conf = no_trade_decision(0.30, 0.54);
        assert!(!enforce_winning_side_buy(
            &mut low_conf,
            &market_with_prices(0.40, 0.60),
            0.03,
            0.60
        ));
        // Winner only underpriced by 0.01 (< min edge) -> no promotion.
        let mut thin = no_trade_decision(0.30, 0.70);
        assert!(!enforce_winning_side_buy(
            &mut thin,
            &market_with_prices(0.40, 0.69),
            0.03,
            0.60
        ));
        // Extreme-priced market -> no promotion.
        let mut extreme = no_trade_decision(0.02, 0.90);
        assert!(!enforce_winning_side_buy(
            &mut extreme,
            &market_with_prices(0.02, 0.98),
            0.03,
            0.60
        ));
    }

    #[test]
    fn market_movement_score_reads_one_day_change_abs() {
        let mut mover = candidate("mover", 0.5);
        mover.raw_market = json!({"oneDayPriceChange": -0.12});
        assert!((market_movement_score(&mover) - 0.12).abs() < 1e-9);
        assert!(market_movement_score(&mover) >= SCANNER_FRESH_MOVE_THRESHOLD);

        let mut calm = candidate("calm", 0.5);
        calm.raw_market = json!({"oneDayPriceChange": 0.001});
        assert!(market_movement_score(&calm) < SCANNER_FRESH_MOVE_THRESHOLD);

        // Missing field -> treated as calm (score 0).
        let mut nofield = candidate("nofield", 0.5);
        nofield.raw_market = json!({});
        assert_eq!(market_movement_score(&nofield), 0.0);
    }

    #[test]
    fn monitor_defaults_do_not_run_ai_probability_exit() {
        let monitor = shared_types::MonitorConfig::default();

        assert!(!monitor.ai_analysis_enabled);
        assert!(monitor.exit_on_stop_loss);
        assert!(!monitor.exit_on_probability_deterioration);
    }

    #[test]
    fn risk_only_monitor_exits_only_on_stop_loss_rules() {
        let limits = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 100.0,
            stop_loss_fraction: 0.15,
            ..Default::default()
        };
        let monitor = shared_types::MonitorConfig::default();
        let position = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "yes".to_string(),
            side: TradeSide::Yes,
            size: 10.0,
            average_price: 0.50,
            current_price: 0.40,
            realized_pnl: 0.0,
            unrealized_pnl: -1.0,
            entry_held_side_probability: Some(0.95),
            entry_edge: Some(0.20),
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };

        let (decision, notes) = monitor_risk_only_decision(&position, &limits, &monitor);

        assert_eq!(decision.action, TradeAction::SellYes);
        assert!(decision
            .reasoning
            .contains("deterministic stop-loss or take-profit risk limits"));
        assert!(notes
            .iter()
            .any(|note| note.contains("monitor_ai_analysis_enabled=false")));
        assert!(notes
            .iter()
            .any(|note| note.contains("stop_loss_triggered=true")));
    }

    #[test]
    fn risk_only_monitor_exits_on_take_profit_when_stop_loss_is_not_triggered() {
        let limits = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 100.0,
            stop_loss_fraction: 0.15,
            take_profit_fraction: 0.30,
            ..Default::default()
        };
        let monitor = shared_types::MonitorConfig::default();
        // cost_basis = 10.0 * 0.50 = 5.0; unrealized_pnl 2.0 -> gain fraction 0.40 >= 0.30.
        let position = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "yes".to_string(),
            side: TradeSide::Yes,
            size: 10.0,
            average_price: 0.50,
            current_price: 0.70,
            realized_pnl: 0.0,
            unrealized_pnl: 2.0,
            entry_held_side_probability: Some(0.60),
            entry_edge: Some(0.10),
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };

        let (decision, notes) = monitor_risk_only_decision(&position, &limits, &monitor);

        assert_eq!(decision.action, TradeAction::SellYes);
        assert!(decision
            .reasoning
            .contains("deterministic stop-loss or take-profit risk limits"));
        assert!(notes
            .iter()
            .any(|note| note.contains("take_profit_triggered=true")));
    }

    #[test]
    fn risk_only_monitor_does_not_exit_below_take_profit_threshold() {
        let limits = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 100.0,
            stop_loss_fraction: 0.15,
            take_profit_fraction: 0.30,
            ..Default::default()
        };
        let monitor = shared_types::MonitorConfig::default();
        // cost_basis = 10.0 * 0.50 = 5.0; unrealized_pnl 1.0 -> gain fraction 0.20 < 0.30.
        let position = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "yes".to_string(),
            side: TradeSide::Yes,
            size: 10.0,
            average_price: 0.50,
            current_price: 0.60,
            realized_pnl: 0.0,
            unrealized_pnl: 1.0,
            entry_held_side_probability: Some(0.60),
            entry_edge: Some(0.10),
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };

        let (decision, notes) = monitor_risk_only_decision(&position, &limits, &monitor);

        assert!(!decision.action.is_sell());
        assert!(notes
            .iter()
            .any(|note| note.contains("take_profit_triggered=false")));
    }

    #[test]
    fn risk_only_monitor_take_profit_is_skipped_when_disabled() {
        let limits = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 100.0,
            stop_loss_fraction: 0.15,
            take_profit_fraction: 0.30,
            ..Default::default()
        };
        let monitor = shared_types::MonitorConfig {
            exit_on_take_profit: false,
            ..Default::default()
        };
        let position = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "yes".to_string(),
            side: TradeSide::Yes,
            size: 10.0,
            average_price: 0.50,
            current_price: 0.70,
            realized_pnl: 0.0,
            unrealized_pnl: 2.0,
            entry_held_side_probability: Some(0.60),
            entry_edge: Some(0.10),
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };

        let (decision, notes) = monitor_risk_only_decision(&position, &limits, &monitor);

        assert!(!decision.action.is_sell());
        assert!(notes
            .iter()
            .any(|note| note.contains("take_profit_triggered=true")));
    }

    #[test]
    fn risk_only_monitor_exits_on_near_certain_price_regardless_of_gain_fraction() {
        let limits = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 100.0,
            stop_loss_fraction: 0.15,
            // A high entry price caps the achievable gain fraction below this,
            // so only the price-threshold trigger can fire here.
            take_profit_fraction: 0.30,
            take_profit_price_threshold: 0.95,
            ..Default::default()
        };
        let monitor = shared_types::MonitorConfig::default();
        // Bought NO at 0.80: max achievable gain fraction is (1.0-0.80)/0.80 =
        // 0.25, which can never reach take_profit_fraction 0.30. current_price
        // 0.96 crossed take_profit_price_threshold 0.95 though.
        let position = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "no".to_string(),
            side: TradeSide::No,
            size: 10.0,
            average_price: 0.80,
            current_price: 0.96,
            realized_pnl: 0.0,
            unrealized_pnl: 1.6,
            entry_held_side_probability: Some(0.20),
            entry_edge: Some(0.05),
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };
        assert!(position.unrealized_gain_fraction() < limits.take_profit_fraction);

        let (decision, notes) = monitor_risk_only_decision(&position, &limits, &monitor);

        assert_eq!(decision.action, TradeAction::SellNo);
        assert!(notes
            .iter()
            .any(|note| note.contains("near-certain take_profit_price_threshold")));
    }

    #[test]
    fn risk_only_monitor_does_not_exit_below_near_certain_price_threshold() {
        let limits = shared_types::RiskLimits {
            max_unrealized_loss_per_market: 100.0,
            stop_loss_fraction: 0.15,
            take_profit_fraction: 0.30,
            take_profit_price_threshold: 0.95,
            ..Default::default()
        };
        let monitor = shared_types::MonitorConfig::default();
        let position = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "no".to_string(),
            side: TradeSide::No,
            size: 10.0,
            average_price: 0.80,
            current_price: 0.90,
            realized_pnl: 0.0,
            unrealized_pnl: 1.0,
            entry_held_side_probability: Some(0.20),
            entry_edge: Some(0.05),
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };

        let (decision, notes) = monitor_risk_only_decision(&position, &limits, &monitor);

        assert!(!decision.action.is_sell());
        assert!(notes
            .iter()
            .any(|note| note.contains("take_profit_triggered=false")));
    }

    #[test]
    fn unrealized_gain_fraction_is_zero_for_losses_and_flat_positions() {
        let losing = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "yes".to_string(),
            side: TradeSide::Yes,
            size: 10.0,
            average_price: 0.50,
            current_price: 0.40,
            realized_pnl: 0.0,
            unrealized_pnl: -1.0,
            entry_held_side_probability: None,
            entry_edge: None,
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };
        assert_eq!(losing.unrealized_gain_fraction(), 0.0);

        let flat = PositionSnapshot {
            unrealized_pnl: 0.0,
            ..losing
        };
        assert_eq!(flat.unrealized_gain_fraction(), 0.0);
    }

    #[tokio::test]
    async fn load_config_applies_runtime_env_overrides() {
        let _guard = ENV_LOCK.lock().await;
        let env_names = [
            "OPENAI_BASE_URL",
            "OPENAI_MODEL",
            "OPENAI_REASONING_EFFORT",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_MODEL",
            "ANTHROPIC_REASONING_EFFORT",
            "AI_POLYMARKET_LLM_REASONING_EFFORT",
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
            "AI_POLYMARKET_MAX_MARKET_TIME_TO_CLOSE_SECONDS",
            "AI_POLYMARKET_NEAR_CLOSE_WINDOW_SECONDS",
            "AI_POLYMARKET_MIN_NEAR_CLOSE_PROBABILITY_EDGE",
            "AI_POLYMARKET_MAX_NEAR_CLOSE_SIDE_PRICE",
            "AI_POLYMARKET_MIN_EVIDENCE_ITEMS",
            "AI_POLYMARKET_MIN_EVIDENCE_SOURCES",
            "AI_POLYMARKET_LOW_EVIDENCE_SOURCE_ORDER_FRACTION",
            "AI_POLYMARKET_MONITOR_AI_ANALYSIS_ENABLED",
        ];
        let saved_env = env_names
            .iter()
            .map(|name| (*name, std::env::var(name).ok()))
            .collect::<Vec<_>>();

        std::env::set_var("OPENAI_BASE_URL", "http://ai-proxy.example/v1/responses");
        std::env::set_var("OPENAI_MODEL", "gpt-test");
        std::env::set_var("OPENAI_REASONING_EFFORT", "high");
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
        std::env::set_var("AI_POLYMARKET_MAX_MARKET_TIME_TO_CLOSE_SECONDS", "172800");
        std::env::set_var("AI_POLYMARKET_NEAR_CLOSE_WINDOW_SECONDS", "3600");
        std::env::set_var("AI_POLYMARKET_MIN_NEAR_CLOSE_PROBABILITY_EDGE", "0.20");
        std::env::set_var("AI_POLYMARKET_MAX_NEAR_CLOSE_SIDE_PRICE", "0.85");
        std::env::set_var("AI_POLYMARKET_MIN_EVIDENCE_ITEMS", "6");
        std::env::set_var("AI_POLYMARKET_MIN_EVIDENCE_SOURCES", "3");
        std::env::set_var("AI_POLYMARKET_LOW_EVIDENCE_SOURCE_ORDER_FRACTION", "0.25");
        std::env::set_var("AI_POLYMARKET_MONITOR_AI_ANALYSIS_ENABLED", "true");

        let temp_dir = TempDir::new().expect("tempdir should create");
        let config_path = temp_dir.path().join("config.toml");
        let config_text =
            toml::to_string(&SystemConfig::default()).expect("config should serialize");
        std_fs::write(&config_path, config_text).expect("config should write");

        let config = load_config(&config_path).await.expect("config should load");

        assert_eq!(config.llm.base_url, "http://ai-proxy.example/v1/responses");
        assert_eq!(config.llm.model, "gpt-test");
        assert_eq!(config.llm.reasoning_effort.as_deref(), Some("high"));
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
        assert_eq!(config.risk.max_market_time_to_close_seconds, 172800);
        assert_eq!(config.risk.near_close_window_seconds, 3600);
        assert_eq!(config.risk.min_near_close_probability_edge, 0.20);
        assert_eq!(config.risk.max_near_close_side_price, 0.85);
        assert_eq!(config.risk.min_evidence_items, 6);
        assert_eq!(config.risk.min_evidence_sources, 3);
        assert_eq!(config.risk.low_evidence_source_order_fraction, 0.25);
        assert!(config.monitor.ai_analysis_enabled);

        for (name, value) in saved_env {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }

    #[tokio::test]
    async fn build_llm_provider_builds_pool_with_claudecode_fallback() {
        let _guard = ENV_LOCK.lock().await;
        let saved = std::env::var("ANTHROPIC_API_KEY").ok();
        std::env::set_var("ANTHROPIC_API_KEY", "test-anthropic-key");

        let mut config = SystemConfig::default();
        config.llm.provider = "heuristic".to_string();
        config.llm.fallback = vec![shared_types::LlmBackendConfig {
            provider: "claudecode".to_string(),
            model: "claude-opus-4-8".to_string(),
            reasoning_effort: Some("high".to_string()),
            // api_key_env / base_url omitted → Anthropic defaults apply.
            api_key_env: None,
            base_url: None,
            web_search: false,
            fallback: Vec::new(),
        }];

        // Two backends → an LlmProviderPool is constructed without error.
        assert!(build_llm_provider(&config).is_ok());

        match saved {
            Some(value) => std::env::set_var("ANTHROPIC_API_KEY", value),
            None => std::env::remove_var("ANTHROPIC_API_KEY"),
        }
    }

    #[test]
    fn build_pooled_backend_rejects_unknown_provider() {
        let result = build_pooled_backend("mystery", "m", None, None, None, false);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn load_config_normalizes_blank_optional_strings() {
        let _guard = ENV_LOCK.lock().await;
        let env_names = [
            "AI_POLYMARKET_DEBUG",
            "POLYMARKET_USER_ADDRESS",
            "POLYMARKET_FUNDER",
        ];
        let saved_env = env_names
            .iter()
            .map(|name| (*name, std::env::var(name).ok()))
            .collect::<Vec<_>>();
        for name in env_names {
            std::env::remove_var(name);
        }

        let temp_dir = TempDir::new().expect("tempdir should create");
        let config_path = temp_dir.path().join("config.toml");
        let mut config = SystemConfig::default();
        config.application.api_key_env = Some("   ".to_string());
        config.llm.reasoning_effort = Some("   ".to_string());
        config.account.user_address = Some("   ".to_string());
        config.account.funder_address = Some(" 0xfunder ".to_string());
        let config_text = toml::to_string(&config).expect("config should serialize");
        std_fs::write(&config_path, config_text).expect("config should write");

        let config = load_config(&config_path).await.expect("config should load");

        assert_eq!(config.application.api_key_env, None);
        assert_eq!(config.llm.reasoning_effort, None);
        assert_eq!(config.account.user_address, None);
        assert_eq!(config.account.funder_address.as_deref(), Some("0xfunder"));

        for (name, value) in saved_env {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }

    #[tokio::test]
    async fn polymarket_funder_env_is_account_identity_fallback() {
        let _guard = ENV_LOCK.lock().await;
        let env_names = [
            "POLYMARKET_USER_ADDRESS",
            "POLYMARKET_ADDRESS",
            "POLYMARKET_FUNDER",
        ];
        let saved_env = env_names
            .iter()
            .map(|name| (*name, std::env::var(name).ok()))
            .collect::<Vec<_>>();
        std::env::remove_var("POLYMARKET_USER_ADDRESS");
        std::env::remove_var("POLYMARKET_ADDRESS");
        std::env::set_var("POLYMARKET_FUNDER", "0xfunder");

        let temp_dir = TempDir::new().expect("tempdir should create");
        let config_path = temp_dir.path().join("config.toml");
        let config_text =
            toml::to_string(&SystemConfig::default()).expect("config should serialize");
        std_fs::write(&config_path, config_text).expect("config should write");

        let config = load_config(&config_path).await.expect("config should load");
        let identity = AccountIdentity {
            user_address: config.account.user_address.clone(),
            funder_address: config.account.funder_address.clone(),
        };

        assert_eq!(config.account.user_address, None);
        assert_eq!(config.account.funder_address.as_deref(), Some("0xfunder"));
        assert_eq!(identity.account_key(), Some("0xfunder"));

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
                entry_source_tag_ids: Vec::new(),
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
            selected_market_source_tag_ids: Vec::new(),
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
                direction: OrderDirection::Buy,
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
                entry_source_tag_ids: Vec::new(),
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
            selected_market_source_tag_ids: Vec::new(),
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
                direction: OrderDirection::Buy,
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
    fn failed_order_response_makes_final_status_rejected() {
        let decision = decision_with(TradeAction::BuyYes, 0.7);
        let risk_result =
            shared_types::RiskResult::allowed("risk_checks_passed", "ok", Default::default());
        let order_response = failed_order_response("network timeout");

        let status = final_status_for(&decision, &risk_result, Some(&order_response));

        assert_eq!(order_response.status, OrderStatus::Failed);
        assert_eq!(status, RunStatus::Rejected);
    }

    #[test]
    fn buy_notification_includes_market_title_ai_judgement_and_polymarket_price() {
        let decision = TradeDecision {
            reasoning: "strong supporting evidence".to_string(),
            ..decision_with(TradeAction::BuyYes, 0.72)
        };
        let market = candidate("market-1", 1.0);
        let order = OrderResponse {
            status: OrderStatus::Accepted,
            exchange_order_id: Some("order-123".to_string()),
            message: "accepted".to_string(),
            submitted_at: chrono::Utc::now(),
        };

        let text = build_buy_notification(&decision, Some(&market), 5.0, &order);

        assert!(text.contains("Will X happen?"));
        assert!(text.contains("YES"));
        assert!(text.contains("0.4000"));
        assert!(text.contains("0.7200"));
        assert!(text.contains("strong supporting evidence"));
        assert!(text.contains("order-123"));
        assert!(text.contains("已提交"));
    }

    #[test]
    fn buy_notification_surfaces_raw_failure_message_including_proxy_errors() {
        let decision = decision_with(TradeAction::BuyNo, 0.3);
        let market = candidate("market-2", 1.0);
        let order = failed_order_response("failed to execute order request: connection reset by peer");

        let text = build_buy_notification(&decision, Some(&market), 2.0, &order);

        assert!(text.contains("❌"));
        assert!(text.contains("connection reset by peer"));
        assert!(text.contains("0.6000")); // BuyNo -> no_price
    }

    #[test]
    fn sell_reason_label_identifies_stop_loss_take_profit_and_manual_close() {
        let sell_decision = decision_with(TradeAction::SellYes, 0.4);
        let no_trade_decision = decision_with(TradeAction::NoTrade, 0.4);

        assert_eq!(
            sell_reason_label(&["stop_loss_triggered=true: breached".to_string()], &sell_decision),
            "止损 Stop-Loss"
        );
        assert_eq!(
            sell_reason_label(&["take_profit_triggered=true: reached".to_string()], &sell_decision),
            "止盈 Take-Profit"
        );
        assert_eq!(
            sell_reason_label(&["manual_close_requested=true".to_string()], &sell_decision),
            "人工平仓 Manual Close"
        );
        assert_eq!(
            sell_reason_label(&["cleanup_status=Completed: redeemed".to_string()], &no_trade_decision),
            "市场结算/清算 Resolution Cleanup"
        );
        assert_eq!(
            sell_reason_label(&["held-side probability deteriorated".to_string()], &sell_decision),
            "AI判断退出 AI Exit"
        );
        assert_eq!(sell_reason_label(&[], &no_trade_decision), "未知原因 Unknown");
    }

    #[test]
    fn sell_notification_includes_position_pnl_and_stop_loss_reason() {
        let position = account_position_with_condition("0xreal");
        let decision = decision_with(TradeAction::SellYes, 0.3);
        let notes = vec!["stop_loss_triggered=true: unrealized_pnl -1.50 breached -1.00".to_string()];
        let order = OrderResponse {
            status: OrderStatus::Accepted,
            exchange_order_id: Some("sell-order-1".to_string()),
            message: "accepted".to_string(),
            submitted_at: chrono::Utc::now(),
        };

        let text = build_sell_notification(&position, &decision, &notes, Some(&order), None);

        assert!(text.contains("止损 Stop-Loss"));
        assert!(text.contains("England to win the second half?"));
        assert!(text.contains("sell-order-1"));
        assert!(text.contains("-1.5000")); // total_pnl = realized_pnl + cash_pnl = 0.0 + -1.5
    }

    #[test]
    fn should_notify_sell_suppresses_dry_run_order_and_cleanup() {
        let dry_run_order = OrderResponse {
            status: OrderStatus::DryRun,
            exchange_order_id: None,
            message: "dry run".to_string(),
            submitted_at: chrono::Utc::now(),
        };
        let accepted_order = OrderResponse {
            status: OrderStatus::Accepted,
            exchange_order_id: Some("order-1".to_string()),
            message: "accepted".to_string(),
            submitted_at: chrono::Utc::now(),
        };
        let dry_run_cleanup = PositionCleanupResponse {
            action: shared_types::CleanupAction::RedeemNegRisk,
            status: CleanupStatus::DryRun,
            market_key: "market-1".to_string(),
            condition_id: None,
            transaction_hash: None,
            block_number: None,
            message: "would redeem".to_string(),
            submitted_at: chrono::Utc::now(),
        };
        let completed_cleanup = PositionCleanupResponse {
            status: CleanupStatus::Completed,
            ..dry_run_cleanup.clone()
        };

        // No repeated notification for a dry-run-only outcome (the reported bug:
        // this fired identically every monitor cycle for a redeemable position
        // stuck behind `cleanup.execution_mode = "dry_run"`).
        assert!(!should_notify_sell(Some(&dry_run_order), None));
        assert!(!should_notify_sell(None, Some(&dry_run_cleanup)));
        assert!(!should_notify_sell(None, None));

        // Real outcomes still notify.
        assert!(should_notify_sell(Some(&accepted_order), None));
        assert!(should_notify_sell(None, Some(&completed_cleanup)));
    }

    #[test]
    fn evidence_coverage_counts_only_market_related_results() {
        let market = MarketCandidate {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            ..candidate("market", 1.0)
        };
        let search_evidence = SearchEvidenceBundle {
            query_plan: SearchQueryPlan {
                keywords: vec!["OpenAI".to_string(), "GPT-6".to_string()],
                search_queries: vec!["OpenAI GPT-6".to_string()],
            },
            responses: vec![shared_types::SearchResponse {
                query: "OpenAI GPT-6".to_string(),
                results: vec![
                    search_result(
                        "Reuters: OpenAI has not announced GPT-6",
                        "OpenAI release timing remains unclear.",
                        "https://example.com/openai-gpt6/news",
                        "news",
                    ),
                    search_result(
                        "Developers discuss GPT-6 release timing",
                        "OpenAI users are watching whether GPT-6 appears before 2027.",
                        "https://example.com/openai-gpt6/reddit",
                        "reddit",
                    ),
                    search_result(
                        "Unrelated football result",
                        "The match ended yesterday.",
                        "https://example.com/sports",
                        "news",
                    ),
                ],
                source_statuses: Vec::new(),
                total_results: 3,
                raw_meta: Value::Null,
            }],
        };

        let coverage = evidence_coverage_for_market(&search_evidence, Some(&market));

        assert_eq!(coverage.total_results, 2);
        assert_eq!(coverage.source_count, 2);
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
                entry_source_tag_ids: Vec::new(),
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
                entry_source_tag_ids: Vec::new(),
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
            selected_market_source_tag_ids: Vec::new(),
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
                direction: OrderDirection::Buy,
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

    fn search_result(title: &str, content: &str, url: &str, source: &str) -> SearchResult {
        SearchResult {
            title: title.to_string(),
            content: content.to_string(),
            url: url.to_string(),
            source: source.to_string(),
            author: None,
            published_at: None,
            score: 0.9,
            full_content: None,
        }
    }

    fn minimal_trading_record(
        account: AccountIdentity,
        condition_id: Option<&str>,
        market_id: Option<&str>,
    ) -> AiTradingRecord {
        AiTradingRecord {
            run_id: uuid::Uuid::new_v4(),
            created_at: chrono::Utc::now(),
            account,
            execution_mode: ExecutionMode::LiveTrade,
            status: RunStatus::Completed,
            user_question: "Some held market".to_string(),
            selected_market_id: market_id.map(str::to_string),
            selected_condition_id: condition_id.map(str::to_string),
            selected_market_question: None,
            selected_market_source_tag_ids: Vec::new(),
            decision: TradeDecision {
                action: TradeAction::BuyNo,
                probability: 0.4,
                market_probability: Some(0.5),
                edge: Some(0.1),
                confidence: 0.6,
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
            order_request: None,
            order_response: None,
            audit_path: "audit.json".to_string(),
            decision_trace: None,
        }
    }

    #[tokio::test]
    async fn recover_market_id_from_history_finds_most_recent_matching_condition_id() {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let store = FileTradingRecordStore::new(temp_dir.path());
        let account = AccountIdentity {
            user_address: Some("0xabc".to_string()),
            funder_address: None,
        };

        // An older, unrelated record, then the entry for the condition we care
        // about, should still resolve correctly regardless of scan order.
        store
            .append_trading_record(&minimal_trading_record(
                account.clone(),
                Some("0xother"),
                Some("999"),
            ))
            .await
            .expect("append should succeed");
        store
            .append_trading_record(&minimal_trading_record(
                account.clone(),
                Some("0xdynamo"),
                Some("2772090"),
            ))
            .await
            .expect("append should succeed");

        let cache = Mutex::new(BTreeMap::new());
        let recovered = recover_market_id_from_history(&store, &cache, &account, "0xdynamo")
            .await
            .expect("market_id should be recovered from history");
        assert_eq!(recovered, "2772090");

        // Unknown condition_id: no match anywhere in history.
        assert!(
            recover_market_id_from_history(&store, &cache, &account, "0xmissing")
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn recover_market_id_from_history_uses_cache_without_rereading_history() {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let store = FileTradingRecordStore::new(temp_dir.path());
        let account = AccountIdentity {
            user_address: Some("0xabc".to_string()),
            funder_address: None,
        };
        store
            .append_trading_record(&minimal_trading_record(
                account.clone(),
                Some("0xdynamo"),
                Some("2772090"),
            ))
            .await
            .expect("append should succeed");

        let cache = Mutex::new(BTreeMap::new());
        let first = recover_market_id_from_history(&store, &cache, &account, "0xdynamo")
            .await
            .expect("first lookup should recover from history");
        assert_eq!(first, "2772090");

        // Delete the history file entirely: a cache-hit lookup must still
        // succeed since it should never touch the file again.
        std_fs::remove_file(temp_dir.path().join("0xabc").join("ai-trades.jsonl"))
            .expect("history file should exist to remove");
        let second = recover_market_id_from_history(&store, &cache, &account, "0xdynamo")
            .await
            .expect("cached lookup should succeed without the history file");
        assert_eq!(second, "2772090");
    }

    #[tokio::test]
    async fn recover_entry_source_tag_ids_finds_most_recent_matching_condition_id() {
        // Regression test for the live 2026-07-27 incident: a held weather
        // position's monitor-time market re-match never carries Gamma tags,
        // silently breaking weather-specific handling. This is the fix —
        // recovering the tags from the position's own entry-time trading
        // record instead.
        let temp_dir = TempDir::new().expect("tempdir should create");
        let store = FileTradingRecordStore::new(temp_dir.path());
        let account = AccountIdentity {
            user_address: Some("0xabc".to_string()),
            funder_address: None,
        };

        // An older, unrelated record with different tags, then the entry
        // for the condition we care about, should still resolve correctly
        // regardless of scan order.
        store
            .append_trading_record(&AiTradingRecord {
                selected_market_source_tag_ids: vec![1],
                ..minimal_trading_record(account.clone(), Some("0xother"), Some("999"))
            })
            .await
            .expect("append should succeed");
        store
            .append_trading_record(&AiTradingRecord {
                selected_market_source_tag_ids: vec![shared_types::WEATHER_GAMMA_TAG_ID],
                ..minimal_trading_record(account.clone(), Some("0xtaipei"), Some("3096595"))
            })
            .await
            .expect("append should succeed");

        let cache = Mutex::new(BTreeMap::new());
        let recovered =
            recover_entry_source_tag_ids_from_history(&store, &cache, &account, "0xtaipei").await;
        assert_eq!(recovered, vec![shared_types::WEATHER_GAMMA_TAG_ID]);

        // Unknown condition_id: no match anywhere in history -> empty, not
        // an error.
        let missing =
            recover_entry_source_tag_ids_from_history(&store, &cache, &account, "0xmissing")
                .await;
        assert!(missing.is_empty());
    }

    #[tokio::test]
    async fn recover_entry_source_tag_ids_uses_cache_without_rereading_history() {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let store = FileTradingRecordStore::new(temp_dir.path());
        let account = AccountIdentity {
            user_address: Some("0xabc".to_string()),
            funder_address: None,
        };
        store
            .append_trading_record(&AiTradingRecord {
                selected_market_source_tag_ids: vec![shared_types::WEATHER_GAMMA_TAG_ID],
                ..minimal_trading_record(account.clone(), Some("0xtaipei"), Some("3096595"))
            })
            .await
            .expect("append should succeed");

        let cache = Mutex::new(BTreeMap::new());
        let first =
            recover_entry_source_tag_ids_from_history(&store, &cache, &account, "0xtaipei").await;
        assert_eq!(first, vec![shared_types::WEATHER_GAMMA_TAG_ID]);

        // Delete the history file entirely: a cache-hit lookup must still
        // succeed since it should never touch the file again.
        std_fs::remove_file(temp_dir.path().join("0xabc").join("ai-trades.jsonl"))
            .expect("history file should exist to remove");
        let second =
            recover_entry_source_tag_ids_from_history(&store, &cache, &account, "0xtaipei").await;
        assert_eq!(second, vec![shared_types::WEATHER_GAMMA_TAG_ID]);
    }

    // --- run_pre_screener_chain -------------------------------------------

    enum ScriptedOutcome {
        Buy(TradeAction),
        NoTrade,
        Error,
    }

    /// Fake `LlmProvider` for exercising `run_pre_screener_chain`'s control
    /// flow without a real gateway: returns a scripted outcome and counts how
    /// many times `analyze_evidence` was actually called, so a test can
    /// assert a later stage was never invoked once an earlier one fails.
    struct ScriptedLlmProvider {
        outcome: ScriptedOutcome,
        calls: Arc<Mutex<usize>>,
    }

    impl ScriptedLlmProvider {
        fn new(outcome: ScriptedOutcome) -> (Self, Arc<Mutex<usize>>) {
            let calls = Arc::new(Mutex::new(0usize));
            (
                Self {
                    outcome,
                    calls: Arc::clone(&calls),
                },
                calls,
            )
        }
    }

    #[async_trait::async_trait]
    impl LlmProvider for ScriptedLlmProvider {
        async fn build_search_plan(
            &self,
            _prompt: &PromptRecord,
            question: &str,
        ) -> anyhow::Result<llm_core::LlmOutput<SearchQueryPlan>> {
            Ok(llm_core::LlmOutput {
                parsed: SearchQueryPlan {
                    keywords: vec![question.to_string()],
                    search_queries: Vec::new(),
                },
                raw: json!({}),
            })
        }

        async fn analyze_evidence(
            &self,
            _prompt: &PromptRecord,
            _question: &str,
            _market: Option<&MarketCandidate>,
            _evidence: &[SearchResult],
        ) -> anyhow::Result<llm_core::LlmOutput<TradeDecision>> {
            *self.calls.lock().await += 1;
            match &self.outcome {
                ScriptedOutcome::Error => Err(anyhow!("scripted pre-screener failure")),
                ScriptedOutcome::NoTrade => Ok(llm_core::LlmOutput {
                    parsed: TradeDecision::conservative_no_trade("scripted no_trade"),
                    raw: json!({}),
                }),
                ScriptedOutcome::Buy(action) => Ok(llm_core::LlmOutput {
                    parsed: TradeDecision {
                        action: action.clone(),
                        probability: 0.7,
                        market_probability: None,
                        edge: None,
                        confidence: 0.8,
                        reasoning: "scripted buy".to_string(),
                        supporting_evidence: Vec::new(),
                        opposing_evidence: Vec::new(),
                    },
                    raw: json!({}),
                }),
            }
        }
    }

    fn scripted_engine(outcome: ScriptedOutcome, prompt_dir: &std::path::Path) -> (ReasoningEngine, Arc<Mutex<usize>>) {
        let (provider, calls) = ScriptedLlmProvider::new(outcome);
        (
            ReasoningEngine::new(PromptManager::new(prompt_dir.to_path_buf()), Arc::new(provider)),
            calls,
        )
    }

    fn pre_screener_test_prompt_dir() -> TempDir {
        let dir = TempDir::new().expect("tempdir should create");
        std_fs::write(
            dir.path().join("analyze_search_evidence.txt"),
            "# version: test\nQuestion: {{question}}\nEvidence: {{evidence}}\n",
        )
        .expect("prompt template should write");
        dir
    }

    /// One fresh, official-tier evidence item — clears
    /// `ReasoningEngine`'s evidence-quality gate (`apply_evidence_quality_gate`)
    /// so a scripted buy_yes/buy_no decision survives unmodified. These chain
    /// tests are about the pre-screener control flow, not the quality gate
    /// itself, so evidence just needs to be "good enough," not realistic.
    fn fresh_official_evidence() -> Vec<SearchResult> {
        vec![SearchResult {
            title: "Test evidence".to_string(),
            content: "test".to_string(),
            url: "https://example.gov/test".to_string(),
            source: "official".to_string(),
            author: None,
            published_at: Some(chrono::Utc::now()),
            score: 1.0,
            full_content: None,
        }]
    }

    #[tokio::test]
    async fn pre_screener_chain_empty_is_a_noop() {
        let result = run_pre_screener_chain("test-run", &[], "Will X happen?", None, &[]).await;

        assert_eq!(result.action, None);
        assert_eq!(result.skip_reason, None);
        assert!(result.prompts.is_empty());
        assert!(result.llm_outputs.is_empty());
    }

    #[tokio::test]
    async fn pre_screener_chain_single_stage_agrees() {
        let dir = pre_screener_test_prompt_dir();
        let (engine, calls) = scripted_engine(ScriptedOutcome::Buy(TradeAction::BuyYes), dir.path());

        let evidence = fresh_official_evidence();
        let result = run_pre_screener_chain("test-run", &[engine], "Will X happen?", None, &evidence).await;

        assert_eq!(result.action, Some(TradeAction::BuyYes));
        assert_eq!(result.skip_reason, None);
        assert_eq!(result.prompts.len(), 1);
        assert_eq!(*calls.lock().await, 1);
    }

    #[tokio::test]
    async fn pre_screener_chain_single_stage_declines_to_trade() {
        let dir = pre_screener_test_prompt_dir();
        let (engine, _calls) = scripted_engine(ScriptedOutcome::NoTrade, dir.path());

        let result = run_pre_screener_chain("test-run", &[engine], "Will X happen?", None, &[]).await;

        assert_eq!(result.action, None);
        assert!(result
            .skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("pre_screener[0]") && reason.contains("declined")));
    }

    #[tokio::test]
    async fn pre_screener_chain_stage_error_stops_before_later_stages_run() {
        let dir = pre_screener_test_prompt_dir();
        let (failing_engine, failing_calls) = scripted_engine(ScriptedOutcome::Error, dir.path());
        let (never_called_engine, never_called_calls) =
            scripted_engine(ScriptedOutcome::Buy(TradeAction::BuyYes), dir.path());

        let evidence = fresh_official_evidence();
        let result = run_pre_screener_chain(
            "test-run",
            &[failing_engine, never_called_engine],
            "Will X happen?",
            None,
            &evidence,
        )
        .await;

        assert_eq!(result.action, None);
        // ReasoningEngine's own fail-safe (reasoning-engine/src/lib.rs:314-336)
        // never lets a provider Err propagate — it converts it to an Ok
        // conservative_no_trade decision first. So the chain sees a NoTrade
        // action here, not an Err, and reports it via the "declined to trade"
        // branch rather than "unavailable". Either way the important property
        // — the market is skipped and the next stage never runs — holds.
        assert!(result
            .skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("pre_screener[0]") && reason.contains("declined")));
        assert_eq!(*failing_calls.lock().await, 1);
        assert_eq!(
            *never_called_calls.lock().await,
            0,
            "a later stage must never run once an earlier stage fails"
        );
    }

    #[tokio::test]
    async fn pre_screener_chain_disagreement_stops_before_later_stages_run() {
        let dir = pre_screener_test_prompt_dir();
        let (stage0, stage0_calls) = scripted_engine(ScriptedOutcome::Buy(TradeAction::BuyYes), dir.path());
        let (stage1, stage1_calls) = scripted_engine(ScriptedOutcome::Buy(TradeAction::BuyNo), dir.path());
        let (stage2, stage2_calls) = scripted_engine(ScriptedOutcome::Buy(TradeAction::BuyYes), dir.path());

        let evidence = fresh_official_evidence();
        let result = run_pre_screener_chain("test-run", &[stage0, stage1, stage2], "Will X happen?", None, &evidence).await;

        // chain_action retains the last AGREED value (from stage 0) even
        // though the chain then aborted — harmless, since the caller only
        // ever consults `action` when `skip_reason` is None (see
        // TradingAgent's chain_gate_passed check), which isn't the case here.
        assert_eq!(result.action, Some(TradeAction::BuyYes));
        assert!(result
            .skip_reason
            .as_deref()
            .is_some_and(|reason| reason.contains("pre_screener[1]") && reason.contains("disagreement")));
        assert_eq!(*stage0_calls.lock().await, 1);
        assert_eq!(*stage1_calls.lock().await, 1);
        assert_eq!(
            *stage2_calls.lock().await,
            0,
            "a later stage must never run once an earlier disagreement is found"
        );
        // Both stages that did run are still recorded for audit visibility.
        assert_eq!(result.prompts.len(), 2);
    }
}
