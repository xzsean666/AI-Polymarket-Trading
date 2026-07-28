use anyhow::{anyhow, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::Value;
use shared_types::{
    AccountPositionSnapshot, CleanupAction, CleanupStatus, ExecutionMode, MarketCandidate,
    OrderDirection, OrderRequest, OrderResponse, OrderStatus, OrderType, PositionCleanupRequest,
    PositionCleanupResponse, PositionSnapshot, RiskResult, TradeAction, TradeDecision, TradeSide,
};
use std::collections::BTreeMap;
use std::str::FromStr;

/// Fallback CLOB price tick when a market does not report its own
/// `orderPriceMinTickSize`. 0.01 is the coarsest common Polymarket tick and is a
/// valid multiple of the finer ticks (0.001, 0.0025), so rounding to it always
/// produces a venue-acceptable price even if we guessed too coarse.
const DEFAULT_PRICE_TICK: f64 = 0.01;

/// Read the market's own minimum price tick (`orderPriceMinTickSize` in the raw
/// Gamma payload). CLOB rejects orders whose price has more decimal places than
/// the market tick allows (e.g. 0.067 on a 0.01-tick market), so the limit price
/// MUST be rounded to this per-market granularity, not a global constant.
fn market_price_tick(market: &MarketCandidate) -> f64 {
    market
        .raw_market
        .get("orderPriceMinTickSize")
        .and_then(|value| match value {
            Value::Number(number) => number.as_f64(),
            Value::String(text) => text.parse::<f64>().ok(),
            _ => None,
        })
        .filter(|tick| tick.is_finite() && *tick > 0.0 && *tick < 1.0)
        .unwrap_or(DEFAULT_PRICE_TICK)
}

pub fn build_order_request(
    decision: &TradeDecision,
    market: &MarketCandidate,
    amount: f64,
    max_slippage_fraction: f64,
) -> Result<OrderRequest> {
    tracing::debug!(
        action = ?decision.action,
        market_id = %market.market_id,
        amount = amount,
        max_slippage_fraction = max_slippage_fraction,
        yes_price = ?market.yes_price,
        no_price = ?market.no_price,
        "building order request"
    );
    let (direction, side, token_id, price) = match decision.action {
        TradeAction::BuyYes => (
            OrderDirection::Buy,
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
            OrderDirection::Buy,
            TradeSide::No,
            market
                .no_token_id
                .clone()
                .ok_or_else(|| anyhow!("selected market is missing NO token ID"))?,
            market
                .no_price
                .ok_or_else(|| anyhow!("selected market is missing NO price"))?,
        ),
        TradeAction::SellYes => (
            OrderDirection::Sell,
            TradeSide::Yes,
            market
                .yes_token_id
                .clone()
                .ok_or_else(|| anyhow!("selected market is missing YES token ID"))?,
            market
                .yes_price
                .ok_or_else(|| anyhow!("selected market is missing YES price"))?,
        ),
        TradeAction::SellNo => (
            OrderDirection::Sell,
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

    if !price.is_finite() || !(0.0..=1.0).contains(&price) {
        return Err(anyhow!(
            "selected market price is non-finite or out of range"
        ));
    }
    if !max_slippage_fraction.is_finite() || max_slippage_fraction < 0.0 {
        return Err(anyhow!(
            "max_slippage_fraction must be finite and non-negative"
        ));
    }

    // Submit as a slippage-bounded limit order rather than an unbounded market
    // order. Buys cap the maximum acceptable fill; sells set the minimum
    // acceptable fill.
    let tick = market_price_tick(market);
    let limit_price = match direction {
        OrderDirection::Buy => {
            round_to_tick((price * (1.0 + max_slippage_fraction)).min(1.0), tick)
        }
        OrderDirection::Sell => {
            round_to_tick((price * (1.0 - max_slippage_fraction)).max(0.0), tick)
        }
    };

    let request = OrderRequest {
        market_id: market.market_id.clone(),
        token_id,
        direction,
        side,
        order_type: OrderType::Limit,
        price: limit_price,
        amount,
    };
    tracing::debug!(
        market_id = %request.market_id,
        direction = ?request.direction,
        side = ?request.side,
        order_type = ?request.order_type,
        reference_price = price,
        limit_price = request.price,
        amount = request.amount,
        "order request built"
    );

    Ok(request)
}

pub fn build_exit_order_request(
    position: &PositionSnapshot,
    market: &MarketCandidate,
    exit_fraction: f64,
    max_slippage_fraction: f64,
) -> Result<OrderRequest> {
    if !exit_fraction.is_finite() || exit_fraction <= 0.0 || exit_fraction > 1.0 {
        return Err(anyhow!("exit_fraction must be in (0, 1]"));
    }
    let action = match position.side {
        TradeSide::Yes => TradeAction::SellYes,
        TradeSide::No => TradeAction::SellNo,
    };
    let amount = (position.size.abs() * exit_fraction).min(position.size.abs());
    build_order_request(
        &TradeDecision {
            action,
            probability: 0.5,
            market_probability: None,
            edge: None,
            confidence: 1.0,
            reasoning: "exit existing position".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        },
        market,
        amount,
        max_slippage_fraction,
    )
}

/// Round a price to the nearest venue tick, clamped to a valid open interval, and
/// scrub floating-point artifacts so the serialized value has no more decimal
/// places than the tick allows (CLOB rejects e.g. "0.067000" on a 0.01 tick).
fn round_to_tick(price: f64, tick: f64) -> f64 {
    let tick = if tick.is_finite() && tick > 0.0 {
        tick
    } else {
        DEFAULT_PRICE_TICK
    };
    let ticked = (price / tick).round() * tick;
    let decimals = tick_decimal_places(tick);
    let factor = 10f64.powi(decimals as i32);
    let cleaned = (ticked * factor).round() / factor;
    cleaned.clamp(tick, 1.0)
}

/// Number of decimal places implied by a tick size (0.01 -> 2, 0.001 -> 3,
/// 0.0025 -> 4), used to strip float noise from the rounded price.
fn tick_decimal_places(tick: f64) -> usize {
    let text = format!("{tick}");
    match text.split_once('.') {
        Some((_, frac)) => frac.trim_end_matches('0').len().max(1),
        None => 0,
    }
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
            direction = ?request.direction,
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
                        "dry-run order accepted locally: {:?} {:?} {} at {}",
                        request.direction, request.side, request.amount, request.price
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

#[derive(Clone, Debug)]
pub struct PolymarketClobTradeEngine {
    host: String,
    private_key_env: String,
    funder_env: String,
    signature_type: ClobSignatureType,
}

#[derive(Clone, Copy, Debug)]
pub enum ClobSignatureType {
    Eoa,
    Proxy,
    GnosisSafe,
    Poly1271,
}

impl ClobSignatureType {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "eoa" => Ok(Self::Eoa),
            "proxy" => Ok(Self::Proxy),
            "gnosis_safe" | "gnosis-safe" | "safe" => Ok(Self::GnosisSafe),
            "poly1271" | "poly_1271" | "deposit_wallet" | "deposit-wallet" => Ok(Self::Poly1271),
            other => Err(anyhow!(
                "unsupported Polymarket CLOB signature type '{other}'"
            )),
        }
    }
}

impl PolymarketClobTradeEngine {
    pub fn new(
        host: impl Into<String>,
        private_key_env: impl Into<String>,
        funder_env: impl Into<String>,
        signature_type: ClobSignatureType,
    ) -> Self {
        Self {
            host: host.into(),
            private_key_env: private_key_env.into(),
            funder_env: funder_env.into(),
            signature_type,
        }
    }
}

#[async_trait]
impl TradeExecutor for PolymarketClobTradeEngine {
    async fn execute(
        &self,
        request: &OrderRequest,
        risk_result: &RiskResult,
        execution_mode: &ExecutionMode,
    ) -> Result<OrderResponse> {
        if !matches!(execution_mode, ExecutionMode::LiveTrade) {
            return GuardedTradeEngine
                .execute(request, risk_result, execution_mode)
                .await;
        }
        if !risk_result.is_allowed() {
            return GuardedTradeEngine
                .execute(request, risk_result, execution_mode)
                .await;
        }

        self.execute_live_order(request).await
    }
}

impl PolymarketClobTradeEngine {
    async fn execute_live_order(&self, request: &OrderRequest) -> Result<OrderResponse> {
        use alloy::signers::local::LocalSigner;
        use alloy::signers::Signer as _;
        use polymarket_client_sdk_v2::clob::types::{
            OrderStatusType, OrderType as ClobOrderType, Side as ClobSide, SignatureType,
        };
        use polymarket_client_sdk_v2::clob::{Client, Config};
        use polymarket_client_sdk_v2::types::{Address, U256};
        use polymarket_client_sdk_v2::POLYGON;

        let private_key = std::env::var(&self.private_key_env).map_err(|_| {
            anyhow!(
                "live CLOB trading requires {} to be set",
                self.private_key_env
            )
        })?;
        let signer = LocalSigner::from_str(private_key.trim())?.with_chain_id(Some(POLYGON));
        let mut auth_builder =
            Client::new(&self.host, Config::default())?.authentication_builder(&signer);

        let signature_type = match self.signature_type {
            ClobSignatureType::Eoa => SignatureType::Eoa,
            ClobSignatureType::Proxy => SignatureType::Proxy,
            ClobSignatureType::GnosisSafe => SignatureType::GnosisSafe,
            ClobSignatureType::Poly1271 => SignatureType::Poly1271,
        };
        auth_builder = auth_builder.signature_type(signature_type);
        if !matches!(self.signature_type, ClobSignatureType::Eoa) {
            let funder = std::env::var(&self.funder_env).map_err(|_| {
                anyhow!(
                    "live CLOB trading with {:?} signature requires {} to be set",
                    self.signature_type,
                    self.funder_env
                )
            })?;
            auth_builder = auth_builder.funder(Address::from_str(funder.trim())?);
        }

        let client = auth_builder.authenticate().await?;
        let token_id = U256::from_str(&request.token_id)?;
        let price = decimal_from_f64(request.price, "order price")?;
        let side = match request.direction {
            OrderDirection::Buy => ClobSide::Buy,
            OrderDirection::Sell => ClobSide::Sell,
        };
        // Fill-And-Kill on both paths: match as much as possible immediately at
        // the slippage-bounded limit price and cancel any remainder. Unlike GTC,
        // this never leaves an unfilled order resting on the book that the
        // system does not track or cancel. A partial fill only ever takes less
        // than the risk-approved amount, so it stays within exposure limits.
        let response = match request.direction {
            // Market order with a USDC amount: the CLOB derives share size
            // from the amount itself, keeping the USDC ("maker") leg exactly
            // as requested. The limit-order path below instead derives share
            // size ourselves and lets the exchange recompute the USDC leg as
            // size * price, which generally has more decimal places than a
            // marketable buy order's maker amount allows (observed live:
            // "$1.0017" rejected — "maker amount supports a max accuracy of
            // 2 decimals, taker amount a max of 4 decimals").
            OrderDirection::Buy => {
                let amount = polymarket_client_sdk_v2::clob::types::Amount::usdc(decimal_from_f64(
                    request.amount,
                    "order amount",
                )?)
                .map_err(|error| anyhow!("failed to build CLOB USDC amount: {error}"))?;
                client
                    .market_order()
                    .token_id(token_id)
                    .side(side)
                    .amount(amount)
                    .price(price)
                    .order_type(ClobOrderType::FAK)
                    .build_sign_and_post(&signer)
                    .await?
            }
            // Exit amounts are already held outcome-token size, not a USDC
            // notional, so there is no equivalent Amount::usdc path — keep
            // the size-based limit order.
            OrderDirection::Sell => {
                let size = order_size_for_clob(request)?;
                let sell_amount = polymarket_client_sdk_v2::clob::types::Amount::shares(size)
                    .map_err(|error| anyhow!("failed to build CLOB shares amount: {error}"))?;
                // Gamma's quoted price can diverge from the live CLOB book
                // (observed live: Gamma reported 0.75 while the book's best
                // bid topped out at 0.70), leaving a FAK order priced above
                // every real bid so it never matches. Reprice against the
                // live book immediately before submission so the order
                // actually crosses real liquidity — no safety floor: sell at
                // whatever the book supports, since the point of a
                // stop-loss/take-profit exit is to get out. Fall back to the
                // original slippage-bounded price only if the book lookup
                // itself fails (e.g. the outbound proxy degrades), rather
                // than blocking the exit.
                let effective_price = match client
                    .calculate_market_price(token_id, side, sell_amount, ClobOrderType::FAK)
                    .await
                {
                    Ok(book_price) => book_price,
                    Err(error) => {
                        tracing::warn!(
                            token_id = %request.token_id,
                            error = %error,
                            "live order book price lookup failed for exit order; falling back to configured slippage price"
                        );
                        price
                    }
                };
                client
                    .limit_order()
                    .token_id(token_id)
                    .side(side)
                    .price(effective_price)
                    .size(size)
                    .order_type(ClobOrderType::FAK)
                    .build_sign_and_post(&signer)
                    .await?
            }
        };

        // Truthfully classify the outcome: a FAK order either matches (a position
        // was taken) or is killed with nothing filled (no position). Recording a
        // no-fill as Accepted would poison downstream exposure/PnL attribution.
        let status = if !response.success {
            OrderStatus::Failed
        } else {
            match &response.status {
                OrderStatusType::Matched => OrderStatus::Accepted,
                OrderStatusType::Unmatched | OrderStatusType::Canceled => OrderStatus::Rejected,
                other => {
                    // "Delayed"/"Live"/unknown statuses can still carry a genuine
                    // fill (making/taking amounts > 0); only the amounts, not the
                    // status label, can tell a real fill apart from a no-fill.
                    // Confirmed live (2026-07-23): a FAK exit on a just-resolved
                    // match returned `Delayed` with making_amount=0/taking_amount=0
                    // — recording that as Accepted violated the invariant above
                    // and told the position monitor the exit succeeded when
                    // nothing was sold, which would have silently ended future
                    // stop-loss retries on a position that was never actually
                    // closed.
                    let filled = !response.making_amount.is_zero() || !response.taking_amount.is_zero();
                    let status = if filled {
                        OrderStatus::Accepted
                    } else {
                        OrderStatus::Rejected
                    };
                    tracing::warn!(
                        order_id = %response.order_id,
                        status = %other,
                        filled = filled,
                        "unexpected CLOB status for FAK order; classifying by fill amount for manual review"
                    );
                    status
                }
            }
        };
        let message = match response.error_msg.as_deref().map(str::trim) {
            Some(error_msg) if !error_msg.is_empty() => {
                format!("CLOB order status {}: {}", response.status, error_msg)
            }
            _ => format!(
                "CLOB order status {}; making_amount={} taking_amount={}",
                response.status, response.making_amount, response.taking_amount
            ),
        };
        Ok(OrderResponse {
            status,
            exchange_order_id: Some(response.order_id),
            message,
            submitted_at: Utc::now(),
        })
    }
}

/// Quantizes a sell (exit) order's outcome-token size to the CLOB's 0.01
/// lot-size precision. Only used for sells: buys go through
/// `Amount::usdc(...)` on a market order instead (see `execute_live_order`),
/// which lets the exchange derive share size itself and keeps the USDC leg
/// exactly as requested — deriving shares ourselves for a buy and letting the
/// exchange recompute the USDC leg as size * price produced a value with more
/// decimal places than a marketable buy order's maker amount allows.
fn order_size_for_clob(request: &OrderRequest) -> Result<polymarket_client_sdk_v2::types::Decimal> {
    debug_assert!(matches!(request.direction, OrderDirection::Sell));
    let size = decimal_from_f64(request.amount, "order size")?;
    let scale = polymarket_client_sdk_v2::types::Decimal::from_str("100")
        .map_err(|error| anyhow!("failed to construct CLOB size scale: {error}"))?;
    let quantized = (size * scale).floor() / scale;
    if quantized.is_zero() {
        return Err(anyhow!(
            "order size is below the CLOB minimum precision of 0.01 tokens"
        ));
    }
    Ok(quantized)
}

fn decimal_from_f64(value: f64, label: &str) -> Result<polymarket_client_sdk_v2::types::Decimal> {
    if !value.is_finite() || value <= 0.0 {
        return Err(anyhow!("{label} must be finite and positive"));
    }
    // Format with enough precision to represent any venue tick (0.0025 -> 4 dp),
    // then STRIP trailing zeros so the Decimal's scale equals the value's real
    // precision. The Polymarket CLOB rejects an order whose price string has more
    // decimal places than the market tick allows, and a fixed "{:.6}" turned every
    // price into 6 dp (e.g. "0.450000") — which was rejected on every 0.01/0.0025
    // tick market, blocking ALL orders. The price is already rounded to the market
    // tick upstream (round_to_tick), so trimming zeros yields exactly the tick's
    // decimal places.
    let formatted = format!("{value:.6}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    let trimmed = if trimmed.is_empty() { "0" } else { trimmed };
    polymarket_client_sdk_v2::types::Decimal::from_str(trimmed)
        .map_err(|error| anyhow!("failed to convert {label} to decimal: {error}"))
}

#[async_trait]
pub trait PositionCleanupExecutor: Send + Sync {
    async fn execute(
        &self,
        request: &PositionCleanupRequest,
        execution_mode: &ExecutionMode,
    ) -> Result<PositionCleanupResponse>;
}

#[derive(Clone, Debug, Default)]
pub struct GuardedPositionCleanupEngine;

#[async_trait]
impl PositionCleanupExecutor for GuardedPositionCleanupEngine {
    async fn execute(
        &self,
        request: &PositionCleanupRequest,
        execution_mode: &ExecutionMode,
    ) -> Result<PositionCleanupResponse> {
        Ok(guarded_cleanup_response(request, execution_mode))
    }
}

#[derive(Clone, Debug)]
pub struct PolymarketCtfCleanupEngine {
    rpc_url_env: String,
    private_key_env: String,
    funder_env: String,
    chain_id: u64,
    collateral_token: String,
    allow_live_cleanup: bool,
    allow_proxy_wallet_direct_cleanup: bool,
    allow_negative_risk_cleanup: bool,
}

impl PolymarketCtfCleanupEngine {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rpc_url_env: impl Into<String>,
        private_key_env: impl Into<String>,
        funder_env: impl Into<String>,
        chain_id: u64,
        collateral_token: impl Into<String>,
        allow_live_cleanup: bool,
        allow_proxy_wallet_direct_cleanup: bool,
        allow_negative_risk_cleanup: bool,
    ) -> Self {
        Self {
            rpc_url_env: rpc_url_env.into(),
            private_key_env: private_key_env.into(),
            funder_env: funder_env.into(),
            chain_id,
            collateral_token: collateral_token.into(),
            allow_live_cleanup,
            allow_proxy_wallet_direct_cleanup,
            allow_negative_risk_cleanup,
        }
    }
}

#[async_trait]
impl PositionCleanupExecutor for PolymarketCtfCleanupEngine {
    async fn execute(
        &self,
        request: &PositionCleanupRequest,
        execution_mode: &ExecutionMode,
    ) -> Result<PositionCleanupResponse> {
        if !matches!(execution_mode, ExecutionMode::LiveTrade) {
            return Ok(guarded_cleanup_response(request, execution_mode));
        }
        if !request.action.is_executable() {
            return Ok(guarded_cleanup_response(request, execution_mode));
        }
        if !self.allow_live_cleanup {
            return Ok(PositionCleanupResponse::new(
                request,
                CleanupStatus::Rejected,
                "live cleanup is disabled; set cleanup.allow_live_cleanup=true only after dry-run verification",
            ));
        }
        if matches!(request.action, CleanupAction::RedeemNegRisk)
            && !self.allow_negative_risk_cleanup
        {
            return Ok(PositionCleanupResponse::new(
                request,
                CleanupStatus::Rejected,
                "negative-risk cleanup is disabled because amount semantics must be verified before live redemption",
            ));
        }

        self.execute_live_cleanup(request).await
    }
}

impl PolymarketCtfCleanupEngine {
    async fn execute_live_cleanup(
        &self,
        request: &PositionCleanupRequest,
    ) -> Result<PositionCleanupResponse> {
        use alloy::providers::ProviderBuilder;
        use alloy::signers::local::LocalSigner;
        use alloy::signers::Signer as _;
        use polymarket_client_sdk_v2::ctf::types::{
            MergePositionsRequest, RedeemNegRiskRequest, RedeemPositionsRequest,
        };
        use polymarket_client_sdk_v2::ctf::Client;
        use polymarket_client_sdk_v2::types::{Address, B256};

        let condition_id = request
            .condition_id
            .as_deref()
            .ok_or_else(|| anyhow!("cleanup requires condition_id"))?;
        let condition_id = B256::from_str(condition_id.trim())
            .map_err(|error| anyhow!("invalid cleanup condition_id: {error}"))?;
        let collateral = Address::from_str(self.collateral_token.trim())
            .map_err(|error| anyhow!("invalid cleanup collateral token: {error}"))?;
        let private_key = std::env::var(&self.private_key_env).map_err(|_| {
            anyhow!(
                "live CTF cleanup requires {} to be set",
                self.private_key_env
            )
        })?;
        let signer = LocalSigner::from_str(private_key.trim())?.with_chain_id(Some(self.chain_id));
        self.ensure_direct_cleanup_owner(request, signer.address())?;
        let rpc_url = std::env::var(&self.rpc_url_env)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| anyhow!("live CTF cleanup requires {} to be set", self.rpc_url_env))?;

        let provider = ProviderBuilder::new()
            .wallet(signer.clone())
            .connect(rpc_url.as_str())
            .await?;

        match request.action {
            CleanupAction::Redeem => {
                let client = Client::new(provider, self.chain_id)?;
                let redeem_request =
                    RedeemPositionsRequest::for_binary_market(collateral, condition_id);
                let response = client.redeem_positions(&redeem_request).await?;
                Ok(PositionCleanupResponse::new(
                    request,
                    CleanupStatus::Completed,
                    "redeem_positions completed; outcome tokens converted back to collateral",
                )
                .with_transaction(response.transaction_hash.to_string(), response.block_number))
            }
            CleanupAction::Merge => {
                let amount =
                    cleanup_units(request.merge_amount.unwrap_or(request.size), "merge amount")?;
                let client = Client::new(provider, self.chain_id)?;
                let merge_request =
                    MergePositionsRequest::for_binary_market(collateral, condition_id, amount);
                let response = client.merge_positions(&merge_request).await?;
                Ok(PositionCleanupResponse::new(
                    request,
                    CleanupStatus::Completed,
                    "merge_positions completed; matched YES/NO set converted back to collateral",
                )
                .with_transaction(response.transaction_hash.to_string(), response.block_number))
            }
            CleanupAction::RedeemNegRisk => {
                let client = Client::with_neg_risk(provider, self.chain_id)?;
                let amounts = vec![
                    cleanup_units(request.yes_size, "negative-risk YES amount")?,
                    cleanup_units(request.no_size, "negative-risk NO amount")?,
                ];
                let redeem_request = RedeemNegRiskRequest::builder()
                    .condition_id(condition_id)
                    .amounts(amounts)
                    .build();
                let response = client.redeem_neg_risk(&redeem_request).await?;
                Ok(PositionCleanupResponse::new(
                    request,
                    CleanupStatus::Completed,
                    "negative-risk redeem_positions completed; outcome tokens converted back to collateral",
                )
                .with_transaction(
                    response.transaction_hash.to_string(),
                    response.block_number,
                ))
            }
            CleanupAction::None
            | CleanupAction::WaitForResolution
            | CleanupAction::ManualReview => {
                Ok(guarded_cleanup_response(request, &ExecutionMode::LiveTrade))
            }
        }
    }

    fn ensure_direct_cleanup_owner(
        &self,
        request: &PositionCleanupRequest,
        signer_address: polymarket_client_sdk_v2::types::Address,
    ) -> Result<()> {
        let owner = request
            .proxy_wallet
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(ToOwned::to_owned)
            .or_else(|| std::env::var(&self.funder_env).ok());
        let Some(owner) = owner else {
            return Ok(());
        };
        let owner = owner.trim();
        let owner_address = polymarket_client_sdk_v2::types::Address::from_str(owner)
            .map_err(|error| anyhow!("invalid cleanup owner/proxy wallet address: {error}"))?;
        if owner_address == signer_address {
            return Ok(());
        }
        if self.allow_proxy_wallet_direct_cleanup {
            tracing::warn!(
                cleanup_owner = %redact_address(owner),
                signer = %redact_address(&signer_address.to_string()),
                "direct CTF cleanup owner mismatch allowed by config"
            );
            return Ok(());
        }

        Err(anyhow!(
            "cleanup owner/proxy wallet {} does not match POLYMARKET_PK signer {}; direct CTF redeem/merge would not operate on proxy-held tokens",
            redact_address(owner),
            redact_address(&signer_address.to_string())
        ))
    }
}

fn guarded_cleanup_response(
    request: &PositionCleanupRequest,
    execution_mode: &ExecutionMode,
) -> PositionCleanupResponse {
    match (&request.action, execution_mode) {
        (CleanupAction::None, _) => PositionCleanupResponse::new(
            request,
            CleanupStatus::NotRequired,
            "position does not require cleanup",
        ),
        (CleanupAction::WaitForResolution, _) => PositionCleanupResponse::new(
            request,
            CleanupStatus::Pending,
            "market is closed/expired but not redeemable or mergeable yet; monitor will retry",
        ),
        (CleanupAction::ManualReview, _) => PositionCleanupResponse::new(
            request,
            CleanupStatus::ManualReview,
            request.reason.clone(),
        ),
        (action, ExecutionMode::DryRun) if action.is_executable() => PositionCleanupResponse::new(
            request,
            CleanupStatus::DryRun,
            format!(
                "dry-run cleanup accepted locally: would {:?} condition {:?} into USDC/collateral",
                request.action, request.condition_id
            ),
        ),
        (action, ExecutionMode::ResearchOnly) if action.is_executable() => {
            PositionCleanupResponse::new(
                request,
                CleanupStatus::Rejected,
                "research_only mode does not execute cleanup transactions",
            )
        }
        (action, ExecutionMode::LiveTrade) if action.is_executable() => {
            PositionCleanupResponse::new(
                request,
                CleanupStatus::Rejected,
                "guarded cleanup engine does not submit live CTF transactions",
            )
        }
        _ => PositionCleanupResponse::new(
            request,
            CleanupStatus::Rejected,
            "unsupported cleanup action or execution mode",
        ),
    }
}

pub fn build_position_cleanup_requests(
    positions: &[AccountPositionSnapshot],
) -> Vec<PositionCleanupRequest> {
    let mut groups = BTreeMap::<String, CleanupGroup>::new();
    for position in positions {
        if !position_requires_cleanup(position) {
            continue;
        }
        let key = cleanup_market_key(position);
        groups
            .entry(key.clone())
            .or_insert_with(|| CleanupGroup::new(key))
            .push(position);
    }

    groups
        .into_values()
        .map(CleanupGroup::into_request)
        .collect()
}

pub fn position_cleanup_key(position: &AccountPositionSnapshot) -> String {
    cleanup_market_key(position)
}

fn position_requires_cleanup(position: &AccountPositionSnapshot) -> bool {
    position.size > 0.0
        && (position.redeemable == Some(true)
            || position.mergeable == Some(true)
            || position_market_is_closed_or_expired(position))
}

#[derive(Debug)]
struct CleanupGroup {
    key: String,
    condition_id: Option<String>,
    token_ids: Vec<String>,
    proxy_wallet: Option<String>,
    size: f64,
    yes_size: f64,
    no_size: f64,
    expected_usdc: f64,
    has_expected_usdc: bool,
    redeemable: bool,
    mergeable: bool,
    negative_risk: bool,
    closed_or_expired: bool,
}

impl CleanupGroup {
    fn new(key: String) -> Self {
        Self {
            key,
            condition_id: None,
            token_ids: Vec::new(),
            proxy_wallet: None,
            size: 0.0,
            yes_size: 0.0,
            no_size: 0.0,
            expected_usdc: 0.0,
            has_expected_usdc: false,
            redeemable: false,
            mergeable: false,
            negative_risk: false,
            closed_or_expired: false,
        }
    }

    fn push(&mut self, position: &AccountPositionSnapshot) {
        self.condition_id = self
            .condition_id
            .clone()
            .or_else(|| position.condition_id.clone());
        self.proxy_wallet = self
            .proxy_wallet
            .clone()
            .or_else(|| position.proxy_wallet.clone());
        push_unique_string(&mut self.token_ids, position.asset.as_deref());
        self.size += position.size.max(0.0);
        if position.current_value.is_finite() {
            self.expected_usdc += position.current_value.max(0.0);
            self.has_expected_usdc = true;
        }
        match side_from_account_position(position) {
            Some(TradeSide::Yes) => self.yes_size += position.size.max(0.0),
            Some(TradeSide::No) => self.no_size += position.size.max(0.0),
            None => {}
        }
        self.redeemable |= position.redeemable == Some(true);
        self.mergeable |= position.mergeable == Some(true);
        self.negative_risk |= position.negative_risk == Some(true);
        self.closed_or_expired |= position_market_is_closed_or_expired(position);
    }

    fn into_request(self) -> PositionCleanupRequest {
        let expected_usdc = self.has_expected_usdc.then_some(self.expected_usdc);
        let has_condition_id = self.condition_id.as_deref().is_some_and(|value| {
            let value = value.trim();
            !value.is_empty() && value != "unknown-market"
        });
        let merge_amount = if self.yes_size > 0.0 && self.no_size > 0.0 {
            Some(self.yes_size.min(self.no_size))
        } else {
            None
        };

        let (action, reason) = if !has_condition_id {
            (
                CleanupAction::ManualReview,
                "cleanup required but condition_id is missing; cannot build CTF transaction"
                    .to_string(),
            )
        } else if self.negative_risk && self.redeemable {
            (
                CleanupAction::RedeemNegRisk,
                "negative-risk position is redeemable; CTF negative-risk redeem required"
                    .to_string(),
            )
        } else if self.redeemable {
            (
                CleanupAction::Redeem,
                "position is redeemable; CTF redeem_positions can convert winning tokens to USDC"
                    .to_string(),
            )
        } else if self.mergeable {
            if merge_amount.is_some() {
                (
                    CleanupAction::Merge,
                    "position is mergeable with matched YES/NO size; CTF merge_positions can convert the full set to USDC".to_string(),
                )
            } else {
                (
                    CleanupAction::ManualReview,
                    "position is marked mergeable but synced positions do not include both YES and NO sizes".to_string(),
                )
            }
        } else if self.closed_or_expired {
            (
                CleanupAction::WaitForResolution,
                "market is closed/expired but account API has not marked the position redeemable or mergeable yet".to_string(),
            )
        } else {
            (
                CleanupAction::None,
                "position does not require cleanup".to_string(),
            )
        };

        PositionCleanupRequest {
            action,
            market_key: self.key,
            condition_id: self.condition_id,
            token_ids: self.token_ids,
            proxy_wallet: self.proxy_wallet,
            size: self.size,
            merge_amount,
            yes_size: self.yes_size,
            no_size: self.no_size,
            expected_usdc,
            redeemable: self.redeemable,
            mergeable: self.mergeable,
            negative_risk: self.negative_risk,
            closed_or_expired: self.closed_or_expired,
            reason,
        }
    }
}

fn cleanup_market_key(position: &AccountPositionSnapshot) -> String {
    position
        .condition_id
        .clone()
        .or_else(|| position.slug.clone())
        .or_else(|| position.asset.clone())
        .unwrap_or_else(|| "unknown-market".to_string())
}

fn push_unique_string(values: &mut Vec<String>, value: Option<&str>) {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };
    if !values.iter().any(|existing| existing == value) {
        values.push(value.to_string());
    }
}

