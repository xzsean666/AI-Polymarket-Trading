use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MonitorMarketState {
    Active,
    Expired,
    Closed,
    Missing,
    Unmatched,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct MonitorPositionReport {
    pub market_state: MonitorMarketState,
    pub market_id: String,
    pub condition_id: Option<String>,
    pub token_id: Option<String>,
    pub side: Option<crate::TradeSide>,
    pub title: Option<String>,
    pub size: f64,
    pub average_price: f64,
    pub current_price: f64,
    pub total_pnl: f64,
    pub decision: crate::TradeDecision,
    pub risk_result: crate::RiskResult,
    pub order_request: Option<crate::OrderRequest>,
    pub order_response: Option<crate::OrderResponse>,
    pub cleanup_request: Option<crate::PositionCleanupRequest>,
    pub cleanup_response: Option<crate::PositionCleanupResponse>,
    pub audit_path: Option<String>,
    pub trading_record_path: Option<String>,
    pub cleanup_required: bool,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct MonitorCycleReport {
    pub cycle_id: Uuid,
    pub started_at: DateTime<Utc>,
    pub completed_at: DateTime<Utc>,
    pub execution_mode: crate::ExecutionMode,
    pub account: crate::AccountIdentity,
    pub scanned_positions: usize,
    pub generated_orders: usize,
    pub cleanup_required: usize,
    pub reports: Vec<MonitorPositionReport>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct MonitorStatus {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub execution_mode: crate::ExecutionMode,
    pub max_positions_per_cycle: usize,
    pub ai_analysis_enabled: bool,
    pub last_report: Option<MonitorCycleReport>,
}
