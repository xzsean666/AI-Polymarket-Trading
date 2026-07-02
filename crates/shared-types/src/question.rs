use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    ResearchOnly,
    #[default]
    DryRun,
    LiveTrade,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct UserQuestion {
    pub run_id: Uuid,
    pub question: String,
    pub requested_at: DateTime<Utc>,
    pub execution_mode: ExecutionMode,
    pub max_order_amount: Option<f64>,
    pub search_sources: Vec<String>,
}

impl UserQuestion {
    pub fn new(
        question: String,
        execution_mode: ExecutionMode,
        max_order_amount: Option<f64>,
        search_sources: Vec<String>,
    ) -> Self {
        Self {
            run_id: Uuid::new_v4(),
            question,
            requested_at: Utc::now(),
            execution_mode,
            max_order_amount,
            search_sources,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Completed,
    Rejected,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct WorkflowResponse {
    pub run_id: Uuid,
    pub status: RunStatus,
    pub execution_mode: ExecutionMode,
    pub decision: crate::TradeDecision,
    pub selected_market: Option<crate::MarketCandidate>,
    pub account_snapshot: Option<crate::AccountSnapshot>,
    pub portfolio_snapshot: crate::PortfolioSnapshot,
    pub risk_result: crate::RiskResult,
    pub order_request: Option<crate::OrderRequest>,
    pub order_response: Option<crate::OrderResponse>,
    pub audit_path: String,
    pub trading_record_path: Option<String>,
}