fn side_from_account_position(position: &AccountPositionSnapshot) -> Option<TradeSide> {
    if let Some(outcome) = position.outcome.as_deref() {
        if outcome.eq_ignore_ascii_case("yes") {
            return Some(TradeSide::Yes);
        }
        if outcome.eq_ignore_ascii_case("no") {
            return Some(TradeSide::No);
        }
    }

    match position.outcome_index {
        Some(0) => Some(TradeSide::Yes),
        Some(1) => Some(TradeSide::No),
        _ => None,
    }
}

fn position_market_is_closed_or_expired(position: &AccountPositionSnapshot) -> bool {
    if read_bool_any(&position.raw, &["closed", "marketClosed"]) == Some(true) {
        return true;
    }
    if read_bool_any(&position.raw, &["active", "marketActive"]) == Some(false) {
        return true;
    }
    let Some(end_date) = read_string_any(
        &position.raw,
        &["endDate", "end_date", "marketEndDate", "market_end_date"],
    ) else {
        return false;
    };
    DateTime::parse_from_rfc3339(&end_date)
        .map(|end_date| end_date.with_timezone(&Utc) <= Utc::now())
        .unwrap_or(false)
}

fn read_string_any(value: &Value, fields: &[&str]) -> Option<String> {
    fields.iter().find_map(|field| {
        value.get(*field).and_then(|inner| {
            inner
                .as_str()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned)
        })
    })
}

