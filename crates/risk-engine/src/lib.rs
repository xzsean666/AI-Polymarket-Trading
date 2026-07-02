use chrono::{Duration, Utc};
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
        if !risk_limits_are_valid(&self.limits) {
            return self.rejected(
                "invalid_risk_limits",
                "risk limits contain non-finite or out-of-range numeric values",
            );
        }

        if !portfolio_numbers_are_finite(portfolio) {
            return self.rejected(
                "invalid_portfolio_snapshot",
                "portfolio snapshot contains non-finite numeric values",
            );
        }

        tracing::debug!(
            action = ?decision.action,
            confidence = decision.confidence,
            edge = ?decision.edge,
            selected_market_id = selected_market.map(|market| market.market_id.as_str()).unwrap_or("none"),
            selected_condition_id = selected_market.and_then(|market| market.condition_id.as_deref()).unwrap_or("none"),
            requested_order_amount = ?order_amount,
            execution_mode = ?execution_mode,
            daily_loss = portfolio.daily_loss(),
            effective_total_exposure = portfolio.effective_total_exposure(),
            open_market_count = portfolio.open_market_count(),
            position_count = portfolio.positions.len(),
            "risk evaluation started"
        );

        if portfolio.daily_loss() >= self.limits.max_daily_loss {
            return self.rejected(
                "daily_loss_limit_reached",
                "daily realized loss is at or above the configured limit",
            );
        }

        if matches!(execution_mode, ExecutionMode::LiveTrade) && !self.limits.allow_live_trading {
            return self.rejected(
                "live_trading_disabled",
                "live trading is disabled in risk configuration",
            );
        }

        let Some(market) = selected_market else {
            if matches!(
                decision.action,
                TradeAction::NoTrade | TradeAction::NeedsReview
            ) {
                return self.rejected(
                    "decision_not_executable",
                    "decision is no_trade or needs_review, so no order may be created",
                );
            }
            return self.rejected("missing_market", "no selected market candidate");
        };

        let market_ids = market_identity_keys(market);

        if matches!(
            decision.action,
            TradeAction::NoTrade | TradeAction::NeedsReview
        ) && !portfolio_has_open_position_in_any(portfolio, &market_ids)
        {
            return self.rejected(
                "decision_not_executable",
                "decision is no_trade or needs_review, so no order may be created",
            );
        }

        if !market.active || market.closed {
            return self.rejected("market_not_active", "selected market is inactive or closed");
        }

        if market.accepting_orders == Some(false) {
            return self.rejected(
                "market_not_accepting_orders",
                "selected market is not accepting orders",
            );
        }

        if !market.has_required_token_ids() {
            return self.rejected(
                "missing_token_ids",
                "selected market does not expose both YES and NO token IDs",
            );
        }

        let Some(price_updated_at) = market.price_updated_at else {
            return self.rejected(
                "missing_price_timestamp",
                "selected market price does not include a freshness timestamp",
            );
        };

        let price_age = Utc::now() - price_updated_at;
        if price_age > Duration::seconds(self.limits.max_price_staleness_seconds as i64) {
            return self.rejected(
                "price_stale",
                "selected market price is older than the configured staleness limit",
            );
        }

        if !portfolio.has_open_position_in_market(&market.market_id)
            && !portfolio_has_open_position_in_any(portfolio, &market_ids)
            && portfolio.open_market_count() >= self.limits.max_open_markets
        {
            return self.rejected(
                "max_open_markets_reached",
                "portfolio already has the configured maximum number of open markets; new market entries are disabled",
            );
        }

        if !decision.probability.is_finite() || !(0.0..=1.0).contains(&decision.probability) {
            return self.rejected(
                "invalid_probability",
                "decision probability is non-finite or outside the probability range",
            );
        }

        if let Some(reason) = held_side_probability_stop_reason(
            portfolio,
            &market_ids,
            decision.probability,
            decision.confidence,
            &self.limits,
        ) {
            return self.rejected("position_probability_stop_loss", reason);
        }

        if matches!(
            decision.action,
            TradeAction::NoTrade | TradeAction::NeedsReview
        ) {
            return self.rejected(
                "decision_not_executable",
                "decision is no_trade or needs_review, so no order may be created",
            );
        }

        let Some(side) = side_for_action(&decision.action) else {
            return self.rejected(
                "decision_not_executable",
                "decision action cannot be converted into an order side",
            );
        };

        if position_for_opposite_side_in_any(portfolio, &market_ids, &side).is_some() {
            return self.rejected(
                "opposing_position_exists",
                "opposing YES/NO position already exists for this market; bidirectional holding is not allowed",
            );
        }

        if let Some(existing_position) = position_for_side_in_any(portfolio, &market_ids, &side) {
            if existing_position.unrealized_pnl <= -self.limits.max_unrealized_loss_per_market {
                return self.rejected(
                    "stop_loss_required",
                    "existing same-side position has reached the configured market stop-loss amount",
                );
            }

            if existing_position.unrealized_loss_fraction() >= self.limits.stop_loss_fraction {
                return self.rejected(
                    "stop_loss_required",
                    "existing same-side position has reached the configured stop-loss fraction",
                );
            }

            if existing_position.is_losing() && !self.limits.allow_averaging_down {
                return self.rejected(
                    "position_currently_losing",
                    "existing same-side position is losing; averaging down is disabled",
                );
            }
        }

        let liquidity = market.liquidity.unwrap_or_default();
        if !liquidity.is_finite() || liquidity < self.limits.min_liquidity {
            return self.rejected(
                "insufficient_liquidity",
                "selected market liquidity is missing, non-finite, or below configured minimum",
            );
        }

        let Some(side_price) = market.market_probability(&decision.action) else {
            return self.rejected(
                "missing_market_price",
                "selected market does not include a price for the requested side",
            );
        };

        if !side_price.is_finite() || !(0.0..=1.0).contains(&side_price) {
            return self.rejected(
                "invalid_market_price",
                "selected market price is non-finite or outside the probability range",
            );
        }

        if !decision.confidence.is_finite() || decision.confidence < self.limits.min_confidence {
            return self.rejected(
                "confidence_too_low",
                "decision confidence is non-finite or below configured minimum",
            );
        }

        let Some(edge) = decision.edge else {
            return self.rejected(
                "missing_edge",
                "decision does not include a probability edge",
            );
        };

        if !edge.is_finite() {
            return self.rejected("invalid_edge", "decision edge is non-finite");
        }

        if edge < self.limits.min_probability_edge {
            return self.rejected(
                "edge_too_small",
                "probability edge is not positive enough for the selected side",
            );
        }

        let amount = order_amount.unwrap_or(self.limits.max_single_order_amount);
        let market_exposure = market_exposure_in_any(portfolio, &market_ids);
        let total_exposure = portfolio.effective_total_exposure();
        tracing::debug!(
            amount = amount,
            max_single_order_amount = self.limits.max_single_order_amount,
            market_exposure_after = market_exposure + amount,
            max_market_exposure = self.limits.max_market_exposure,
            total_exposure_after = total_exposure + amount,
            max_total_exposure = self.limits.max_total_exposure,
            "risk exposure checks"
        );
        if !amount.is_finite() || amount <= 0.0 || amount > self.limits.max_single_order_amount {
            return self.rejected(
                "single_order_limit",
                "order amount is non-finite, not positive, or exceeds maximum single-order amount",
            );
        }

        if market_exposure + amount > self.limits.max_market_exposure {
            return self.rejected(
                "market_exposure_limit",
                "order would exceed configured per-market exposure limit",
            );
        }

        if total_exposure + amount > self.limits.max_total_exposure {
            return self.rejected(
                "total_exposure_limit",
                "order would exceed configured total exposure limit",
            );
        }

        tracing::debug!(
            reason_code = "risk_checks_passed",
            "risk evaluation allowed order"
        );
        RiskResult::allowed(
            "risk_checks_passed",
            "decision passed configured risk checks",
            self.limits.clone(),
        )
    }

    fn rejected(
        &self,
        reason_code: impl Into<String>,
        explanation: impl Into<String>,
    ) -> RiskResult {
        let reason_code = reason_code.into();
        let explanation = explanation.into();
        tracing::debug!(
            reason_code = %reason_code,
            explanation = %explanation,
            "risk rule rejected order"
        );
        RiskResult::rejected(reason_code, explanation, self.limits.clone())
    }
}

