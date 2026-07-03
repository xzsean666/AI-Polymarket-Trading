use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TradeSide {
    Yes,
    No,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrderType {
    Market,
    Limit,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrderDirection {
    #[default]
    Buy,
    Sell,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct OrderRequest {
    pub market_id: String,
    pub token_id: String,
    #[serde(default)]
    pub direction: OrderDirection,
    pub side: TradeSide,
    pub order_type: OrderType,
    pub price: f64,
    pub amount: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    DryRun,
    Accepted,
    Rejected,
    Failed,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct OrderResponse {
    pub status: OrderStatus,
    pub exchange_order_id: Option<String>,
    pub message: String,
    pub submitted_at: DateTime<Utc>,
}