fn read_bool_any(value: &Value, fields: &[&str]) -> Option<bool> {
    fields.iter().find_map(|field| {
        value.get(*field).and_then(|inner| {
            inner.as_bool().or_else(|| {
                inner
                    .as_str()
                    .and_then(|text| match text.trim().to_ascii_lowercase().as_str() {
                        "1" | "true" | "yes" => Some(true),
                        "0" | "false" | "no" => Some(false),
                        _ => None,
                    })
            })
        })
    })
}

fn cleanup_units(value: f64, label: &str) -> Result<polymarket_client_sdk_v2::types::U256> {
    if !value.is_finite() || value <= 0.0 {
        return Err(anyhow!("{label} must be finite and positive"));
    }
    let scaled = (value * 1_000_000.0).floor();
    if scaled <= 0.0 || scaled > u128::MAX as f64 {
        return Err(anyhow!("{label} cannot be represented as 6-decimal units"));
    }
    Ok(polymarket_client_sdk_v2::types::U256::from(scaled as u128))
}

fn redact_address(value: &str) -> String {
    let value = value.trim();
    if value.len() <= 10 {
        return "configured".to_string();
    }
    format!("{}...{}", &value[..6], &value[value.len() - 4..])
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
            raw_market: json!({ "orderPriceMinTickSize": 0.001 }),
            source_tag_ids: Vec::new(),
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

        let request =
            build_order_request(&decision, &market(), 5.0, 0.03).expect("request should build");

        assert_eq!(request.token_id, "yes-token");
        assert_eq!(request.side, TradeSide::Yes);
        assert_eq!(request.order_type, OrderType::Limit);
        // 0.4 * 1.03 = 0.412, rounded to the 0.001 tick.
        assert!((request.price - 0.412).abs() < 1e-9);
    }

    #[test]
    fn sell_no_uses_sell_direction_and_minimum_limit_price() {
        let decision = TradeDecision {
            action: TradeAction::SellNo,
            probability: 0.3,
            market_probability: Some(0.6),
            edge: Some(0.1),
            confidence: 0.9,
            reasoning: "exit losing NO position".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };

        let request =
            build_order_request(&decision, &market(), 7.0, 0.03).expect("request should build");

        assert_eq!(request.direction, OrderDirection::Sell);
        assert_eq!(request.token_id, "no-token");
        assert_eq!(request.side, TradeSide::No);
        assert_eq!(request.amount, 7.0);
        // 0.6 * 0.97 = 0.582, rounded to the 0.001 tick.
        assert!((request.price - 0.582).abs() < 1e-9);
    }

    #[test]
    fn decimal_from_f64_trims_trailing_zeros_to_tick_precision() {
        // Regression: "{:.6}" made every price 6 dp ("0.450000") → CLOB rejected it
        // on 0.01/0.0025 tick markets, blocking all orders. Trimmed form must carry
        // only the value's real precision.
        assert_eq!(decimal_from_f64(0.45, "p").unwrap().to_string(), "0.45");
        assert_eq!(decimal_from_f64(0.067, "p").unwrap().to_string(), "0.067");
        assert_eq!(decimal_from_f64(0.0675, "p").unwrap().to_string(), "0.0675");
        assert_eq!(decimal_from_f64(0.1, "p").unwrap().to_string(), "0.1");
    }

    #[test]
    fn clob_order_size_is_truncated_to_two_decimal_places() {
        // order_size_for_clob is only used for sell (exit) orders now — buys
        // go through Amount::usdc(...) on a market order instead (see
        // execute_live_order), which needs no pre-computed size.
        let request = OrderRequest {
            market_id: "market".to_string(),
            token_id: "token".to_string(),
            direction: OrderDirection::Sell,
            side: TradeSide::No,
            order_type: OrderType::Limit,
            price: 0.45,
            amount: 0.555,
        };

        let size = order_size_for_clob(&request).expect("size should be valid");
        assert_eq!(size.to_string(), "0.55");
    }

    #[test]
    fn clob_order_size_rejects_values_below_one_cent() {
        let request = OrderRequest {
            market_id: "market".to_string(),
            token_id: "token".to_string(),
            direction: OrderDirection::Sell,
            side: TradeSide::Yes,
            order_type: OrderType::Limit,
            price: 0.5,
            amount: 0.009,
        };

        let error = order_size_for_clob(&request).expect_err("sub-cent size should fail");
        assert!(error.to_string().contains("minimum precision"));
    }

    #[test]
    fn buy_price_rounds_to_market_tick_size_no_extra_decimals() {
        // Regression: a 0.01-tick market rejected 0.067 (3 decimals). The limit
        // price must round to the market's own tick and carry no float artifacts.
        let mut m = market();
        m.yes_price = Some(0.065);
        m.raw_market = json!({ "orderPriceMinTickSize": 0.01 });
        let decision = TradeDecision {
            action: TradeAction::BuyYes,
            probability: 0.88,
            market_probability: Some(0.065),
            edge: Some(0.8),
            confidence: 0.7,
            reasoning: "t".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let request = build_order_request(&decision, &m, 1.0, 0.03).expect("request should build");
        // 0.065 * 1.03 = 0.06695 -> nearest 0.01 = 0.07, exactly 2 decimals.
        assert!(
            (request.price - 0.07).abs() < 1e-9,
            "price was {}",
            request.price
        );
        let decimals = format!("{}", request.price)
            .split_once('.')
            .map(|(_, f)| f.trim_end_matches('0').len())
            .unwrap_or(0);
        assert!(decimals <= 2, "price {} exceeds 2 decimals", request.price);
    }

    #[test]
    fn missing_tick_field_defaults_to_coarse_tick() {
        let mut m = market();
        m.yes_price = Some(0.4);
        m.raw_market = json!({}); // no orderPriceMinTickSize -> DEFAULT_PRICE_TICK 0.01
        let decision = TradeDecision {
            action: TradeAction::BuyYes,
            probability: 0.7,
            market_probability: Some(0.4),
            edge: Some(0.3),
            confidence: 0.9,
            reasoning: "t".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let request = build_order_request(&decision, &m, 5.0, 0.03).expect("request should build");
        // 0.4 * 1.03 = 0.412 -> nearest 0.01 = 0.41.
        assert!(
            (request.price - 0.41).abs() < 1e-9,
            "price was {}",
            request.price
        );
    }

    #[test]
    fn exit_order_sells_fraction_of_held_position() {
        let position = PositionSnapshot {
            market_id: "market".to_string(),
            token_id: "yes-token".to_string(),
            side: TradeSide::Yes,
            size: 20.0,
            average_price: 0.5,
            current_price: 0.4,
            realized_pnl: 0.0,
            unrealized_pnl: -2.0,
            entry_held_side_probability: Some(0.65),
            entry_edge: Some(0.1),
            entry_decision_run_id: None,
            entry_source_tag_ids: Vec::new(),
        };

        let request =
            build_exit_order_request(&position, &market(), 0.5, 0.02).expect("exit should build");

        assert_eq!(request.direction, OrderDirection::Sell);
        assert_eq!(request.side, TradeSide::Yes);
        assert_eq!(request.token_id, "yes-token");
        assert_eq!(request.amount, 10.0);
        assert!((request.price - 0.392).abs() < 1e-9);
    }

    #[test]
    fn cleanup_builder_redeems_once_per_condition() {
        let positions = vec![
            account_position("0xcondition", "yes-token", "Yes", 3.0, true, false, false),
            account_position("0xcondition", "no-token", "No", 2.0, true, false, false),
        ];

        let requests = build_position_cleanup_requests(&positions);

        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].action, CleanupAction::Redeem);
        assert_eq!(requests[0].condition_id.as_deref(), Some("0xcondition"));
        assert_eq!(requests[0].token_ids.len(), 2);
        assert_eq!(requests[0].yes_size, 3.0);
        assert_eq!(requests[0].no_size, 2.0);
    }

    #[test]
    fn cleanup_builder_merges_matched_yes_no_sets() {
        let positions = vec![
            account_position("0xcondition", "yes-token", "Yes", 6.0, false, true, false),
            account_position("0xcondition", "no-token", "No", 4.0, false, true, false),
        ];

        let requests = build_position_cleanup_requests(&positions);

        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].action, CleanupAction::Merge);
        assert_eq!(requests[0].merge_amount, Some(4.0));
    }

    #[test]
    fn cleanup_builder_waits_for_closed_market_resolution() {
        let mut position =
            account_position("0xcondition", "yes-token", "Yes", 3.0, false, false, false);
        position.raw = json!({"closed": true});

        let requests = build_position_cleanup_requests(&[position]);

        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].action, CleanupAction::WaitForResolution);
    }

    #[tokio::test]
    async fn guarded_cleanup_engine_accepts_redeem_dry_run() {
        let mut requests = build_position_cleanup_requests(&[account_position(
            "0xcondition",
            "yes-token",
            "Yes",
            3.0,
            true,
            false,
            false,
        )]);
        let request = requests.remove(0);
        let engine = GuardedPositionCleanupEngine;

        let response = engine
            .execute(&request, &ExecutionMode::DryRun)
            .await
            .expect("dry-run cleanup should succeed");

        assert_eq!(response.status, CleanupStatus::DryRun);
        assert_eq!(response.action, CleanupAction::Redeem);
    }

    #[tokio::test]
    async fn live_execution_is_guarded() {
        let engine = GuardedTradeEngine;
        let risk = RiskResult::allowed("ok", "ok", RiskLimits::default());
        let request = OrderRequest {
            market_id: "market".to_string(),
            token_id: "token".to_string(),
            direction: OrderDirection::Buy,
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

    fn account_position(
        condition_id: &str,
        asset: &str,
        outcome: &str,
        size: f64,
        redeemable: bool,
        mergeable: bool,
        negative_risk: bool,
    ) -> AccountPositionSnapshot {
        AccountPositionSnapshot {
            proxy_wallet: Some("0x0000000000000000000000000000000000000001".to_string()),
            asset: Some(asset.to_string()),
            condition_id: Some(condition_id.to_string()),
            size,
            average_price: 0.4,
            initial_value: size * 0.4,
            current_price: 1.0,
            current_value: size,
            realized_pnl: 0.0,
            cash_pnl: 0.0,
            percent_pnl: None,
            total_bought: None,
            percent_realized_pnl: None,
            outcome: Some(outcome.to_string()),
            outcome_index: None,
            title: Some("Will X happen?".to_string()),
            slug: Some("x".to_string()),
            redeemable: Some(redeemable),
            mergeable: Some(mergeable),
            negative_risk: Some(negative_risk),
            raw: json!({}),
        }
    }
}