fn side_for_action(action: &TradeAction) -> Option<TradeSide> {
    match action {
        TradeAction::BuyYes => Some(TradeSide::Yes),
        TradeAction::BuyNo => Some(TradeSide::No),
        TradeAction::NoTrade | TradeAction::NeedsReview => None,
    }
}

fn market_identity_keys(market: &MarketCandidate) -> Vec<&str> {
    let mut keys = Vec::new();
    if !market.market_id.trim().is_empty() {
        keys.push(market.market_id.as_str());
    }
    if let Some(condition_id) = market.condition_id.as_deref() {
        if !condition_id.trim().is_empty() && !keys.contains(&condition_id) {
            keys.push(condition_id);
        }
    }
    keys
}

fn position_matches_any_market_id(
    position: &shared_types::PositionSnapshot,
    market_ids: &[&str],
) -> bool {
    position.is_open()
        && market_ids
            .iter()
            .any(|market_id| position.market_id == *market_id)
}

fn portfolio_has_open_position_in_any(portfolio: &PortfolioSnapshot, market_ids: &[&str]) -> bool {
    portfolio
        .positions
        .iter()
        .any(|position| position_matches_any_market_id(position, market_ids))
}

fn position_for_side_in_any<'a>(
    portfolio: &'a PortfolioSnapshot,
    market_ids: &[&str],
    side: &TradeSide,
) -> Option<&'a shared_types::PositionSnapshot> {
    portfolio.positions.iter().find(|position| {
        position_matches_any_market_id(position, market_ids) && &position.side == side
    })
}

