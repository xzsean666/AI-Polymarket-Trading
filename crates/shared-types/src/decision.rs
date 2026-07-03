use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TradeAction {
    BuyYes,
    BuyNo,
    SellYes,
    SellNo,
    #[default]
    NoTrade,
    NeedsReview,
}

impl TradeAction {
    pub fn is_buy(&self) -> bool {
        matches!(self, Self::BuyYes | Self::BuyNo)
    }

    pub fn is_sell(&self) -> bool {
        matches!(self, Self::SellYes | Self::SellNo)
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct EvidenceItem {
    pub source: String,
    pub title: String,
    pub url: String,
    pub summary: String,
}

impl<'de> Deserialize<'de> for EvidenceItem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum EvidenceItemInput {
            Object {
                #[serde(default)]
                source: Option<String>,
                #[serde(default)]
                title: Option<String>,
                #[serde(default)]
                url: Option<String>,
                #[serde(default)]
                summary: Option<String>,
                #[serde(default)]
                content: Option<String>,
            },
            Text(String),
        }

        match EvidenceItemInput::deserialize(deserializer)? {
            EvidenceItemInput::Object {
                source,
                title,
                url,
                summary,
                content,
            } => Ok(Self {
                source: source.unwrap_or_else(|| "llm".to_string()),
                title: title.unwrap_or_default(),
                url: url.unwrap_or_default(),
                summary: summary.or(content).unwrap_or_default(),
            }),
            EvidenceItemInput::Text(summary) => Ok(Self {
                source: "llm".to_string(),
                title: String::new(),
                url: String::new(),
                summary,
            }),
        }
    }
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
