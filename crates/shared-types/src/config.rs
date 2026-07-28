use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct ApplicationConfig {
    pub bind_address: String,
    pub default_execution_mode: crate::ExecutionMode,
    #[serde(default)]
    pub api_key_env: Option<String>,
}

impl Default for ApplicationConfig {
    fn default() -> Self {
        Self {
            bind_address: "127.0.0.1:8080".to_string(),
            default_execution_mode: crate::ExecutionMode::DryRun,
            api_key_env: None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct LlmConfig {
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub reasoning_effort: Option<String>,
    pub api_key_env: String,
    pub base_url: String,
    /// Additional backends tried, in order, when the primary backend above
    /// errors. Each entry is a `[[llm.fallback]]` table in the config file.
    #[serde(default)]
    pub fallback: Vec<LlmBackendConfig>,
    /// Optional stronger "escalation" backend (`[llm.escalation]`). When set, a
    /// cheap primary screens every market, and only markets it flags as
    /// potentially tradable are re-analyzed independently by this backend, whose
    /// verdict is authoritative. The screen never feeds the primary's decision
    /// into this backend — it only gates whether the call happens.
    #[serde(default)]
    pub escalation: Option<LlmBackendConfig>,
    /// Ordered chain of screeners (`[[llm.pre_screeners]]`) that run BEFORE the
    /// primary screener above. Every stage must independently recommend
    /// buy_yes/buy_no AND agree with the previous stage's direction (the
    /// primary screener is the final, authoritative stage in the chain); any
    /// error, non-buy action, or disagreement anywhere skips the market
    /// immediately — fail-closed, no fallback, no retry-with-degraded-behavior.
    /// Empty (default) = today's single-screener behavior, unchanged. Each
    /// stage's own `fallback` field is parsed but deliberately never read: a
    /// pre-screener is always built as a bare provider, never a failover pool,
    /// since pooling would silently defeat the fail-closed guarantee.
    #[serde(default)]
    pub pre_screeners: Vec<LlmBackendConfig>,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: "heuristic".to_string(),
            model: "heuristic-v1".to_string(),
            reasoning_effort: None,
            api_key_env: "OPENAI_API_KEY".to_string(),
            base_url: "https://api.openai.com/v1/responses".to_string(),
            fallback: Vec::new(),
            escalation: None,
            pre_screeners: Vec::new(),
        }
    }
}

/// A single LLM backend in the failover pool. `api_key_env` and `base_url` are
/// optional; when omitted they default to values appropriate for `provider`
/// (e.g. `ANTHROPIC_API_KEY` and the Messages API URL for `claudecode`).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct LlmBackendConfig {
    pub provider: String,
    pub model: String,
    #[serde(default)]
    pub reasoning_effort: Option<String>,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub base_url: Option<String>,
    /// OpenAI-protocol only: attach the server-executed `web_search` tool so the
    /// model gathers live evidence itself. Ignored by other providers.
    #[serde(default)]
    pub web_search: bool,
    /// Additional backends tried, in order, when this backend errors. Only
    /// meaningful on the `[llm.escalation]` table today (`[[llm.escalation.fallback]]`);
    /// entries within `[[llm.fallback]]` itself don't chain further, so this
    /// stays empty there.
    #[serde(default)]
    pub fallback: Vec<LlmBackendConfig>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchApiConfig {
    pub base_url: String,
    pub timeout_seconds: u64,
    pub result_limit_per_query: usize,
    pub default_sources: Vec<String>,
    pub bypass_proxy: bool,
}

impl Default for SearchApiConfig {
    fn default() -> Self {
        Self {
            base_url: "http://ssr:10000".to_string(),
            timeout_seconds: 60,
            result_limit_per_query: 10,
            default_sources: vec!["news".to_string(), "reddit".to_string(), "x".to_string()],
            bypass_proxy: true,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PolymarketConfig {
    pub gamma_base_url: String,
    pub public_search_path: String,
    pub market_limit: usize,
}

impl Default for PolymarketConfig {
    fn default() -> Self {
        Self {
            gamma_base_url: "https://gamma-api.polymarket.com".to_string(),
            public_search_path: "/public-search".to_string(),
            market_limit: 100,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AuditConfig {
    pub directory: PathBuf,
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            directory: PathBuf::from("data/audit"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountConfig {
    #[serde(default)]
    pub user_address: Option<String>,
    #[serde(default)]
    pub funder_address: Option<String>,
    pub data_api_base_url: String,
    pub timeout_seconds: u64,
    pub sync_positions_on_run: bool,
    pub position_size_threshold: f64,
    pub max_positions_per_sync: usize,
    pub max_trades_per_sync: usize,
    pub trading_records_directory: PathBuf,
}

impl Default for AccountConfig {
    fn default() -> Self {
        Self {
            user_address: None,
            funder_address: None,
            data_api_base_url: "https://data-api.polymarket.com".to_string(),
            timeout_seconds: 30,
            sync_positions_on_run: false,
            position_size_threshold: 0.0,
            max_positions_per_sync: 500,
            max_trades_per_sync: 500,
            trading_records_directory: PathBuf::from("data/trading-records"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PromptConfig {
    pub directory: PathBuf,
}

impl Default for PromptConfig {
    fn default() -> Self {
        Self {
            directory: PathBuf::from("prompts"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Default)]
pub struct ObservabilityConfig {
    pub debug_mode: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct MonitorConfig {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub execution_mode: crate::ExecutionMode,
    pub max_positions_per_cycle: usize,
    pub exit_order_fraction: f64,
    #[serde(default)]
    pub ai_analysis_enabled: bool,
    pub exit_on_stop_loss: bool,
    #[serde(default = "default_exit_on_take_profit")]
    pub exit_on_take_profit: bool,
    pub exit_on_probability_deterioration: bool,
    pub skip_expired_markets: bool,
    /// Gamma tag_ids whose positions get an LLM review (fresh search +
    /// judgment) before the soft `stop_loss_fraction` forces an exit, instead
    /// of exiting immediately — see `stop_loss_llm_review_min_move_fraction`
    /// and `RiskLimits::stop_loss_hard_ceiling_fraction` (which still forces
    /// an exit unconditionally regardless of this list). Added 2026-07-27:
    /// weather-bracket markets (tag 84) are NegRisk multi-bucket markets
    /// where the forecast-informed call was correct 65.5% of the time at
    /// resolution but realized win rate was only 14.3%, because normal
    /// probability redistribution among sibling buckets was tripping the
    /// soft threshold before the market ever confirmed the call was wrong.
    /// Empty by default (today's behavior, unchanged) — production sets
    /// `[84]`; every other tag keeps forcing an immediate exit on the soft
    /// threshold exactly as before.
    #[serde(default)]
    pub stop_loss_llm_review_tag_ids: Vec<i64>,
    /// A reviewed position is only re-submitted to the LLM once its loss
    /// fraction has worsened by at least this much since the last review —
    /// otherwise the monitor cycle holds without re-invoking it. Prevents
    /// re-running the LLM every 5-minute cycle for a position sitting in an
    /// unchanged situation.
    #[serde(default = "default_stop_loss_llm_review_min_move_fraction")]
    pub stop_loss_llm_review_min_move_fraction: f64,
}

fn default_exit_on_take_profit() -> bool {
    true
}

fn default_stop_loss_llm_review_min_move_fraction() -> f64 {
    0.05
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_seconds: 900,
            execution_mode: crate::ExecutionMode::DryRun,
            max_positions_per_cycle: 20,
            exit_order_fraction: 1.0,
            ai_analysis_enabled: false,
            exit_on_stop_loss: true,
            exit_on_take_profit: default_exit_on_take_profit(),
            exit_on_probability_deterioration: false,
            skip_expired_markets: true,
            stop_loss_llm_review_tag_ids: Vec::new(),
            stop_loss_llm_review_min_move_fraction: default_stop_loss_llm_review_min_move_fraction(),
        }
    }
}

/// Opportunity scanner: periodically samples a broad universe of active, liquid,
/// near-term markets and runs the full analysis pipeline on each, trading any that
/// clear the risk gate. Random sampling (not top-N) ensures each round covers
/// different markets so edge is actually discovered rather than re-checking the
/// same few most-popular markets forever.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct ScannerConfig {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub execution_mode: crate::ExecutionMode,
    /// How many markets to randomly sample and deep-analyze per round.
    pub sample_size: usize,
    /// Minimum Gamma `liquidityNum` for a market to enter the candidate pool.
    pub min_liquidity: f64,
    /// Only consider markets whose end date is within this many seconds from now
    /// (and still in the future). Bounds the pool to tradeable near-term markets.
    pub close_within_seconds: u64,
    /// Skip markets closing sooner than this many seconds from now. Set at or
    /// above `near_close_window_seconds` to exclude near-close markets (which
    /// face a much stricter edge bar and almost never clear it), so sampling is
    /// spent on markets that can actually reach the normal entry threshold.
    #[serde(default)]
    pub min_close_seconds: u64,
    /// Upper bound on how many markets to pull into the universe before sampling.
    pub universe_limit: usize,
    /// Per-order USDC notional cap passed to each analysis run.
    pub max_order_amount: f64,
    /// Polymarket Gamma numeric tag IDs to restrict scanning to (e.g. Weather
    /// = 84, Geopolitics = 100265, Sports = 1, Strait of Hormuz = 262/104139).
    /// Empty (default) = no restriction, scan the full market universe like
    /// before this field existed. Confirmed live 2026-07-23: Gamma's
    /// `/markets` endpoint filters correctly on a single numeric `tag_id` per
    /// call (NOT `tag_slug`, which only works against `/events`); one call is
    /// made per configured tag and results are merged (see
    /// `market_finder::MarketScanFilter::tag_ids`). Look up IDs via
    /// `GET https://gamma-api.polymarket.com/tags`.
    #[serde(default)]
    pub include_tag_ids: Vec<i64>,
}

impl Default for ScannerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_seconds: 600,
            execution_mode: crate::ExecutionMode::DryRun,
            sample_size: 8,
            min_liquidity: 10_000.0,
            close_within_seconds: 432_000,
            min_close_seconds: 0,
            universe_limit: 500,
            max_order_amount: 1.0,
            include_tag_ids: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct TradeExecutionConfig {
    pub provider: String,
    pub clob_api_url: String,
    pub private_key_env: String,
    pub funder_env: String,
    pub signature_type: String,
}

impl Default for TradeExecutionConfig {
    fn default() -> Self {
        Self {
            provider: "guarded".to_string(),
            clob_api_url: "https://clob.polymarket.com".to_string(),
            private_key_env: "POLYMARKET_PK".to_string(),
            funder_env: "POLYMARKET_FUNDER".to_string(),
            signature_type: "poly1271".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct CleanupConfig {
    pub enabled: bool,
    pub provider: String,
    pub execution_mode: crate::ExecutionMode,
    pub max_actions_per_cycle: usize,
    pub allow_live_cleanup: bool,
    pub rpc_url_env: String,
    pub private_key_env: String,
    pub funder_env: String,
    pub chain_id: u64,
    pub collateral_token: String,
    pub allow_proxy_wallet_direct_cleanup: bool,
    pub allow_negative_risk_cleanup: bool,
}

impl Default for CleanupConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "guarded".to_string(),
            execution_mode: crate::ExecutionMode::DryRun,
            max_actions_per_cycle: 10,
            allow_live_cleanup: false,
            rpc_url_env: "POLYGON_RPC_URL".to_string(),
            private_key_env: "POLYMARKET_PK".to_string(),
            funder_env: "POLYMARKET_FUNDER".to_string(),
            chain_id: 137,
            collateral_token: "0xC011a7E12a19f7B1f670d46F03B03f3342E82DFB".to_string(),
            allow_proxy_wallet_direct_cleanup: false,
            allow_negative_risk_cleanup: false,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct NotificationConfig {
    /// Name of the environment variable holding the Slack Incoming Webhook
    /// URL. If that env var is unset or empty, Slack notifications are
    /// disabled entirely. The URL itself is never stored in config files,
    /// matching the `*_env` convention used for other secrets (see
    /// `CleanupConfig::private_key_env`).
    pub slack_webhook_url_env: String,
}

impl Default for NotificationConfig {
    fn default() -> Self {
        Self {
            slack_webhook_url_env: "SLACK_WEBHOOK_URL".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Default)]
pub struct SystemConfig {
    pub application: ApplicationConfig,
    pub llm: LlmConfig,
    pub search_api: SearchApiConfig,
    pub polymarket: PolymarketConfig,
    pub risk: crate::RiskLimits,
    #[serde(default)]
    pub account: AccountConfig,
    pub audit: AuditConfig,
    pub prompts: PromptConfig,
    #[serde(default)]
    pub observability: ObservabilityConfig,
    #[serde(default)]
    pub monitor: MonitorConfig,
    #[serde(default)]
    pub scanner: ScannerConfig,
    #[serde(default)]
    pub trade_execution: TradeExecutionConfig,
    #[serde(default)]
    pub cleanup: CleanupConfig,
    #[serde(default)]
    pub notifications: NotificationConfig,
}