fn position_for_opposite_side_in_any<'a>(
    portfolio: &'a PortfolioSnapshot,
    market_ids: &[&str],
    side: &TradeSide,
) -> Option<&'a shared_types::PositionSnapshot> {
    portfolio.positions.iter().find(|position| {
        position_matches_any_market_id(position, market_ids) && position.side != *side
    })
}

fn market_exposure_in_any(portfolio: &PortfolioSnapshot, market_ids: &[&str]) -> f64 {
    portfolio
        .positions
        .iter()
        .filter(|position| position_matches_any_market_id(position, market_ids))
        .map(shared_types::PositionSnapshot::exposure)
        .sum()
}

fn held_side_probability_stop_reason(
    portfolio: &PortfolioSnapshot,
    market_ids: &[&str],
    yes_probability: f64,
    confidence: f64,
    limits: &RiskLimits,
) -> Option<String> {
    if !confidence.is_finite() || confidence < limits.min_confidence {
        return None;
    }

    for position in portfolio
        .positions
        .iter()
        .filter(|position| position_matches_any_market_id(position, market_ids))
    {
        let held_side_probability = match position.side {
            TradeSide::Yes => yes_probability,
            TradeSide::No => 1.0 - yes_probability,
        };
        if held_side_probability < limits.min_held_side_probability {
            return Some(format!(
                "existing held side probability {:.4} is below the configured floor {:.4}",
                held_side_probability, limits.min_held_side_probability
            ));
        }

        let min_probability_at_cost =
            (position.average_price + limits.min_held_position_edge).min(1.0);
        if held_side_probability < min_probability_at_cost {
            return Some(format!(
                "existing held side probability {:.4} is below average entry price {:.4} plus required held-position edge {:.4}",
                held_side_probability, position.average_price, limits.min_held_position_edge
            ));
        }

        if let Some(entry_held_side_probability) = position.entry_held_side_probability {
            let deterioration = entry_held_side_probability - held_side_probability;
            if deterioration > limits.max_probability_deterioration {
                return Some(format!(
                    "existing held side probability deteriorated from {:.4} to {:.4}, exceeding the configured deterioration limit {:.4}",
                    entry_held_side_probability,
                    held_side_probability,
                    limits.max_probability_deterioration
                ));
            }
        }
    }

    None
}

