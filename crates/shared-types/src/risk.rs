use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct RiskLimits {
    pub max_single_order_amount: f64,
    pub max_market_exposure: f64,
    pub max_total_exposure: f64,
    pub max_daily_loss: f64,
    pub max_unrealized_loss_per_market: f64,
    pub stop_loss_fraction: f64,
    /// Unconditional loss ceiling — always forces an exit regardless of any
    /// LLM stop-loss review (`monitor.stop_loss_llm_review_tag_ids`), with no
    /// debounce. Added 2026-07-27 alongside that review mechanism: letting an
    /// LLM defer a weather position's stop-loss must never risk a repeat of
    /// the session's opening incident (three positions lost 99.9-100% of
    /// value when a stop-loss check was skipped entirely) — this is the
    /// backstop that guarantees it can't, no matter what the review decides.
    #[serde(default = "default_stop_loss_hard_ceiling_fraction")]
    pub stop_loss_hard_ceiling_fraction: f64,
    #[serde(default = "default_take_profit_fraction")]
    pub take_profit_fraction: f64,
    /// Independent take-profit trigger: exit once the held token's own price
    /// gets this close to its terminal value (1.0), regardless of the
    /// percentage gain over cost basis. A position entered at a high price
    /// (e.g. 0.80) can never reach a large `take_profit_fraction` even when the
    /// market has become near-certain, since price is capped at 1.0 — this
    /// catches that case by locking in the near-certain win early instead of
    /// waiting for full resolution.
    #[serde(default = "default_take_profit_price_threshold")]
    pub take_profit_price_threshold: f64,
    pub max_open_markets: usize,
    pub allow_averaging_down: bool,
    pub min_confidence: f64,
    pub min_probability_edge: f64,
    /// Stricter, separate bar for `enforce_winning_side_buy` — the rule that
    /// promotes a no_trade verdict into a real buy purely because probability/
    /// edge/confidence mechanically clear a bar, without re-checking why the
    /// judge said no_trade. Confirmed live (2026-07-23): reusing the base
    /// `min_probability_edge`/`min_confidence` (0.03/0.55 in production) let 9
    /// of 10 recent stop-loss losses through — real, well-sourced analyses
    /// (e.g. a football match judged 48-57% likely) that were correctly
    /// judged too uncertain for a real bet, mechanically converted into one
    /// anyway. Single-event markets like this don't have the statistical
    /// regularity that makes a thin edge reliably profitable, which is
    /// exactly the regime this rule operates in by design (see
    /// `WINNING_SIDE_PROMOTION_MAX_EDGE`), so its bars need to be higher than
    /// the general buy bar, not equal to it.
    #[serde(default = "default_winning_side_min_probability_edge")]
    pub winning_side_min_probability_edge: f64,
    #[serde(default = "default_winning_side_min_confidence")]
    pub winning_side_min_confidence: f64,
    /// Separate, higher edge bar purely for deciding whether a no_trade
    /// candidate is worth the expensive judge-escalation call (supplemental
    /// search + a second LLM call). Reusing `min_probability_edge` (0.03 in
    /// production) here made ~92% of all scanner candidates escalate,
    /// confirmed via a 2026-07-23 audit review of 1,789 scanner candidates.
    /// Escalating an already-decided buy is unaffected — this only gates the
    /// "primary said no_trade but its own numeric edge looks interesting"
    /// path.
    #[serde(default = "default_escalation_min_edge")]
    pub escalation_min_edge: f64,
    /// Stricter bar applied to ANY buy decision (whether the model called it
    /// directly or `enforce_winning_side_buy` promoted it) on a market whose
    /// resolution hinges on a single discrete event rather than a measurable
    /// quantity (a sports match/fight winner, a geopolitical action-or-not
    /// question) — as opposed to a quantitative-bracket market (weather,
    /// crypto price, shipping counts) that has an ongoing data feed to check
    /// the estimate against. User request 2026-07-23: these are exactly the
    /// "one event decides everything, loser goes to ~0" markets, and thin
    /// (barely-passing) confidence/edge on them proved to be exactly the
    /// losing pattern in Cluster A of the loss review. Deliberately separate
    /// from `winning_side_min_*` so it also applies to the model's own direct
    /// buy_yes/buy_no calls, not just overridden no_trades.
    #[serde(default = "default_single_event_min_confidence")]
    pub single_event_min_confidence: f64,
    #[serde(default = "default_single_event_min_probability_edge")]
    pub single_event_min_probability_edge: f64,
    pub min_held_side_probability: f64,
    pub min_held_position_edge: f64,
    pub max_probability_deterioration: f64,
    pub min_liquidity: f64,
    pub max_price_staleness_seconds: u64,
    #[serde(default = "default_max_market_time_to_close_seconds")]
    pub max_market_time_to_close_seconds: u64,
    #[serde(default = "default_near_close_window_seconds")]
    pub near_close_window_seconds: u64,
    #[serde(default = "default_min_near_close_probability_edge")]
    pub min_near_close_probability_edge: f64,
    #[serde(default = "default_max_near_close_side_price")]
    pub max_near_close_side_price: f64,
    /// Unconditional entry-price ceiling (unlike `max_near_close_side_price`,
    /// which only applies inside the near-close window): never BUY a side
    /// already priced above this, regardless of time to close. User request
    /// 2026-07-24, backed by two of the largest realized losses in this
    /// session's full-history review: entries at 0.81/0.87 that lost 84%/-
    /// 0.836/-0.844 when the price collapsed — a side priced this high is
    /// already read by the market as a near-lock, so the trade's own upside
    /// is small (can't go much above 1.0) while a wrong read still loses
    /// nearly the whole stake.
    #[serde(default = "default_max_buy_price")]
    pub max_buy_price: f64,
    #[serde(default = "default_min_evidence_items")]
    pub min_evidence_items: usize,
    #[serde(default = "default_min_evidence_sources")]
    pub min_evidence_sources: usize,
    #[serde(default)]
    pub low_evidence_source_order_fraction: f64,
    /// Same reduced-size escape hatch as `low_evidence_source_order_fraction`,
    /// but for the raw evidence-item-count gate (`min_evidence_items`) instead
    /// of the source-diversity gate (`min_evidence_sources`). Defaults to 0.0
    /// (hard reject, current behavior) so existing configs are unaffected
    /// until this is explicitly set. A market with literally zero relevant
    /// evidence items still always hard-rejects regardless of this fraction —
    /// only a partial shortfall (at least 1 relevant item, but fewer than
    /// `min_evidence_items`) is eligible for the reduced-size order.
    #[serde(default)]
    pub low_evidence_items_order_fraction: f64,
    /// Floor below which an order is rejected before ever reaching the
    /// exchange. Polymarket's CLOB rejects any marketable order under $1
    /// notional ("invalid amount ... min size: 1") — without this floor,
    /// `low_evidence_source_order_fraction` can shrink an order below that
    /// minimum (e.g. 0.25 x $1.00 = $0.25) and it fails at submission every
    /// time instead of being caught here with a clear reason.
    #[serde(default = "default_min_order_amount")]
    pub min_order_amount: f64,
    #[serde(default = "default_max_slippage_fraction")]
    pub max_slippage_fraction: f64,
    pub allow_live_trading: bool,
}

