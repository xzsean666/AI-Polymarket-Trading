use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TradeAction {
    BuyYes,
    BuyNo,
    #[default]
    NoTrade,
    NeedsReview,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct EvidenceItem {
    pub source: String,
    pub title: String,
    pub url: String,
    pub summary: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct TradeDecision {
    pub action: TradeAction,
    pub probability: f64,
    pub market_probability: Option<f64>,
    pub edge: Option<f64>,
    pub confidence: f64,
    pub reasoning: String,
    pub supporting_evidence: Vec<EvidenceItem>,
    pub opposing_evidence: Vec<EvidenceItem>,
}

impl TradeDecision {
    pub fn conservative_no_trade(reasoning: impl Into<String>) -> Self {
        Self {
            action: TradeAction::NoTrade,
            probability: 0.5,
            market_probability: None,
            edge: None,
            confidence: 0.0,
            reasoning: reasoning.into(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        }
    }
}