fn risk_limits_are_valid(limits: &RiskLimits) -> bool {
    let finite = [
        limits.max_single_order_amount,
        limits.max_market_exposure,
        limits.max_total_exposure,
        limits.max_daily_loss,
        limits.max_unrealized_loss_per_market,
        limits.stop_loss_fraction,
        limits.min_confidence,
        limits.min_probability_edge,
        limits.min_held_side_probability,
        limits.min_held_position_edge,
        limits.max_probability_deterioration,
        limits.min_liquidity,
    ]
    .into_iter()
    .all(f64::is_finite);

    finite
        && limits.max_single_order_amount > 0.0
        && limits.max_market_exposure >= 0.0
        && limits.max_total_exposure >= 0.0
        && limits.max_daily_loss >= 0.0
        && limits.max_unrealized_loss_per_market >= 0.0
        && valid_probability(limits.stop_loss_fraction)
        && valid_probability(limits.min_confidence)
        && limits.min_probability_edge >= 0.0
        && valid_probability(limits.min_held_side_probability)
        && valid_probability(limits.min_held_position_edge)
        && valid_probability(limits.max_probability_deterioration)
        && limits.min_liquidity >= 0.0
}

fn valid_probability(value: f64) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

fn valid_optional_probability(value: Option<f64>) -> bool {
    value.is_none_or(valid_probability)
}

fn valid_optional_finite(value: Option<f64>) -> bool {
    value.is_none_or(f64::is_finite)
}

fn position_numbers_are_valid(position: &shared_types::PositionSnapshot) -> bool {
    position.size.is_finite()
        && valid_probability(position.average_price)
        && valid_probability(position.current_price)
        && position.realized_pnl.is_finite()
        && position.unrealized_pnl.is_finite()
        && valid_optional_probability(position.entry_held_side_probability)
        && valid_optional_finite(position.entry_edge)
}

