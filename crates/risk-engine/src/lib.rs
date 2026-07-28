use chrono::{Duration, Utc};
use shared_types::{
    EvidenceCoverage, ExecutionMode, MarketCandidate, PortfolioSnapshot, RiskLimits, RiskResult,
    TradeAction, TradeDecision, TradeSide,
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
        self.evaluate_with_context(
            decision,
            selected_market,
            order_amount,
            execution_mode,
            portfolio,
            None,
        )
    }

    pub fn evaluate_with_context(
        &self,
        decision: &TradeDecision,
        selected_market: Option<&MarketCandidate>,
        order_amount: Option<f64>,
        execution_mode: &ExecutionMode,
        portfolio: &PortfolioSnapshot,
        evidence_coverage: Option<&EvidenceCoverage>,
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

        if decision.action.is_sell() {
            return self.rejected(
                "sell_requires_position_monitor",
                "sell actions must be evaluated by the position-monitor exit risk gate",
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
            evidence_total_results = evidence_coverage.map(|coverage| coverage.total_results),
            evidence_source_count = evidence_coverage.map(|coverage| coverage.source_count),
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

        let Some(time_to_close) = market_time_to_close(market) else {
            return self.rejected(
                "missing_market_end_date",
                "selected market does not include an end date, so close-time risk cannot be evaluated",
            );
        };

        if time_to_close <= Duration::zero() {
            return self.rejected(
                "market_close_time_passed",
                "selected market end date has passed",
            );
        }

        if time_to_close > Duration::seconds(self.limits.max_market_time_to_close_seconds as i64) {
            return self.rejected(
                "market_close_too_far",
                "selected market closes later than the configured maximum time-to-close",
            );
        }

        let mut order_amount_fraction: f64 = 1.0;
        let mut low_evidence_source_note = None;
        let mut low_evidence_items_note = None;
        if let Some(coverage) = evidence_coverage {
            if coverage.total_results < self.limits.min_evidence_items {
                if coverage.total_results == 0 || self.limits.low_evidence_items_order_fraction <= 0.0 {
                    return self.rejected(
                        "insufficient_evidence_coverage",
                        format!(
                            "only {} relevant evidence items were found; configured minimum is {}",
                            coverage.total_results, self.limits.min_evidence_items
                        ),
                    );
                }

                order_amount_fraction =
                    order_amount_fraction.min(self.limits.low_evidence_items_order_fraction);
                low_evidence_items_note = Some(format!(
                    "only {} relevant evidence items were found; configured minimum is {}; reducing order amount to {:.0}% of requested size",
                    coverage.total_results,
                    self.limits.min_evidence_items,
                    self.limits.low_evidence_items_order_fraction * 100.0
                ));
            }

            if coverage.source_count < self.limits.min_evidence_sources {
                if coverage.source_count == 0
                    || self.limits.low_evidence_source_order_fraction <= 0.0
                {
                    return self.rejected(
                        "insufficient_evidence_sources",
                        format!(
                            "only {} evidence source categories were found; configured minimum is {}",
                            coverage.source_count, self.limits.min_evidence_sources
                        ),
                    );
                }

                order_amount_fraction =
                    order_amount_fraction.min(self.limits.low_evidence_source_order_fraction);
                low_evidence_source_note = Some(format!(
                    "only {} evidence source categories were found; configured minimum is {}; reducing order amount to {:.0}% of requested size",
                    coverage.source_count,
                    self.limits.min_evidence_sources,
                    self.limits.low_evidence_source_order_fraction * 100.0
                ));
            }
        }

        if position_for_opposite_side_in_any(portfolio, &market_ids, &side).is_some() {
            return self.rejected(
                "opposing_position_exists",
                "opposing YES/NO position already exists for this market; bidirectional holding is not allowed",
            );
        }

        // One entry per market (user rule 2026-07-11): if any position is already
        // held on this market, never buy again — no averaging up OR down, win or
        // lose. Exits happen only via the monitor's risk-triggered stop-loss sell,
        // never by re-entering here.
        if position_for_side_in_any(portfolio, &market_ids, &side).is_some() {
            return self.rejected(
                "position_already_held",
                "a position is already held for this market; only one entry per market is allowed (exits are via risk-triggered stop-loss, not re-entry)",
            );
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

        // Unconditional (not just near-close): a side already priced this
        // high is read by the market as a near-lock, so the trade's own
        // upside is small while a wrong read still loses nearly the whole
        // stake -- see `RiskLimits::max_buy_price`'s doc comment.
        if side_price > self.limits.max_buy_price {
            return self.rejected(
                "buy_price_too_high",
                "selected side price exceeds the configured maximum entry price",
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

        if is_near_close(time_to_close, &self.limits) {
            if side_price >= self.limits.max_near_close_side_price {
                return self.rejected(
                    "near_close_price_too_high",
                    "selected side price is too high for a market close to resolution",
                );
            }

            if edge < self.limits.min_near_close_probability_edge {
                return self.rejected(
                    "near_close_edge_too_small",
                    "probability edge is below the stricter near-close requirement",
                );
            }
        }

        if edge < self.limits.min_probability_edge {
            return self.rejected(
                "edge_too_small",
                "probability edge is not positive enough for the selected side",
            );
        }

        let requested_amount = order_amount.unwrap_or(self.limits.max_single_order_amount);
        if !requested_amount.is_finite()
            || requested_amount <= 0.0
            || requested_amount > self.limits.max_single_order_amount
        {
            return self.rejected(
                "single_order_limit",
                "order amount is non-finite, not positive, or exceeds maximum single-order amount",
            );
        }

        let mut amount = requested_amount * order_amount_fraction;
        let market_exposure = market_exposure_in_any(portfolio, &market_ids);
        let total_exposure = portfolio.effective_total_exposure();
        tracing::debug!(
            amount = amount,
            requested_amount = requested_amount,
            order_amount_fraction = order_amount_fraction,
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

        // A low-evidence reduction (or any other shrinkage) can leave `amount`
        // below the exchange's minimum tradable size — Polymarket's CLOB
        // rejects any marketable order under $1 notional. Rather than reject
        // the whole decision, raise it to the minimum: it's still capped at
        // `max_single_order_amount` above, so this never exceeds what a
        // full-evidence order at the same market would already risk.
        let mut amount_floored_note = None;
        if amount < self.limits.min_order_amount {
            if self.limits.min_order_amount > self.limits.max_single_order_amount {
                return self.rejected(
                    "order_amount_below_exchange_minimum",
                    format!(
                        "configured min_order_amount ({:.4}) exceeds max_single_order_amount ({:.4}); no valid order amount can satisfy both",
                        self.limits.min_order_amount, self.limits.max_single_order_amount
                    ),
                );
            }
            amount_floored_note = Some(format!(
                "order amount {:.4} was below the exchange's minimum tradable amount of {:.4}; increased to the minimum",
                amount, self.limits.min_order_amount
            ));
            amount = self.limits.min_order_amount;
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

        let low_evidence_reason_code = match (&low_evidence_items_note, &low_evidence_source_note) {
            (Some(_), Some(_)) => Some("risk_checks_passed_low_evidence"),
            (Some(_), None) => Some("risk_checks_passed_low_evidence_items"),
            (None, Some(_)) => Some("risk_checks_passed_low_evidence_sources"),
            (None, None) => None,
        };
        let low_evidence_note = [low_evidence_items_note, low_evidence_source_note]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("; ");

        let (reason_code, explanation) = match (low_evidence_reason_code, amount_floored_note) {
            (Some(reason_code), Some(floor_note)) => (
                reason_code,
                format!(
                    "decision passed configured risk checks with reduced size: {low_evidence_note}; {floor_note}"
                ),
            ),
            (Some(reason_code), None) => (
                reason_code,
                format!("decision passed configured risk checks with reduced size: {low_evidence_note}"),
            ),
            (None, Some(floor_note)) => (
                "risk_checks_passed_order_amount_floored",
                format!("decision passed configured risk checks: {floor_note}"),
            ),
            (None, None) => (
                "risk_checks_passed",
                "decision passed configured risk checks".to_string(),
            ),
        };

        tracing::debug!(
            reason_code = reason_code,
            approved_order_amount = amount,
            "risk evaluation allowed order"
        );
        RiskResult::allowed(reason_code, explanation, self.limits.clone())
            .with_approved_order_amount(amount)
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

    pub fn evaluate_exit(
        &self,
        decision: &TradeDecision,
        selected_market: &MarketCandidate,
        position: &shared_types::PositionSnapshot,
        order_amount: f64,
        execution_mode: &ExecutionMode,
    ) -> RiskResult {
        if !risk_limits_are_valid(&self.limits) {
            return self.rejected(
                "invalid_risk_limits",
                "risk limits contain non-finite or out-of-range numeric values",
            );
        }
        if !position_numbers_are_valid(position) {
            return self.rejected(
                "invalid_position_snapshot",
                "position snapshot contains non-finite numeric values",
            );
        }
        if matches!(execution_mode, ExecutionMode::LiveTrade) && !self.limits.allow_live_trading {
            return self.rejected(
                "live_trading_disabled",
                "live trading is disabled in risk configuration",
            );
        }

        let Some(exit_side) = sell_side_for_action(&decision.action) else {
            return self.rejected(
                "decision_not_exit",
                "exit risk gate only accepts sell_yes or sell_no decisions",
            );
        };
        if exit_side != position.side {
            return self.rejected(
                "exit_side_mismatch",
                "sell decision side does not match the held position side",
            );
        }
        if !position.is_open() {
            return self.rejected("position_not_open", "held position size is zero");
        }
        if !order_amount.is_finite()
            || order_amount <= 0.0
            || order_amount > position.size.abs() + f64::EPSILON
        {
            return self.rejected(
                "invalid_exit_amount",
                "exit order amount is non-finite, not positive, or exceeds held position size",
            );
        }
        if selected_market.closed || !selected_market.active {
            return self.rejected(
                "market_not_exit_tradeable",
                "selected market is inactive or closed; automated sell is disabled",
            );
        }
        if selected_market.accepting_orders == Some(false) {
            return self.rejected(
                "market_not_accepting_orders",
                "selected market is not accepting orders",
            );
        }
        let Some(price_updated_at) = selected_market.price_updated_at else {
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
        if market_time_to_close(selected_market)
            .is_some_and(|time_to_close| time_to_close <= Duration::zero())
        {
            return self.rejected(
                "market_close_time_passed",
                "selected market end date has passed; automated sell is disabled",
            );
        }
        let Some(side_price) = selected_market.market_probability(&decision.action) else {
            return self.rejected(
                "missing_market_price",
                "selected market does not include a price for the held side",
            );
        };
        if !side_price.is_finite() || !(0.0..=1.0).contains(&side_price) {
            return self.rejected(
                "invalid_market_price",
                "held-side market price is non-finite or outside the probability range",
            );
        }

        RiskResult::allowed(
            "exit_reduces_risk",
            "sell order reduces or closes an existing held position",
            self.limits.clone(),
        )
    }
}

fn side_for_action(action: &TradeAction) -> Option<TradeSide> {
    match action {
        TradeAction::BuyYes => Some(TradeSide::Yes),
        TradeAction::BuyNo => Some(TradeSide::No),
        TradeAction::SellYes
        | TradeAction::SellNo
        | TradeAction::NoTrade
        | TradeAction::NeedsReview => None,
    }
}

fn sell_side_for_action(action: &TradeAction) -> Option<TradeSide> {
    match action {
        TradeAction::SellYes => Some(TradeSide::Yes),
        TradeAction::SellNo => Some(TradeSide::No),
        _ => None,
    }
}

fn market_time_to_close(market: &MarketCandidate) -> Option<Duration> {
    market.end_date.map(|end_date| end_date - Utc::now())
}

fn is_near_close(time_to_close: Duration, limits: &RiskLimits) -> bool {
    limits.near_close_window_seconds > 0
        && time_to_close <= Duration::seconds(limits.near_close_window_seconds as i64)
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
        limits.stop_loss_hard_ceiling_fraction,
        limits.take_profit_fraction,
        limits.take_profit_price_threshold,
        limits.min_confidence,
        limits.min_probability_edge,
        limits.min_held_side_probability,
        limits.min_held_position_edge,
        limits.max_probability_deterioration,
        limits.min_liquidity,
        limits.min_near_close_probability_edge,
        limits.max_near_close_side_price,
        limits.max_buy_price,
        limits.low_evidence_source_order_fraction,
        limits.low_evidence_items_order_fraction,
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
        && valid_probability(limits.stop_loss_hard_ceiling_fraction)
        && limits.stop_loss_hard_ceiling_fraction >= limits.stop_loss_fraction
        // Not `valid_probability`: a gain can exceed 100% of cost basis for a
        // low-priced entry, unlike a loss which is capped there.
        && limits.take_profit_fraction >= 0.0
        && valid_probability(limits.take_profit_price_threshold)
        && valid_probability(limits.min_confidence)
        && limits.min_probability_edge >= 0.0
        && valid_probability(limits.min_held_side_probability)
        && valid_probability(limits.min_held_position_edge)
        && valid_probability(limits.max_probability_deterioration)
        && limits.min_liquidity >= 0.0
        && valid_positive_duration_seconds(limits.max_price_staleness_seconds)
        && valid_positive_duration_seconds(limits.max_market_time_to_close_seconds)
        && valid_duration_seconds(limits.near_close_window_seconds)
        && valid_probability(limits.min_near_close_probability_edge)
        && valid_probability(limits.max_near_close_side_price)
        && valid_probability(limits.max_buy_price)
        && valid_probability(limits.low_evidence_source_order_fraction)
        && valid_probability(limits.low_evidence_items_order_fraction)
        && valid_probability(limits.max_slippage_fraction)
}

fn valid_probability(value: f64) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

fn valid_positive_duration_seconds(value: u64) -> bool {
    value > 0 && valid_duration_seconds(value)
}

fn valid_duration_seconds(value: u64) -> bool {
    value <= i64::MAX as u64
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
            end_date: Some(Utc::now() + Duration::days(2)),
            match_score: 1.0,
            rationale: "test".to_string(),
            raw_market: json!({}),
            source_tag_ids: Vec::new(),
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

    fn sell_yes_decision() -> TradeDecision {
        TradeDecision {
            action: TradeAction::SellYes,
            probability: 0.3,
            market_probability: Some(0.4),
            edge: Some(0.1),
            confidence: 0.9,
            reasoning: "exit held YES position".to_string(),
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
            entry_source_tag_ids: Vec::new(),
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
    fn normal_risk_gate_rejects_sell_actions() {
        let engine = RiskEngine::new(RiskLimits::default());

        let result = engine.evaluate(
            &sell_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "sell_requires_position_monitor");
    }

    #[test]
    fn exit_risk_gate_allows_matching_sell_position() {
        let engine = RiskEngine::new(RiskLimits::default());
        let position = position(TradeSide::Yes, -3.0);

        let result = engine.evaluate_exit(
            &sell_yes_decision(),
            &active_market(),
            &position,
            10.0,
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "exit_reduces_risk");
    }

    #[test]
    fn exit_risk_gate_rejects_side_mismatch() {
        let engine = RiskEngine::new(RiskLimits::default());
        let position = position(TradeSide::No, -3.0);

        let result = engine.evaluate_exit(
            &sell_yes_decision(),
            &active_market(),
            &position,
            10.0,
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "exit_side_mismatch");
    }

    #[test]
    fn exit_risk_gate_rejects_amount_larger_than_position() {
        let engine = RiskEngine::new(RiskLimits::default());
        let position = position(TradeSide::Yes, -3.0);

        let result = engine.evaluate_exit(
            &sell_yes_decision(),
            &active_market(),
            &position,
            20.1,
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "invalid_exit_amount");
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
    fn held_market_rejects_rebuy_even_at_stop_loss() {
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

        assert_eq!(result.reason_code, "position_already_held");
    }

    #[test]
    fn held_market_rejects_rebuy_when_losing() {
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

        assert_eq!(result.reason_code, "position_already_held");
    }

    #[test]
    fn held_market_rejects_rebuy_when_winning() {
        // One entry per market: even a healthy/winning held position cannot be
        // added to (no averaging up). Exits are via monitor stop-loss only.
        let engine = RiskEngine::new(RiskLimits::default());
        let portfolio = PortfolioSnapshot {
            positions: vec![position(TradeSide::Yes, 5.0)],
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

        assert_eq!(result.reason_code, "position_already_held");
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
        // With one-entry-per-market, the target market is not held, so per-market
        // exposure is the new order alone; a single order above the per-market cap
        // is still rejected.
        let limits = RiskLimits {
            max_single_order_amount: 5.0,
            max_market_exposure: 3.0,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: Vec::new(),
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
    fn held_market_rejects_rebuy_instead_of_adding_to_existing() {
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

        // One entry per market: re-buying a held market is rejected, not allowed.
        assert_eq!(result.reason_code, "position_already_held");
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

        // Held market is matched by condition_id (0xabc) → re-buy rejected.
        assert_eq!(result.reason_code, "position_already_held");
    }

    #[test]
    fn total_exposure_limit_uses_reported_or_position_exposure_whichever_is_larger() {
        // Total exposure builds across OTHER markets (the target market is not
        // held under the one-entry rule). Reported total 8.0 + a 5.0 order on a
        // fresh market exceeds the 9.0 cap.
        let limits = RiskLimits {
            max_single_order_amount: 5.0,
            max_market_exposure: 100.0,
            max_total_exposure: 9.0,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let portfolio = PortfolioSnapshot {
            positions: vec![position_for_market("2", TradeSide::Yes, 0.0)],
            total_exposure: 8.0,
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
    fn missing_market_end_date_rejects_executable_order() {
        let engine = RiskEngine::new(RiskLimits::default());
        let market = MarketCandidate {
            end_date: None,
            ..active_market()
        };

        let result = engine.evaluate(
            &buy_yes_decision(),
            Some(&market),
            Some(5.0),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "missing_market_end_date");
    }

    #[test]
    fn market_close_too_far_rejects_new_buy() {
        let engine = RiskEngine::new(RiskLimits::default());
        let market = MarketCandidate {
            end_date: Some(Utc::now() + Duration::days(6)),
            ..active_market()
        };

        let result = engine.evaluate(
            &buy_yes_decision(),
            Some(&market),
            Some(5.0),
            &ExecutionMode::DryRun,
        );

        assert_eq!(result.reason_code, "market_close_too_far");
    }

    #[test]
    fn near_close_requires_stronger_edge() {
        let engine = RiskEngine::new(RiskLimits::default());
        let market = MarketCandidate {
            yes_price: Some(0.50),
            no_price: Some(0.50),
            end_date: Some(Utc::now() + Duration::hours(2)),
            ..active_market()
        };
        let decision = TradeDecision {
            probability: 0.60,
            market_probability: Some(0.50),
            edge: Some(0.10),
            ..buy_yes_decision()
        };

        let result = engine.evaluate(&decision, Some(&market), Some(5.0), &ExecutionMode::DryRun);

        assert_eq!(result.reason_code, "near_close_edge_too_small");
    }

    #[test]
    fn near_close_rejects_high_side_price_even_with_positive_edge() {
        let engine = RiskEngine::new(RiskLimits::default());
        let market = MarketCandidate {
            yes_price: Some(0.90),
            no_price: Some(0.10),
            end_date: Some(Utc::now() + Duration::hours(2)),
            ..active_market()
        };
        let decision = TradeDecision {
            probability: 0.99,
            market_probability: Some(0.90),
            edge: Some(0.09),
            ..buy_yes_decision()
        };

        let result = engine.evaluate(&decision, Some(&market), Some(5.0), &ExecutionMode::DryRun);

        assert_eq!(result.reason_code, "near_close_price_too_high");
    }

    #[test]
    fn rejects_buy_price_above_configured_maximum_even_when_not_near_close() {
        let limits = RiskLimits {
            max_buy_price: 0.75,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        // active_market()'s end_date is 2 days out -- well outside the
        // near-close window, isolating this from near_close_side_price.
        let market = MarketCandidate {
            yes_price: Some(0.87),
            no_price: Some(0.13),
            ..active_market()
        };
        let decision = TradeDecision {
            probability: 0.95,
            market_probability: Some(0.87),
            edge: Some(0.08),
            ..buy_yes_decision()
        };

        let result = engine.evaluate(&decision, Some(&market), Some(1.0), &ExecutionMode::DryRun);

        assert_eq!(result.reason_code, "buy_price_too_high");
    }

    #[test]
    fn allows_buy_price_at_or_below_configured_maximum() {
        let limits = RiskLimits {
            max_buy_price: 0.75,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let market = MarketCandidate {
            yes_price: Some(0.70),
            no_price: Some(0.30),
            ..active_market()
        };
        let decision = TradeDecision {
            probability: 0.80,
            market_probability: Some(0.70),
            edge: Some(0.10),
            ..buy_yes_decision()
        };

        let result = engine.evaluate(&decision, Some(&market), Some(1.0), &ExecutionMode::DryRun);

        assert!(result.is_allowed());
    }

    #[test]
    fn sparse_evidence_context_rejects_executable_order() {
        let engine = RiskEngine::new(RiskLimits::default());
        let coverage = EvidenceCoverage {
            total_results: 4,
            source_count: 2,
        };

        let result = engine.evaluate_with_context(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &PortfolioSnapshot::default(),
            Some(&coverage),
        );

        assert_eq!(result.reason_code, "insufficient_evidence_coverage");
    }

    #[test]
    fn single_source_evidence_context_rejects_executable_order() {
        let engine = RiskEngine::new(RiskLimits::default());
        let coverage = EvidenceCoverage {
            total_results: 5,
            source_count: 1,
        };

        let result = engine.evaluate_with_context(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &PortfolioSnapshot::default(),
            Some(&coverage),
        );

        assert_eq!(result.reason_code, "insufficient_evidence_sources");
    }

    #[test]
    fn single_source_evidence_can_reduce_order_amount_when_configured() {
        let limits = RiskLimits {
            low_evidence_source_order_fraction: 0.25,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let coverage = EvidenceCoverage {
            total_results: 5,
            source_count: 1,
        };

        let result = engine.evaluate_with_context(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(4.0),
            &ExecutionMode::DryRun,
            &PortfolioSnapshot::default(),
            Some(&coverage),
        );

        assert!(result.is_allowed());
        assert_eq!(
            result.reason_code,
            "risk_checks_passed_low_evidence_sources"
        );
        assert_eq!(result.approved_order_amount, Some(1.0));
        assert!(result.explanation.contains("reduced size"));
    }

    #[test]
    fn sparse_evidence_items_can_reduce_order_amount_when_configured() {
        let limits = RiskLimits {
            low_evidence_items_order_fraction: 0.25,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let coverage = EvidenceCoverage {
            total_results: 2,
            source_count: 2,
        };

        let result = engine.evaluate_with_context(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(4.0),
            &ExecutionMode::DryRun,
            &PortfolioSnapshot::default(),
            Some(&coverage),
        );

        assert!(result.is_allowed());
        assert_eq!(result.reason_code, "risk_checks_passed_low_evidence_items");
        assert_eq!(result.approved_order_amount, Some(1.0));
        assert!(result.explanation.contains("reduced size"));
    }

    #[test]
    fn zero_evidence_items_still_rejects_even_when_reduction_is_configured() {
        let limits = RiskLimits {
            low_evidence_items_order_fraction: 0.25,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let coverage = EvidenceCoverage {
            total_results: 0,
            source_count: 0,
        };

        let result = engine.evaluate_with_context(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(4.0),
            &ExecutionMode::DryRun,
            &PortfolioSnapshot::default(),
            Some(&coverage),
        );

        assert_eq!(result.reason_code, "insufficient_evidence_coverage");
    }

    #[test]
    fn low_evidence_reduction_below_exchange_minimum_is_floored_not_rejected() {
        // Reproduces a real production bug: with max_single_order_amount =
        // 1.0 (the live scanner's config) and low_evidence_source_order_fraction
        // = 0.25, a low-evidence order was reduced to $0.25 — below
        // Polymarket's CLOB minimum marketable order size ($1) — and every
        // such "allowed" decision then failed at the exchange with
        // "invalid amount ... min size: 1". Rather than reject the trade
        // outright, the amount is raised to the exchange minimum instead
        // (still capped at max_single_order_amount, so no extra risk).
        let limits = RiskLimits {
            max_single_order_amount: 1.0,
            low_evidence_source_order_fraction: 0.25,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);
        let coverage = EvidenceCoverage {
            total_results: 5,
            source_count: 1,
        };

        let result = engine.evaluate_with_context(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(1.0),
            &ExecutionMode::DryRun,
            &PortfolioSnapshot::default(),
            Some(&coverage),
        );

        assert!(result.is_allowed());
        assert_eq!(
            result.reason_code,
            "risk_checks_passed_low_evidence_sources"
        );
        assert_eq!(result.approved_order_amount, Some(1.0));
        assert!(result.explanation.contains("increased to the minimum"));
    }

    #[test]
    fn small_requested_amount_without_low_evidence_is_still_floored() {
        // A small explicitly-requested amount (not from an evidence-driven
        // reduction) should hit the same floor, just under a distinct reason
        // code since there's no evidence note attached.
        let limits = RiskLimits {
            max_single_order_amount: 1.0,
            min_order_amount: 1.0,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);

        let result = engine.evaluate(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(0.3),
            &ExecutionMode::DryRun,
        );

        assert!(result.is_allowed());
        assert_eq!(
            result.reason_code,
            "risk_checks_passed_order_amount_floored"
        );
        assert_eq!(result.approved_order_amount, Some(1.0));
    }

    #[test]
    fn min_order_amount_exceeding_max_single_order_amount_is_rejected() {
        // Pathological misconfiguration: no order amount can satisfy both
        // constraints at once, so this must reject rather than silently
        // clamp to something still below the real exchange minimum.
        let limits = RiskLimits {
            max_single_order_amount: 0.5,
            min_order_amount: 1.0,
            ..RiskLimits::default()
        };
        let engine = RiskEngine::new(limits);

        let result = engine.evaluate(
            &buy_yes_decision(),
            Some(&active_market()),
            None,
            &ExecutionMode::DryRun,
        );

        assert!(!result.is_allowed());
        assert_eq!(result.reason_code, "order_amount_below_exchange_minimum");
    }

    #[test]
    fn sufficient_evidence_context_allows_otherwise_valid_order() {
        let engine = RiskEngine::new(RiskLimits::default());
        let coverage = EvidenceCoverage {
            total_results: 5,
            source_count: 2,
        };

        let result = engine.evaluate_with_context(
            &buy_yes_decision(),
            Some(&active_market()),
            Some(5.0),
            &ExecutionMode::DryRun,
            &PortfolioSnapshot::default(),
            Some(&coverage),
        );

        assert_eq!(result.reason_code, "risk_checks_passed");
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
    fn healthy_held_position_does_not_trip_probability_stop_but_rebuy_still_blocked() {
        // A healthy held position (prob 0.64 above cost 0.60) must NOT trip the
        // probability stop-loss; the request is instead blocked by the one-entry
        // rule (position_already_held), proving the probability stop stayed silent.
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

        assert_eq!(result.reason_code, "position_already_held");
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
