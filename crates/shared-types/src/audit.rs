use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PromptRecord {
    pub name: String,
    pub version: String,
    pub rendered_text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AuditRecord {
    pub run_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub execution_mode: crate::ExecutionMode,
    pub user_question: String,
    pub prompts: Vec<PromptRecord>,
    pub llm_outputs: Vec<Value>,
    pub search_evidence: Option<crate::SearchEvidenceBundle>,
    pub market_candidates: Vec<crate::MarketCandidate>,
    pub selected_market: Option<crate::MarketCandidate>,
    pub trade_decision: crate::TradeDecision,
    pub account_snapshot: Option<crate::AccountSnapshot>,
    pub portfolio_snapshot: crate::PortfolioSnapshot,
    pub risk_result: crate::RiskResult,
    pub order_request: Option<crate::OrderRequest>,
    pub order_response: Option<crate::OrderResponse>,
    #[serde(default)]
    pub cleanup_request: Option<crate::PositionCleanupRequest>,
    #[serde(default)]
    pub cleanup_response: Option<crate::PositionCleanupResponse>,
    pub final_status: crate::RunStatus,
}