fn portfolio_numbers_are_finite(portfolio: &PortfolioSnapshot) -> bool {
    portfolio.total_exposure.is_finite()
        && portfolio.daily_realized_pnl.is_finite()
        && portfolio.positions.iter().all(position_numbers_are_valid)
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
            price_updated_at: Some(Utc::now()),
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
        position_for_market_with_average_price(market_id, side, 0.5, unrealized_pnl)
    }

    fn position_for_market_with_average_price(
        market_id: &str,
        side: TradeSide,
        average_price: f64,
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
            average_price,
            current_price: 0.4,
            realized_pnl: 0.0,
            unrealized_pnl,
            entry_held_side_probability: None,
            entry_edge: None,
            entry_decision_run_id: None,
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
        let decision = TradeDecision {
            probability: 0.30,
            edge: Some(0.20),
            ..buy_yes_decision()
        };
        let portfolio = PortfolioSnapshot {
            positions: vec![position(TradeSide::No, 0.0)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "opposing_position_exists");
    }

    #[test]
    fn opposing_position_matches_by_condition_id() {
        let engine = RiskEngine::new(RiskLimits::default());
        let decision = TradeDecision {
            probability: 0.30,
            edge: Some(0.20),
            ..buy_yes_decision()
        };
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market("0xabc", TradeSide::No, 0.0)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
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
    fn existing_market_limit_matches_by_condition_id() {
        let limits = RiskLimits {
            max_open_markets: 1,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market("0xabc", TradeSide::Yes, 1.0)],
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

    #[test]
    fn stale_market_price_rejects_executable_order() {
        let engine = RiskEngine::new(RiskLimits::default());
        let stale_market = MarketCandidate {
            price_updated_at: Some(Utc::now() - Duration::seconds(120)),
            ..active_market()
        };

        let result = engine.evaluate(
            &buy_yes_decision(),
            Some(&stale_market),
            Some(5.0),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "price_stale");
    }

    #[test]
    fn negative_edge_rejects_even_when_absolute_value_is_large() {
        let engine = RiskEngine::new(RiskLimits::default());
        let decision = TradeDecision {
            edge: Some(-0.30),
            ..buy_yes_decision()
        };

        let result = engine.evaluate(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "edge_too_small");
    }

    #[test]
    fn held_yes_low_estimated_probability_triggers_stop_loss_signal() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market("0xabc", TradeSide::Yes, 0.2)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::NoTrade,
            probability: 0.40,
            confidence: 0.9,
            edge: Some(0.0),
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "position_probability_stop_loss");
    }

    #[test]
    fn held_no_low_estimated_probability_triggers_stop_loss_signal() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market("0xabc", TradeSide::No, 0.2)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::NoTrade,
            probability: 0.60,
            confidence: 0.9,
            edge: Some(0.0),
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "position_probability_stop_loss");
    }

    #[test]
    fn held_side_probability_stop_loss_requires_confident_estimate() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market("0xabc", TradeSide::Yes, 0.2)],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::NoTrade,
            probability: 0.40,
            confidence: 0.2,
            edge: Some(0.0),
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "decision_not_executable");
    }

    #[test]
    fn held_yes_probability_below_cost_edge_triggers_stop_loss_signal() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market_with_average_price(
                "0xabc",
                TradeSide::Yes,
                0.60,
                0.2,
            )],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::NoTrade,
            probability: 0.55,
            confidence: 0.9,
            edge: Some(0.0),
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "position_probability_stop_loss");
    }

    #[test]
    fn held_yes_probability_above_cost_edge_does_not_stop_position() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market_with_average_price(
                "0xabc",
                TradeSide::Yes,
                0.60,
                0.2,
            )],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::BuyYes,
            probability: 0.64,
            edge: Some(0.24),
            confidence: 0.9,
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "risk_checks_passed");
    }

    #[test]
    fn entry_thesis_deterioration_triggers_stop_loss_signal() {
        let engine = RiskEngine::new(RiskLimits::default());
        let mut position =
            position_for_market_with_average_price("0xabc", TradeSide::Yes, 0.40, 0.2);
        position.entry_held_side_probability = Some(0.70);
        let portfolio = PortfolioSnapshot {
            positions: vec![position],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::NoTrade,
            probability: 0.61,
            confidence: 0.9,
            edge: Some(0.0),
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "position_probability_stop_loss");
    }

    #[test]
    fn held_no_probability_below_cost_edge_triggers_stop_loss_signal() {
        let limits = RiskLimits {
            min_held_side_probability: 0.30,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market_with_average_price(
                "0xabc",
                TradeSide::No,
                0.40,
                0.2,
            )],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::NoTrade,
            probability: 0.65,
            confidence: 0.9,
            edge: Some(0.0),
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "position_probability_stop_loss");
    }

    #[test]
    fn cost_edge_stop_loss_requires_confident_estimate() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market_with_average_price(
                "0xabc",
                TradeSide::Yes,
                0.60,
                0.2,
            )],
            total_exposure: 0.0,
            daily_realized_pnl: 0.0,
            updated_at: None,
        };
        let decision = TradeDecision {
            action: TradeAction::NoTrade,
            probability: 0.55,
            confidence: 0.2,
            edge: Some(0.0),
            ..buy_yes_decision()
        };

        let result = engine.evaluate_with_portfolio(
            &decision,
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &portfolio,
        );

        assert_eq!(result.reason_code, "decision_not_executable");
    }

    #[test]
    fn non_finite_order_amount_rejects() {
        let engine = RiskEngine::new(RiskLimits::default());

        let result = engine.evaluate(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(f64::NAN),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "single_order_limit");
    }

    #[test]
    fn non_finite_decision_values_reject() {
        let engine = RiskEngine::new(RiskLimits::default());
        let decision = TradeDecision {
            confidence: f64::NAN,
            ..buy_yes_decision()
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
    fn non_finite_market_liquidity_rejects() {
        let engine = RiskEngine::new(RiskLimits::default());
        let market = MarketCandidate {
            liquidity: Some(f64::NAN),
            ..active_market()
        };

        let result = engine.evaluate(
            &buy_yes_decision(),
            Some(&market),
            Some(5.0),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "insufficient_liquidity");
    }

    #[test]
    fn non_finite_portfolio_snapshot_rejects() {
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: Vec::new(),
            total_exposure: f64::NAN,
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

        assert_eq!(result.reason_code, "invalid_portfolio_snapshot");
    }
}
