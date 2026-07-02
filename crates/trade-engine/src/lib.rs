use anyhow::{anyhow, Result};
use async_trait::async_trait;
use chrono::Utc;
use shared_types::{
    ExecutionMode, MarketCandidate, OrderRequest, OrderResponse, OrderStatus, OrderType,
    RiskResult, TradeAction, TradeDecision, TradeSide,
};

pub fn build_order_request(
    decision: &TradeDecision,
    market: &MarketCandidate,
    amount: f64,
) -> Result<OrderRequest> {
    tracing::debug!(
        action = ?decision.action,
        market_id = %market.market_id,
        amount = amount,
        yes_price = ?market.yes_price,
        no_price = ?market.no_price,
        "building order request"
    );
    let (side, token_id, price) = match decision.action {
        TradeAction::BuyYes => (
            TradeSide::Yes,
            market
                .yes_token_id
                .clone()
                .ok_or_else(|| anyhow!("selected market is missing YES token ID"))?,
            market
                .yes_price
                .ok_or_else(|| anyhow!("selected market is missing YES price"))?,
        ),
        TradeAction::BuyNo => (
            TradeSide::No,
            market
                .no_token_id
                .clone()
                .ok_or_else(|| anyhow!("selected market is missing NO token ID"))?,
            market
                .no_price
                .ok_or_else(|| anyhow!("selected market is missing NO price"))?,
        ),
        TradeAction::NoTrade | TradeAction::NeedsReview => {
            return Err(anyhow!("decision action is not executable"));
        }
    };

    let request = OrderRequest {
        market_id: market.market_id.clone(),
        token_id,
        side,
        order_type: OrderType::Market,
        price,
        amount,
    };
    tracing::debug!(
        market_id = %request.market_id,
        side = ?request.side,
        order_type = ?request.order_type,
        price = request.price,
        amount = request.amount,
        "order request built"
    );

    Ok(request)
}

#[async_trait]
pub trait TradeExecutor: Send + Sync {
    async fn execute(
        &self,
        request: &OrderRequest,
        risk_result: &RiskResult,
        execution_mode: &ExecutionMode,
    ) -> Result<OrderResponse>;
}

#[derive(Clone, Debug, Default)]
pub struct GuardedTradeEngine;

#[async_trait]
impl TradeExecutor for GuardedTradeEngine {
    async fn execute(
        &self,
        request: &OrderRequest,
        risk_result: &RiskResult,
        execution_mode: &ExecutionMode,
    ) -> Result<OrderResponse> {
        tracing::debug!(
            market_id = %request.market_id,
            side = ?request.side,
            order_type = ?request.order_type,
            price = request.price,
            amount = request.amount,
            risk_decision = ?risk_result.decision,
            risk_reason = %risk_result.reason_code,
            execution_mode = ?execution_mode,
            "guarded trade executor received order request"
        );
        if !risk_result.is_allowed() {
            tracing::debug!(
                market_id = %request.market_id,
                risk_reason = %risk_result.reason_code,
                "guarded trade executor rejected order because risk was not allowed"
            );
            return Ok(OrderResponse {
                status: OrderStatus::Rejected,
                exchange_order_id: None,
                message: format!("risk rejected order: {}", risk_result.reason_code),
                submitted_at: Utc::now(),
            });
        }

        match execution_mode {
            ExecutionMode::DryRun => {
                tracing::debug!("guarded trade executor accepted dry-run order locally");
                Ok(OrderResponse {
                    status: OrderStatus::DryRun,
                    exchange_order_id: None,
                    message: format!(
                        "dry-run order accepted locally: {:?} {} at {}",
                        request.side, request.amount, request.price
                    ),
                    submitted_at: Utc::now(),
                })
            }
            ExecutionMode::ResearchOnly => {
                tracing::debug!("guarded trade executor rejected order in research_only mode");
                Ok(OrderResponse {
                    status: OrderStatus::Rejected,
                    exchange_order_id: None,
                    message: "research_only mode does not execute orders".to_string(),
                    submitted_at: Utc::now(),
                })
            }
            ExecutionMode::LiveTrade => {
                tracing::debug!("guarded trade executor rejected live order because signed CLOB adapter is not implemented");
                Ok(OrderResponse {
                    status: OrderStatus::Rejected,
                    exchange_order_id: None,
                    message: "live Polymarket order submission is not implemented; signed CLOB adapter required".to_string(),
                    submitted_at: Utc::now(),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use shared_types::{RiskLimits, RiskResult};

    fn market() -> MarketCandidate {
        MarketCandidate {
            market_id: "market".to_string(),
            condition_id: None,
            question: "Will X happen?".to_string(),
            slug: None,
            yes_token_id: Some("yes-token".to_string()),
            no_token_id: Some("no-token".to_string()),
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

    #[test]
    fn buy_yes_uses_yes_token() {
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

        let request = build_order_request(&decision, &market(), 5.0).expect("request should build");

        assert_eq!(request.token_id, "yes-token");
        assert_eq!(request.side, TradeSide::Yes);
    }

    #[tokio::test]
    async fn live_execution_is_guarded() {
        let engine = GuardedTradeEngine;
        let risk = RiskResult::allowed("ok", "ok", RiskLimits::default());
        let request = OrderRequest {
            market_id: "market".to_string(),
            token_id: "token".to_string(),
            side: TradeSide::Yes,
            order_type: OrderType::Market,
            price: 0.5,
            amount: 5.0,
        };

        let response = engine
            .execute(&request, &risk, &ExecutionMode::LiveTrade)
            .await
            .expect("guard response should be ok");

        assert_eq!(response.status, OrderStatus::Rejected);
    }
}
