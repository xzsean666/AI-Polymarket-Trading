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

/// Deserialize an `f64` that the model occasionally emits as JSON `null` (or
/// omits). A null probability/confidence means the model did not commit to a
/// number; mapping it to 0.0 yields a safe `no_trade` at the risk gate instead
/// of failing the whole LLM backend on a parse error and forcing a failover.
fn f64_null_as_zero<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<f64>::deserialize(deserializer)?.unwrap_or(0.0))
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct TradeDecision {
    #[serde(default)]
    pub action: TradeAction,
    #[serde(default, deserialize_with = "f64_null_as_zero")]
    pub probability: f64,
    pub market_probability: Option<f64>,
    pub edge: Option<f64>,
    #[serde(default, deserialize_with = "f64_null_as_zero")]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_decision_with_null_numeric_fields() {
        // The OpenAI-protocol model occasionally emits null for probability or
        // confidence; that must not fail deserialization (it previously forced a
        // backend failover). Null maps to 0.0 -> safe no_trade.
        let json = r#"{
            "action": "no_trade",
            "probability": null,
            "market_probability": null,
            "edge": null,
            "confidence": null,
            "reasoning": "model returned nulls",
            "supporting_evidence": [],
            "opposing_evidence": []
        }"#;
        let decision: TradeDecision = serde_json::from_str(json).expect("null numerics parse");
        assert_eq!(decision.probability, 0.0);
        assert_eq!(decision.confidence, 0.0);
        assert_eq!(decision.action, TradeAction::NoTrade);
    }

    #[test]
    fn parses_decision_with_normal_numeric_fields() {
        let json = r#"{
            "action": "buy_yes",
            "probability": 0.72,
            "market_probability": 0.6,
            "edge": 0.12,
            "confidence": 0.85,
            "reasoning": "ok",
            "supporting_evidence": [],
            "opposing_evidence": []
        }"#;
        let decision: TradeDecision = serde_json::from_str(json).expect("normal parse");
        assert_eq!(decision.probability, 0.72);
        assert_eq!(decision.confidence, 0.85);
        assert_eq!(decision.edge, Some(0.12));
    }
}