impl Default for RiskLimits {
    fn default() -> Self {
        Self {
            max_single_order_amount: 5.0,
            max_market_exposure: 15.0,
            max_total_exposure: 50.0,
            max_daily_loss: 10.0,
            max_unrealized_loss_per_market: 5.0,
            stop_loss_fraction: 0.15,
            stop_loss_hard_ceiling_fraction: default_stop_loss_hard_ceiling_fraction(),
            take_profit_fraction: default_take_profit_fraction(),
            take_profit_price_threshold: default_take_profit_price_threshold(),
            max_open_markets: 10,
            allow_averaging_down: false,
            min_confidence: 0.75,
            min_probability_edge: 0.08,
            winning_side_min_probability_edge: default_winning_side_min_probability_edge(),
            winning_side_min_confidence: default_winning_side_min_confidence(),
            escalation_min_edge: default_escalation_min_edge(),
            single_event_min_confidence: default_single_event_min_confidence(),
            single_event_min_probability_edge: default_single_event_min_probability_edge(),
            min_held_side_probability: 0.52,
            min_held_position_edge: 0.03,
            max_probability_deterioration: 0.08,
            min_liquidity: 500.0,
            max_price_staleness_seconds: 60,
            max_market_time_to_close_seconds: default_max_market_time_to_close_seconds(),
            near_close_window_seconds: default_near_close_window_seconds(),
            min_near_close_probability_edge: default_min_near_close_probability_edge(),
            max_near_close_side_price: default_max_near_close_side_price(),
            max_buy_price: default_max_buy_price(),
            min_evidence_items: default_min_evidence_items(),
            min_evidence_sources: default_min_evidence_sources(),
            low_evidence_source_order_fraction: 0.0,
            low_evidence_items_order_fraction: 0.0,
            min_order_amount: default_min_order_amount(),
            max_slippage_fraction: default_max_slippage_fraction(),
            allow_live_trading: false,
        }
    }
}

