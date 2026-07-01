use shared_types::{
    ExecutionMode, MarketCandidate, PortfolioSnapshot, RiskLimits, RiskResult, TradeAction,
    TradeDecision, TradeSide,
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
        self.evaluate_with_portfolio(
            decision,
            selected_market,
            order_amount,
            execution_mode,
            &PortfolioSnapshot::default(),
        )
    }

    pub fn evaluate_with_portfolio(
        &self,
        decision: &TradeDecision,
        selected_market: Option<&MarketCandidate>,
        order_amount: Option<f64>,
        execution_mode: &ExecutionMode,
        portfolio: &PortfolioSnapshot,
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

        if portfolio.daily_loss() >= self.limits.max_daily_loss {
            return RiskResult::rejected(
                "daily_loss_limit_reached",
                "daily realized loss is at or above the configured limit",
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

        if !portfolio.has_open_position_in_market(&market.market_id)
            && portfolio.open_market_count() >= self.limits.max_open_markets
        {
            return RiskResult::rejected(
                "max_open_markets_reached",
                "portfolio already has the configured maximum number of open markets; new market entries are disabled",
                self.limits.clone(),
            );
        }

        let Some(side) = side_for_action(&decision.action) else {
            return RiskResult::rejected(
                "decision_not_executable",
                "decision action cannot be converted into an order side",
                self.limits.clone(),
            );
        };

        if portfolio
            .position_for_opposite_side(&market.market_id, &side)
            .is_some()
        {
            return RiskResult::rejected(
                "opposing_position_exists",
                "opposing YES/NO position already exists for this market; bidirectional holding is not allowed",
                self.limits.clone(),
            );
        }

        if let Some(existing_position) = portfolio.position_for_side(&market.market_id, &side) {
            if existing_position.unrealized_pnl <= -self.limits.max_unrealized_loss_per_market {
                return RiskResult::rejected(
                    "stop_loss_required",
                    "existing same-side position has reached the configured market stop-loss amount",
                    self.limits.clone(),
                );
            }

            if existing_position.unrealized_loss_fraction() >= self.limits.stop_loss_fraction {
                return RiskResult::rejected(
                    "stop_loss_required",
                    "existing same-side position has reached the configured stop-loss fraction",
                    self.limits.clone(),
                );
            }

            if existing_position.is_losing() && !self.limits.allow_averaging_down {
                return RiskResult::rejected(
                    "position_currently_losing",
                    "existing same-side position is losing; averaging down is disabled",
                    self.limits.clone(),
                );
            }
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

        if portfolio.market_exposure(&market.market_id) + amount > self.limits.max_market_exposure {
            return RiskResult::rejected(
                "market_exposure_limit",
                "order would exceed configured per-market exposure limit",
                self.limits.clone(),
            );
        }

        if portfolio.effective_total_exposure() + amount > self.limits.max_total_exposure {
            return RiskResult::rejected(
                "total_exposure_limit",
                "order would exceed configured total exposure limit",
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

fn side_for_action(action: &TradeAction) -> Option<TradeSide> {
    match action {
        TradeAction::BuyYes => Some(TradeSide::Yes),
        TradeAction::BuyNo => Some(TradeSide::No),
        TradeAction::NoTrade | TradeAction::NeedsReview => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use shared_types::{MarketCandidate, PositionSnapshot, TradeAction, TradeDecision};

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

    fn buy_yes_decision() -> TradeDecision {
        TradeDecision {
            action: TradeAction::BuyYes,
            probability: 0.7,
            market_probability: Some(0.4),
            edge: Some(0.3),
            confidence: 0.9,
            reasoning: "test".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        }
    }

    fn position(side: TradeSide, unrealized_pnl: f64) -> PositionSnapshot {
        position_for_market("1", side, unrealized_pnl)
    }

    fn position_for_market(
        market_id: &str,
        side: TradeSide,
        unrealized_pnl: f64,
    ) -> PositionSnapshot {
        PositionSnapshot {
            market_id: market_id.to_string(),
            token_id: match side {
                TradeSide::Yes => "yes".to_string(),
                TradeSide::No => "no".to_string(),
            },
            side,
            size: 20.0,
            average_price: 0.5,
            current_price: 0.4,
            realized_pnl: 0.0,
            unrealized_pnl,
        }
    }

    #[test]
    fn live_trading_requires_explicit_enablement() {
        let engine = RiskEngine::new(RiskLimits::default());
        let decision = buy_yes_decision();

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

    #[test]
    fn opposing_position_rejects_bidirectional_holding() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position(TradeSide::No, 0.0)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "opposing_position_exists");
    }

    #[test]
    fn same_side_stop_loss_rejects_more_risk() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position(TradeSide::Yes, -12.0)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "stop_loss_required");
    }

    #[test]
    fn same_side_losing_position_rejects_averaging_down() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position(TradeSide::Yes, -1.0)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "position_currently_losing");
    }

    #[test]
    fn daily_loss_limit_rejects_new_orders() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: Vec::new(),
            total_exposure: 0.0,
            daily_realized_pnl: -20.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "daily_loss_limit_reached");
    }

    #[test]
    fn market_exposure_limit_rejects_more_size() {
        let limits = RiskLimits {
            max_market_exposure: 10.0,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: vec![position(TradeSide::Yes, 0.0)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "market_exposure_limit");
    }

    #[test]
    fn new_market_rejects_when_max_open_markets_reached() {
        let limits = RiskLimits {
            max_open_markets: 2,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: vec![
                position_for_market("2", TradeSide::Yes, 1.0),
                position_for_market("3", TradeSide::Yes, 1.0),
            ],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "max_open_markets_reached");
    }

    #[test]
    fn existing_market_is_allowed_when_open_market_limit_is_reached() {
        let limits = RiskLimits {
            max_open_markets: 1,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market("1", TradeSide::Yes, 1.0)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "risk_checks_passed");
    }

    #[test]
    fn total_exposure_limit_uses_reported_or_position_exposure_whichever_is_larger() {
        let limits = RiskLimits {
            max_total_exposure: 9.0,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: vec![position(TradeSide::Yes, 0.0)],
            total_exposure: 1.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "total_exposure_limit");
    }
}
