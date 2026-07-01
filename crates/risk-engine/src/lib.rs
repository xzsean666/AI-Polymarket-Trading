use shared_types::{
    ExecutionMode, MarketCandidate, RiskLimits, RiskResult, TradeAction, TradeDecision,
};

#[derive(Clone, Debug)]
pub struct RiskEngine {
    limits: RiskLimits,
}

impl RiskEngine {
    pub fn new(limits: RiskLimits) -> Self {
        Self { limits }
    }

    pub fn evaluate(
        &self,
        decision: &TradeDecision,
        selected_market: Option<&MarketCandidate>,
        order_amount: Option<f64>,
        execution_mode: &ExecutionMode,
    ) -> RiskResult {
        if matches!(
            decision.action,
            TradeAction::NoTrade | TradeAction::NeedsReview
        ) {
            return RiskResult::rejected(
                "decision_not_executable",
                "decision is no_trade or needs_review, so no order may be created",
                self.limits.clone(),
            );
        }

        if matches!(execution_mode, ExecutionMode::LiveTrade) && !self.limits.allow_live_trading {
            return RiskResult::rejected(
                "live_trading_disabled",
                "live trading is disabled in risk configuration",
                self.limits.clone(),
            );
        }

        let Some(market) = selected_market else {
            return RiskResult::rejected(
                "missing_market",
                "no selected market candidate",
                self.limits.clone(),
            );
        };

        if !market.active || market.closed {
            return RiskResult::rejected(
                "market_not_active",
                "selected market is inactive or closed",
                self.limits.clone(),
            );
        }

        if market.accepting_orders == Some(false) {
            return RiskResult::rejected(
                "market_not_accepting_orders",
                "selected market is not accepting orders",
                self.limits.clone(),
            );
        }

        if !market.has_required_token_ids() {
            return RiskResult::rejected(
                "missing_token_ids",
                "selected market does not expose both YES and NO token IDs",
                self.limits.clone(),
            );
        }

        if market.liquidity.unwrap_or_default() < self.limits.min_liquidity {
            return RiskResult::rejected(
                "insufficient_liquidity",
                "selected market liquidity is below configured minimum",
                self.limits.clone(),
            );
        }

        if decision.confidence < self.limits.min_confidence {
            return RiskResult::rejected(
                "confidence_too_low",
                "decision confidence is below configured minimum",
                self.limits.clone(),
            );
        }

        let Some(edge) = decision.edge else {
            return RiskResult::rejected(
                "missing_edge",
                "decision does not include a probability edge",
                self.limits.clone(),
            );
        };

        if edge.abs() < self.limits.min_probability_edge {
            return RiskResult::rejected(
                "edge_too_small",
                "probability edge is below configured minimum",
                self.limits.clone(),
            );
        }

        let amount = order_amount.unwrap_or(self.limits.max_single_order_amount);
        if amount <= 0.0 || amount > self.limits.max_single_order_amount {
            return RiskResult::rejected(
                "single_order_limit",
                "order amount is not positive or exceeds maximum single-order amount",
                self.limits.clone(),
            );
        }

        RiskResult::allowed(
            "risk_checks_passed",
            "decision passed configured risk checks",
            self.limits.clone(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use shared_types::{MarketCandidate, TradeAction, TradeDecision};

    fn active_market() -> MarketCandidate {
        MarketCandidate {
            market_id: "1".to_string(),
            condition_id: Some("0xabc".to_string()),
            question: "Will X happen?".to_string(),
            slug: None,
            yes_token_id: Some("yes".to_string()),
            no_token_id: Some("no".to_string()),
            yes_price: Some(0.4),
            no_price: Some(0.6),
            liquidity: Some(1000.0),
            active: true,
            closed: false,
            accepting_orders: Some(true),
            end_date: None,
            match_score: 1.0,
            rationale: "test".to_string(),
            raw_market: json!({}),
        }
    }

    #[test]
    fn live_trading_requires_explicit_enablement() {
        let engine = RiskEngine::new(RiskLimits::default());
        let decision = TradeDecision {
            action: TradeAction::BuyYes,
            probability: 0.7,
            market_probability: Some(0.4),
            edge: Some(0.3),
            confidence: 0.9,
            reasoning: "test".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };

        let result = engine.evaluate(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::LiveTrade,
        );

        assert_eq!(result.reason_code, "live_trading_disabled");
    }

    #[test]
    fn low_confidence_rejects_order() {
        let engine = RiskEngine::new(RiskLimits::default());
        let decision = TradeDecision {
            action: TradeAction::BuyYes,
            probability: 0.7,
            market_probability: Some(0.4),
            edge: Some(0.3),
            confidence: 0.1,
            reasoning: "test".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };

        let result = engine.evaluate(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "confidence_too_low");
    }
}
