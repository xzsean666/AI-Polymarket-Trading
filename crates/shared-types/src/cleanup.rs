use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CleanupAction {
    None,
    Redeem,
    Merge,
    RedeemNegRisk,
    WaitForResolution,
    ManualReview,
}

impl CleanupAction {
    pub fn is_executable(&self) -> bool {
        matches!(self, Self::Redeem | Self::Merge | Self::RedeemNegRisk)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CleanupStatus {
    NotRequired,
    Pending,
    DryRun,
    Completed,
    Rejected,
    Failed,
    ManualReview,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PositionCleanupRequest {
    pub action: CleanupAction,
    pub market_key: String,
    pub condition_id: Option<String>,
    pub token_ids: Vec<String>,
    pub proxy_wallet: Option<String>,
    pub size: f64,
    pub merge_amount: Option<f64>,
    pub yes_size: f64,
    pub no_size: f64,
    pub expected_usdc: Option<f64>,
    pub redeemable: bool,
    pub mergeable: bool,
    pub negative_risk: bool,
    pub closed_or_expired: bool,
    pub reason: String,
}

impl PositionCleanupRequest {
    pub fn not_required(market_key: impl Into<String>) -> Self {
        Self {
            action: CleanupAction::None,
            market_key: market_key.into(),
            condition_id: None,
            token_ids: Vec::new(),
            proxy_wallet: None,
            size: 0.0,
            merge_amount: None,
            yes_size: 0.0,
            no_size: 0.0,
            expected_usdc: None,
            redeemable: false,
            mergeable: false,
            negative_risk: false,
            closed_or_expired: false,
            reason: "position does not require cleanup".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PositionCleanupResponse {
    pub action: CleanupAction,
    pub status: CleanupStatus,
    pub market_key: String,
    pub condition_id: Option<String>,
    pub transaction_hash: Option<String>,
    pub block_number: Option<u64>,
    pub message: String,
    pub submitted_at: DateTime<Utc>,
}

impl PositionCleanupResponse {
    pub fn new(
        request: &PositionCleanupRequest,
        status: CleanupStatus,
        message: impl Into<String>,
    ) -> Self {
        Self {
            action: request.action.clone(),
            status,
            market_key: request.market_key.clone(),
            condition_id: request.condition_id.clone(),
            transaction_hash: None,
            block_number: None,
            message: message.into(),
            submitted_at: Utc::now(),
        }
    }

    pub fn with_transaction(mut self, transaction_hash: String, block_number: u64) -> Self {
        self.transaction_hash = Some(transaction_hash);
        self.block_number = Some(block_number);
        self
    }
}
