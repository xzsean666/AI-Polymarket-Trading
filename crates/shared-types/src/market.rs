use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct MarketCandidate {
    pub market_id: String,
    pub condition_id: Option<String>,
    pub question: String,
    pub slug: Option<String>,
    pub yes_token_id: Option<String>,
    pub no_token_id: Option<String>,
    pub yes_price: Option<f64>,
    pub no_price: Option<f64>,
    pub liquidity: Option<f64>,
    pub active: bool,
    pub closed: bool,
    pub accepting_orders: Option<bool>,
    pub price_updated_at: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub match_score: f64,
    pub rationale: String,
    pub raw_market: Value,
}

impl MarketCandidate {
    pub fn market_probability(&self, action: &crate::TradeAction) -> Option<f64> {
        match action {
            crate::TradeAction::BuyYes | crate::TradeAction::SellYes => self.yes_price,
            crate::TradeAction::BuyNo | crate::TradeAction::SellNo => self.no_price,
            crate::TradeAction::NoTrade | crate::TradeAction::NeedsReview => self.yes_price,
        }
    }

    pub fn has_required_token_ids(&self) -> bool {
        self.yes_token_id.is_some() && self.no_token_id.is_some()
    }
}