fn default_min_order_amount() -> f64 {
    1.0
}

/// For positions not eligible for the LLM stop-loss review
/// (`monitor.stop_loss_llm_review_tag_ids`), this is never reached — the
/// existing `stop_loss_fraction` (0.15) always fires first and forces an
/// exit exactly as before. It only matters for reviewed positions, where it
/// is the absolute ceiling the review cannot defer past.
fn default_stop_loss_hard_ceiling_fraction() -> f64 {
    0.35
}

fn default_winning_side_min_probability_edge() -> f64 {
    0.08
}

fn default_winning_side_min_confidence() -> f64 {
    0.65
}

fn default_escalation_min_edge() -> f64 {
    0.08
}

fn default_single_event_min_confidence() -> f64 {
    0.65
}

fn default_single_event_min_probability_edge() -> f64 {
    0.08
}

fn default_max_slippage_fraction() -> f64 {
    0.03
}

/// Unlike `stop_loss_fraction` (capped at 1.0: a position can lose at most its
/// full cost basis), a gain can exceed 100% of cost basis for a low-priced
/// entry (e.g. bought at 0.20, price moves to 0.90), so this default is a
/// deliberately high, rarely-reached bar rather than a 0..=1 probability.
fn default_take_profit_fraction() -> f64 {
    1.0
}

/// 1.0 (never triggers below full terminal resolution) unless configured
/// lower; a price is always in [0, 1] so this is a plain probability bound.
fn default_take_profit_price_threshold() -> f64 {
    1.0
}

fn default_max_market_time_to_close_seconds() -> u64 {
    5 * 24 * 60 * 60
}

fn default_near_close_window_seconds() -> u64 {
    24 * 60 * 60
}

fn default_min_near_close_probability_edge() -> f64 {
    0.15
}

fn default_max_near_close_side_price() -> f64 {
    0.90
}

/// Permissive baseline (existing deployments without this field explicitly
/// set keep today's behavior); production config sets this tighter (0.75)
/// per user request.
fn default_max_buy_price() -> f64 {
    0.95
}

fn default_min_evidence_items() -> usize {
    5
}

