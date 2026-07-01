use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct RiskLimits {
    pub max_single_order_amount: f64,
    pub max_market_exposure: f64,
    pub max_total_exposure: f64,
    pub max_daily_loss: f64,
    pub min_confidence: f64,
    pub min_probability_edge: f64,
    pub min_liquidity: f64,
    pub max_price_staleness_seconds: u64,
    pub allow_live_trading: bool,
}

impl Default for RiskLimits {
    fn default() -> Self {
        Self {
            max_single_order_amount: 10.0,
            max_market_exposure: 25.0,
            max_total_exposure: 100.0,
            max_daily_loss: 20.0,
            min_confidence: 0.75,
            min_probability_edge: 0.08,
            min_liquidity: 500.0,
            max_price_staleness_seconds: 60,
            allow_live_trading: false,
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
        }
    }

    pub fn is_allowed(&self) -> bool {
        matches!(self.decision, RiskDecision::Allowed)
    }
}
