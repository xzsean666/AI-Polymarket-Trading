use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct AccountIdentity {
    #[serde(default)]
    pub user_address: Option<String>,
    #[serde(default)]
    pub funder_address: Option<String>,
}

impl AccountIdentity {
    pub fn account_key(&self) -> Option<&str> {
        non_empty(self.user_address.as_deref())
            .or_else(|| non_empty(self.funder_address.as_deref()))
    }

    pub fn is_configured(&self) -> bool {
        self.account_key().is_some()
    }
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    let value = value?.trim();
    (!value.is_empty()).then_some(value)
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountPositionSnapshot {
    pub proxy_wallet: Option<String>,
    pub asset: Option<String>,
    pub condition_id: Option<String>,
    pub size: f64,
    pub average_price: f64,
    pub initial_value: f64,
    pub current_price: f64,
    pub current_value: f64,
    pub realized_pnl: f64,
    pub cash_pnl: f64,
    pub percent_pnl: Option<f64>,
    pub total_bought: Option<f64>,
    pub percent_realized_pnl: Option<f64>,
    pub outcome: Option<String>,
    pub outcome_index: Option<i64>,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub redeemable: Option<bool>,
    pub mergeable: Option<bool>,
    pub negative_risk: Option<bool>,
    pub raw: Value,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountTradeSnapshot {
    pub proxy_wallet: Option<String>,
    pub side: Option<String>,
    pub asset: Option<String>,
    pub condition_id: Option<String>,
    pub size: Option<f64>,
    pub price: Option<f64>,
    pub timestamp: Option<i64>,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub outcome: Option<String>,
    pub transaction_hash: Option<String>,
    /// Polymarket `/activity` event type: "TRADE" for an order-book fill,
    /// "REDEEM" for a post-resolution conditional-token redemption (no CLOB
    /// side/price of its own; `price` is synthesized from usdcSize/size).
    /// `#[serde(default)]` so older persisted records without this field
    /// still deserialize.
    #[serde(default)]
    pub event_type: Option<String>,
    pub raw: Value,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountSnapshot {
    pub identity: AccountIdentity,
    pub fetched_at: DateTime<Utc>,
    pub positions: Vec<AccountPositionSnapshot>,
    pub recent_trades: Vec<AccountTradeSnapshot>,
    pub pnl_snapshot: AccountPnlSnapshot,
    pub portfolio_snapshot: crate::PortfolioSnapshot,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountPnlSnapshot {
    pub identity: AccountIdentity,
    pub sampled_at: DateTime<Utc>,
    pub total_position_value: f64,
    pub initial_position_value: f64,
    pub unrealized_cash_pnl: f64,
    pub realized_pnl: f64,
    pub total_pnl: f64,
    pub total_bought: f64,
    pub open_position_count: usize,
    pub recent_trade_count: usize,
    pub recent_trade_notional: f64,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct PromptVersionSummary {
    pub name: String,
    pub version: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct EvidenceSourceCount {
    pub source: String,
    pub count: usize,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct AiDecisionTrace {
    pub prompt_versions: Vec<PromptVersionSummary>,
    pub llm_output_count: usize,
    pub search_keywords: Vec<String>,
    pub search_queries: Vec<String>,
    pub evidence_count: usize,
    pub evidence_source_counts: Vec<EvidenceSourceCount>,
    pub oldest_evidence_at: Option<DateTime<Utc>>,
    pub newest_evidence_at: Option<DateTime<Utc>>,
    pub timeline_summary: Option<String>,
    pub source_quality: Option<String>,
    pub confidence_cap_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AiTradingRecord {
    pub run_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub account: AccountIdentity,
    pub execution_mode: crate::ExecutionMode,
    pub status: crate::RunStatus,
    pub user_question: String,
    pub selected_market_id: Option<String>,
    pub selected_condition_id: Option<String>,
    pub selected_market_question: Option<String>,
    /// Gamma tag_ids the selected market was fetched under at entry time
    /// (see `MarketCandidate.source_tag_ids`). Persisted here so a later
    /// position-monitor cycle can recover the correct tags via
    /// `apply_ai_entry_signal` — confirmed live 2026-07-27: the monitor's
    /// own market re-match (a public-search lookup, not the tag-based
    /// scanner fetch) never populates `source_tag_ids` itself, which
    /// silently broke weather-specific handling for every held position.
    #[serde(default)]
    pub selected_market_source_tag_ids: Vec<i64>,
    pub decision: crate::TradeDecision,
    pub risk_result: crate::RiskResult,
    pub portfolio_snapshot: crate::PortfolioSnapshot,
    pub order_request: Option<crate::OrderRequest>,
    pub order_response: Option<crate::OrderResponse>,
    pub audit_path: String,
    #[serde(default)]
    pub decision_trace: Option<AiDecisionTrace>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct TradingRecordList {
    pub account: AccountIdentity,
    pub record_path: String,
    pub records: Vec<AiTradingRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PositionAiAttribution {
    pub run_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub selected_market_id: Option<String>,
    pub selected_condition_id: Option<String>,
    pub selected_market_question: Option<String>,
    pub action: crate::TradeAction,
    pub probability: f64,
    pub confidence: f64,
    pub edge: Option<f64>,
    pub reasoning: String,
    pub source_quality: Option<String>,
    pub confidence_cap_reason: Option<String>,
    pub audit_path: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PositionOutcomeRecord {
    pub observed_at: DateTime<Utc>,
    pub account: AccountIdentity,
    pub condition_id: Option<String>,
    pub token_id: Option<String>,
    pub side: Option<crate::TradeSide>,
    pub title: Option<String>,
    pub slug: Option<String>,
    pub size: f64,
    pub average_price: f64,
    pub current_price: f64,
    pub initial_value: f64,
    pub current_value: f64,
    pub realized_pnl: f64,
    pub cash_pnl: f64,
    pub total_pnl: f64,
    pub percent_pnl: Option<f64>,
    pub is_loss: bool,
    pub loss_reason: Option<String>,
    pub ai_attribution: Option<PositionAiAttribution>,
    pub learning_notes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PositionOutcomeSeries {
    pub account: AccountIdentity,
    pub record_path: String,
    pub records: Vec<PositionOutcomeRecord>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountPnlSeries {
    pub account: AccountIdentity,
    pub record_path: String,
    pub points: Vec<AccountPnlSnapshot>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountLogEntry {
    pub observed_at: DateTime<Utc>,
    pub account: AccountIdentity,
    pub event: String,
    pub record_path: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AccountLog {
    pub record_path: String,
    pub entries: Vec<AccountLogEntry>,
}

#[cfg(test)]
mod tests {
    use super::AccountIdentity;

    #[test]
    fn account_key_falls_back_from_blank_user_to_funder() {
        let identity = AccountIdentity {
            user_address: Some("   ".to_string()),
            funder_address: Some("0xfunder".to_string()),
        };

        assert_eq!(identity.account_key(), Some("0xfunder"));
        assert!(identity.is_configured());
    }

    #[test]
    fn account_key_trims_configured_user_address() {
        let identity = AccountIdentity {
            user_address: Some("  0xuser  ".to_string()),
            funder_address: Some("0xfunder".to_string()),
        };

        assert_eq!(identity.account_key(), Some("0xuser"));
    }
}