fn default_min_evidence_sources() -> usize {
    2
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct EvidenceCoverage {
    pub total_results: usize,
    pub source_count: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PositionSnapshot {
    pub market_id: String,
    pub token_id: String,
    pub side: crate::TradeSide,
    pub size: f64,
    pub average_price: f64,
    pub current_price: f64,
    pub realized_pnl: f64,
    pub unrealized_pnl: f64,
    #[serde(default)]
    pub entry_held_side_probability: Option<f64>,
    #[serde(default)]
    pub entry_edge: Option<f64>,
    #[serde(default)]
    pub entry_decision_run_id: Option<uuid::Uuid>,
    /// Gamma tag_ids the market was fetched under at entry time, recovered
    /// from the trading record by `apply_ai_entry_signal` — see
    /// `AiTradingRecord.selected_market_source_tag_ids` for why this exists.
    #[serde(default)]
    pub entry_source_tag_ids: Vec<i64>,
}

impl PositionSnapshot {
    pub fn exposure(&self) -> f64 {
        (self.size * self.current_price).abs()
    }

    pub fn cost_basis(&self) -> f64 {
        (self.size * self.average_price).abs()
    }

    /// Capital committed to this position for risk-limit purposes: the larger of
    /// its cost basis and its current mark-to-market value. Using the max means a
    /// position whose price has fallen still counts the capital originally
    /// deployed, so exposure limits cannot be evaded by marking down.
    pub fn committed_capital(&self) -> f64 {
        self.exposure().max(self.cost_basis())
    }

    pub fn unrealized_loss_fraction(&self) -> f64 {
        let cost_basis = self.cost_basis();
        if cost_basis <= f64::EPSILON || self.unrealized_pnl >= 0.0 {
            0.0
        } else {
            self.unrealized_pnl.abs() / cost_basis
        }
    }

    pub fn unrealized_gain_fraction(&self) -> f64 {
        let cost_basis = self.cost_basis();
        if cost_basis <= f64::EPSILON || self.unrealized_pnl <= 0.0 {
            0.0
        } else {
            self.unrealized_pnl / cost_basis
        }
    }

    pub fn is_losing(&self) -> bool {
        self.unrealized_pnl < 0.0
    }

    pub fn is_open(&self) -> bool {
        self.size.abs() > f64::EPSILON
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct PortfolioSnapshot {
    pub positions: Vec<PositionSnapshot>,
    pub total_exposure: f64,
    pub daily_realized_pnl: f64,
    pub updated_at: Option<DateTime<Utc>>,
}

impl PortfolioSnapshot {
    pub fn effective_total_exposure(&self) -> f64 {
        let position_exposure = self
            .positions
            .iter()
            .map(PositionSnapshot::committed_capital)
            .sum::<f64>();

        self.total_exposure.max(position_exposure)
    }

    pub fn market_exposure(&self, market_id: &str) -> f64 {
        self.positions
            .iter()
            .filter(|position| position.is_open() && position.market_id == market_id)
            .map(PositionSnapshot::committed_capital)
            .sum()
    }

    pub fn open_market_count(&self) -> usize {
        self.positions
            .iter()
            .filter(|position| position.is_open())
            .map(|position| position.market_id.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    }

    pub fn has_open_position_in_market(&self, market_id: &str) -> bool {
        self.positions
            .iter()
            .any(|position| position.is_open() && position.market_id == market_id)
    }

    pub fn position_for_side(
        &self,
        market_id: &str,
        side: &crate::TradeSide,
    ) -> Option<&PositionSnapshot> {
        self.positions.iter().find(|position| {
            position.is_open() && position.market_id == market_id && &position.side == side
        })
    }

    pub fn position_for_opposite_side(
        &self,
        market_id: &str,
        side: &crate::TradeSide,
    ) -> Option<&PositionSnapshot> {
        self.positions.iter().find(|position| {
            position.is_open() && position.market_id == market_id && position.side != *side
        })
    }

    pub fn daily_loss(&self) -> f64 {
        if self.daily_realized_pnl < 0.0 {
            self.daily_realized_pnl.abs()
        } else {
            0.0
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RiskDecision {
    Allowed,
    Rejected,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct RiskResult {
    pub decision: RiskDecision,
    pub reason_code: String,
    pub explanation: String,
    pub checked_at: DateTime<Utc>,
    pub limits: RiskLimits,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved_order_amount: Option<f64>,
}

impl RiskResult {
    pub fn allowed(
        reason_code: impl Into<String>,
        explanation: impl Into<String>,
        limits: RiskLimits,
    ) -> Self {
        Self {
            decision: RiskDecision::Allowed,
            reason_code: reason_code.into(),
            explanation: explanation.into(),
            checked_at: Utc::now(),
            limits,
            approved_order_amount: None,
        }
    }

    pub fn rejected(
        reason_code: impl Into<String>,
        explanation: impl Into<String>,
        limits: RiskLimits,
    ) -> Self {
        Self {
            decision: RiskDecision::Rejected,
            reason_code: reason_code.into(),
            explanation: explanation.into(),
            checked_at: Utc::now(),
            limits,
            approved_order_amount: None,
        }
    }

    pub fn is_allowed(&self) -> bool {
        matches!(self.decision, RiskDecision::Allowed)
    }

    pub fn with_approved_order_amount(mut self, amount: f64) -> Self {
        self.approved_order_amount = Some(amount);
        self
    }
}
