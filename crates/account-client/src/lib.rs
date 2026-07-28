use anyhow::{anyhow, Context, Result};
use async_trait::async_trait;
use chrono::Utc;
use reqwest::Client;
use serde_json::Value;
use shared_types::{
    AccountIdentity, AccountPnlSnapshot, AccountPositionSnapshot, AccountSnapshot,
    AccountTradeSnapshot, PortfolioSnapshot, PositionSnapshot, TradeSide,
};
use std::collections::{HashMap, VecDeque};
use std::time::Duration;

const ACCOUNT_MAX_ATTEMPTS: usize = 3;

fn retry_delay(attempt: usize) -> Duration {
    Duration::from_millis(500 * attempt as u64)
}

/// GET with bounded retry/backoff on transient network errors, including
/// timeouts. Some deployments route this client through an SS proxy that can
/// drop a connection or add enough latency to time out; unlike the LLM pool,
/// there is no alternate backend to fail over to here, so retrying (even a
/// timeout) is the only recourse. A same-cycle retry is cheap and safe since
/// these are read-only calls. `make_request` builds a fresh request on each
/// attempt since a sent `RequestBuilder` can't be reused.
async fn get_with_retry<F>(make_request: F) -> Result<reqwest::Response, reqwest::Error>
where
    F: Fn() -> reqwest::RequestBuilder,
{
    for attempt in 1..=ACCOUNT_MAX_ATTEMPTS {
        match make_request().send().await {
            Ok(response) => return Ok(response),
            Err(error) if attempt < ACCOUNT_MAX_ATTEMPTS => {
                tracing::warn!(
                    attempt,
                    max_attempts = ACCOUNT_MAX_ATTEMPTS,
                    error = %error.without_url(),
                    "Polymarket Data API call failed; retrying"
                );
                tokio::time::sleep(retry_delay(attempt)).await;
                continue;
            }
            Err(error) => return Err(error),
        }
    }
    unreachable!("loop always returns on its final iteration")
}

#[async_trait]
pub trait AccountStateProvider: Send + Sync {
    async fn load_account_snapshot(
        &self,
        identity: &AccountIdentity,
        position_size_threshold: f64,
        max_positions: usize,
        max_trades: usize,
    ) -> Result<AccountSnapshot>;
}

#[derive(Clone)]
pub struct PolymarketDataAccountClient {
    client: Client,
    base_url: String,
}

impl PolymarketDataAccountClient {
    pub fn new(base_url: impl Into<String>, timeout: Duration, bypass_proxy: bool) -> Result<Self> {
        // Pooled idle connections don't survive a flaky SOCKS5 proxy silently
        // dropping them; force a fresh connection per request rather than
        // reusing one that may have gone stale (seen as "broken pipe").
        let mut builder = Client::builder().timeout(timeout).pool_max_idle_per_host(0);
        if bypass_proxy {
            builder = builder.no_proxy();
        }
        let client = builder
            .build()
            .context("failed to build Polymarket Data API HTTP client")?;

        Ok(Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
        })
    }

    async fn fetch_positions(
        &self,
        user_address: &str,
        position_size_threshold: f64,
        max_positions: usize,
    ) -> Result<Vec<AccountPositionSnapshot>> {
        let mut positions = Vec::new();
        let mut offset = 0usize;
        let mut reached_end = false;

        while positions.len() < max_positions {
            let limit = (max_positions - positions.len()).min(50);
            if limit == 0 {
                break;
            }

            let url = format!("{}/positions", self.base_url);
            tracing::debug!(
                url = %url,
                user_address = %redact_address_for_log(user_address),
                limit = limit,
                offset = offset,
                "calling Polymarket Data API positions"
            );
            let response = get_with_retry(|| {
                self.client.get(&url).query(&[
                    ("user", user_address),
                    ("sizeThreshold", &position_size_threshold.to_string()),
                    ("limit", &limit.to_string()),
                    ("offset", &offset.to_string()),
                ])
            })
            .await
            .map_err(|error| {
                reqwest_error_without_url(error, "failed to call Polymarket Data API positions")
            })?;
            let status = response.status();
            let body: Value = response
                .error_for_status()
                .map_err(|error| {
                    reqwest_error_without_url(
                        error,
                        &format!("Polymarket Data API positions returned status {status}"),
                    )
                })?
                .json()
                .await
                .map_err(|error| {
                    reqwest_error_without_url(
                        error,
                        "failed to decode Polymarket Data API positions response",
                    )
                })?;
            let batch = value_array(&body)
                .into_iter()
                .map(parse_position)
                .collect::<Vec<_>>();
            let batch_len = batch.len();
            positions.extend(batch);

            if batch_len < limit {
                reached_end = true;
                break;
            }
            offset += batch_len;
        }

        // If we stopped because we hit the max_positions cap rather than the end
        // of the data, more open positions may exist that we did not load, which
        // would understate exposure in the risk checks. Surface this loudly.
        if !reached_end && positions.len() >= max_positions {
            tracing::warn!(
                user_address = %user_address,
                max_positions = max_positions,
                loaded = positions.len(),
                "position sync hit the max_positions cap with a full final page; open exposure may be understated"
            );
        }

        Ok(positions)
    }

    /// Fetches recent account activity from Polymarket's `/activity` endpoint,
    /// which (unlike `/trades`) includes both order-book fills ("TRADE") and
    /// post-resolution conditional-token redemptions ("REDEEM"). Realized P&L
    /// reconstruction needs both: a position closed by an active sell shows up
    /// as a TRADE, but a position held to market resolution and redeemed only
    /// ever appears as a REDEEM — `/trades` alone silently drops that case.
    async fn fetch_trades(
        &self,
        user_address: &str,
        max_trades: usize,
    ) -> Result<Vec<AccountTradeSnapshot>> {
        let mut trades = Vec::new();
        let mut offset = 0usize;

        while trades.len() < max_trades {
            let limit = (max_trades - trades.len()).min(50);
            if limit == 0 {
                break;
            }

            let url = format!("{}/activity", self.base_url);
            tracing::debug!(
                url = %url,
                user_address = %redact_address_for_log(user_address),
                limit = limit,
                offset = offset,
                "calling Polymarket Data API activity"
            );
            let response = get_with_retry(|| {
                self.client.get(&url).query(&[
                    ("user", user_address),
                    ("limit", &limit.to_string()),
                    ("offset", &offset.to_string()),
                ])
            })
            .await
            .map_err(|error| {
                reqwest_error_without_url(error, "failed to call Polymarket Data API activity")
            })?;
            let status = response.status();
            let body: Value = response
                .error_for_status()
                .map_err(|error| {
                    reqwest_error_without_url(
                        error,
                        &format!("Polymarket Data API activity returned status {status}"),
                    )
                })?
                .json()
                .await
                .map_err(|error| {
                    reqwest_error_without_url(
                        error,
                        "failed to decode Polymarket Data API activity response",
                    )
                })?;
            let raw_entries = value_array(&body);
            // `batch_len`/`offset` must track the raw page size, not the
            // filtered count below — otherwise a page full of activity types
            // we don't parse (MERGE, SPLIT, ...) looks like "end of data" and
            // pagination stops early even though more pages remain.
            let raw_len = raw_entries.len();
            let batch = raw_entries
                .into_iter()
                .filter(|entry| {
                    // Ignore activity types this bot has no use for (e.g. MERGE,
                    // SPLIT, CONVERSION, REWARD) rather than mis-parsing them as
                    // trades; unrecognized types are dropped, not miscounted.
                    matches!(
                        read_string_any(entry, &["type"]).as_deref(),
                        Some("TRADE") | Some("REDEEM")
                    )
                })
                .map(parse_trade)
                .collect::<Vec<_>>();
            trades.extend(batch);

            if raw_len < limit {
                break;
            }
            offset += raw_len;
        }

        Ok(trades)
    }

    async fn fetch_total_value(&self, user_address: &str) -> Result<Option<f64>> {
        let url = format!("{}/value", self.base_url);
        tracing::debug!(
            url = %url,
            user_address = %redact_address_for_log(user_address),
            "calling Polymarket Data API account value"
        );
        let response = get_with_retry(|| self.client.get(&url).query(&[("user", user_address)]))
            .await
            .map_err(|error| {
                reqwest_error_without_url(error, "failed to call Polymarket Data API value")
            })?;
        let status = response.status();
        let body: Value = response
            .error_for_status()
            .map_err(|error| {
                reqwest_error_without_url(
                    error,
                    &format!("Polymarket Data API value returned status {status}"),
                )
            })?
            .json()
            .await
            .map_err(|error| {
                reqwest_error_without_url(
                    error,
                    "failed to decode Polymarket Data API value response",
                )
            })?;

        Ok(parse_total_value(&body))
    }
}

#[async_trait]
impl AccountStateProvider for PolymarketDataAccountClient {
    async fn load_account_snapshot(
        &self,
        identity: &AccountIdentity,
        position_size_threshold: f64,
        max_positions: usize,
        max_trades: usize,
    ) -> Result<AccountSnapshot> {
        let user_address = identity
            .account_key()
            .ok_or_else(|| anyhow!("Polymarket account address is not configured"))?;
        let positions = self
            .fetch_positions(user_address, position_size_threshold, max_positions)
            .await?;
        let recent_trades = self.fetch_trades(user_address, max_trades).await?;
        let total_value = self.fetch_total_value(user_address).await.unwrap_or_else(|error| {
            tracing::warn!(error = %error, "Polymarket Data API value call failed; falling back to positions currentValue sum");
            None
        });
        // Reconciliation alert: the account's reported total value should be in
        // the neighborhood of the summed position values we loaded. A large
        // divergence suggests an incomplete position read (understated exposure)
        // or an unexpected API shape. This is a non-fatal signal.
        if let Some(reported_total) = total_value {
            let summed_position_value: f64 = positions
                .iter()
                .map(|position| position.current_value)
                .sum();
            let tolerance = reported_total.abs().max(1.0) * 0.05;
            if (reported_total - summed_position_value).abs() > tolerance {
                tracing::warn!(
                    reported_total_value = reported_total,
                    summed_position_value = summed_position_value,
                    "account /value disagrees with summed position value beyond 5% tolerance; portfolio state may be incomplete"
                );
            }
        }
        let portfolio_snapshot = portfolio_from_positions(&positions);
        let pnl_snapshot = pnl_from_account_state(
            identity,
            &positions,
            &recent_trades,
            total_value.unwrap_or(portfolio_snapshot.total_exposure),
        );

        Ok(AccountSnapshot {
            identity: identity.clone(),
            fetched_at: Utc::now(),
            positions,
            recent_trades,
            pnl_snapshot,
            portfolio_snapshot,
        })
    }
}

fn value_array(value: &Value) -> Vec<Value> {
    if let Some(array) = value.as_array() {
        return array.clone();
    }

    value
        .get("data")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn redact_address_for_log(value: &str) -> String {
    let value = value.trim();
    if value.len() <= 10 {
        return "configured".to_string();
    }
    format!("{}...{}", &value[..6], &value[value.len() - 4..])
}

fn reqwest_error_without_url(error: reqwest::Error, context: &str) -> anyhow::Error {
    let sanitized = error.without_url();
    let mut detail = sanitized.to_string();
    let mut source = std::error::Error::source(&sanitized);
    while let Some(err) = source {
        detail.push_str(": ");
        detail.push_str(&err.to_string());
        source = err.source();
    }
    anyhow!("{context}: {detail}")
}

fn parse_position(value: Value) -> AccountPositionSnapshot {
    AccountPositionSnapshot {
        proxy_wallet: read_string_any(&value, &["proxyWallet", "proxy_wallet"]),
        asset: read_string_any(&value, &["asset", "tokenId", "token_id"]),
        condition_id: read_string_any(&value, &["conditionId", "condition_id"]),
        size: read_number_any(&value, &["size"]).unwrap_or_default(),
        average_price: read_number_any(&value, &["avgPrice", "averagePrice", "average_price"])
            .unwrap_or_default(),
        initial_value: read_number_any(&value, &["initialValue", "initial_value"])
            .unwrap_or_default(),
        current_price: read_number_any(&value, &["curPrice", "currentPrice", "current_price"])
            .unwrap_or_default(),
        current_value: read_number_any(&value, &["currentValue", "current_value"])
            .unwrap_or_default(),
        realized_pnl: read_number_any(&value, &["realizedPnl", "realized_pnl"]).unwrap_or_default(),
        cash_pnl: read_number_any(&value, &["cashPnl", "cash_pnl"]).unwrap_or_default(),
        percent_pnl: read_number_any(&value, &["percentPnl", "percent_pnl"]),
        total_bought: read_number_any(&value, &["totalBought", "total_bought"]),
        percent_realized_pnl: read_number_any(
            &value,
            &["percentRealizedPnl", "percent_realized_pnl"],
        ),
        outcome: read_string_any(&value, &["outcome"]),
        outcome_index: read_i64_any(&value, &["outcomeIndex", "outcome_index"]),
        title: read_string_any(&value, &["title"]),
        slug: read_string_any(&value, &["slug"]),
        redeemable: read_bool_any(&value, &["redeemable"]),
        mergeable: read_bool_any(&value, &["mergeable"]),
        negative_risk: read_bool_any(&value, &["negativeRisk", "negative_risk"]),
        raw: value,
    }
}

fn parse_trade(value: Value) -> AccountTradeSnapshot {
    let event_type = read_string_any(&value, &["type"]);
    let size = read_number_any(&value, &["size"]);
    // Prefer usdcSize/size (actual cash moved) over the raw `price` field:
    // `price` is the quoted CLOB execution price and excludes fees, while
    // `usdcSize` is the real net proceeds/cost including them — using raw
    // `price` for both legs of a round trip understates cost and overstates
    // realized gain by the fee amount. REDEEM activity has no CLOB fill at
    // all and reports `price: 0` verbatim, so usdcSize/size (typically 1.0
    // for a winning redemption) is the only real value available there.
    let usdc_size = read_number_any(&value, &["usdcSize", "usdc_size"]);
    let price = match (usdc_size, size) {
        (Some(usdc), Some(sz)) if sz > 0.0 => Some(usdc / sz),
        _ => read_number_any(&value, &["price"]),
    };

    AccountTradeSnapshot {
        proxy_wallet: read_string_any(&value, &["proxyWallet", "proxy_wallet"]),
        side: read_string_any(&value, &["side"]),
        asset: read_string_any(&value, &["asset", "tokenId", "token_id"]),
        condition_id: read_string_any(&value, &["conditionId", "condition_id"]),
        size,
        price,
        timestamp: read_i64_any(&value, &["timestamp"]),
        title: read_string_any(&value, &["title"]),
        slug: read_string_any(&value, &["slug"]),
        outcome: read_string_any(&value, &["outcome"]),
        transaction_hash: read_string_any(
            &value,
            &["transactionHash", "transaction_hash", "txHash"],
        ),
        event_type,
        raw: value,
    }
}

fn portfolio_from_positions(positions: &[AccountPositionSnapshot]) -> PortfolioSnapshot {
    let mapped_positions = positions
        .iter()
        .filter(|position| !position_releases_open_market_slot(position))
        .filter_map(|position| {
            let side = side_from_position(position)?;
            let market_id = position
                .condition_id
                .clone()
                .or_else(|| position.slug.clone())
                .unwrap_or_else(|| "unknown-market".to_string());
            let token_id = position
                .asset
                .clone()
                .unwrap_or_else(|| "unknown-token".to_string());
            Some(PositionSnapshot {
                market_id,
                token_id,
                side,
                size: position.size,
                average_price: position.average_price,
                current_price: position.current_price,
                realized_pnl: position.realized_pnl,
                unrealized_pnl: position.cash_pnl,
                entry_held_side_probability: None,
                entry_edge: None,
                entry_decision_run_id: None,
                entry_source_tag_ids: Vec::new(),
            })
        })
        .collect::<Vec<_>>();
    let total_exposure = mapped_positions
        .iter()
        .map(PositionSnapshot::exposure)
        .sum::<f64>();

    PortfolioSnapshot {
        positions: mapped_positions,
        total_exposure,
        daily_realized_pnl: 0.0,
        updated_at: Some(Utc::now()),
    }
}

fn position_releases_open_market_slot(position: &AccountPositionSnapshot) -> bool {
    position.redeemable == Some(true)
        || position.mergeable == Some(true)
        || position_market_is_closed_or_expired(position)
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
    chrono::DateTime::parse_from_rfc3339(&end_date)
        .map(|end_date| end_date.with_timezone(&Utc) <= Utc::now())
        .unwrap_or(false)
}

/// Reconstruct realized P&L from full account activity via per-market FIFO
/// lot matching, keyed by condition_id. Polymarket's `/positions` endpoint
/// (and its `realizedPnl` field) only covers currently-held (size > 0)
/// positions, so a fully-exited position's realized gain/loss silently
/// disappears the moment it drops out of that response. Account activity has
/// no such blind spot — every fill and redemption is permanent — so this is
/// computed fresh from `recent_trades` on every sync rather than carried
/// forward as separate persisted state.
///
/// Grouped by condition_id alone, not (condition_id, asset): a "REDEEM" event
/// closes out whichever outcome token was actually held, but doesn't report
/// which asset that was (Polymarket leaves `asset` empty on REDEEM), so lots
/// can't be split by asset within a market. In practice this bot only ever
/// holds one side of a given market at a time, so a single per-condition_id
/// ledger is both sufficient and correct.
fn realized_pnl_from_trade_history(trades: &[AccountTradeSnapshot]) -> f64 {
    let mut by_market: HashMap<String, Vec<&AccountTradeSnapshot>> = HashMap::new();
    for trade in trades {
        let Some(condition_id) = trade.condition_id.clone() else {
            continue;
        };
        by_market.entry(condition_id).or_default().push(trade);
    }

    let mut realized_total = 0.0;
    for mut market_trades in by_market.into_values() {
        // `/activity` is paginated newest-first; sort ascending so FIFO
        // matching replays fills/redemptions in the order they happened.
        market_trades.sort_by_key(|trade| trade.timestamp.unwrap_or(0));
        let mut open_lots: VecDeque<(f64, f64)> = VecDeque::new(); // (remaining_size, price)
        for trade in market_trades {
            let (Some(size), Some(price)) = (trade.size, trade.price) else {
                continue;
            };
            if size <= 0.0 {
                continue;
            }
            let is_closing_event = trade.event_type.as_deref() == Some("REDEEM")
                || trade
                    .side
                    .as_deref()
                    .map(str::to_ascii_uppercase)
                    .as_deref()
                    == Some("SELL");
            let is_opening_event = trade.event_type.as_deref() != Some("REDEEM")
                && trade
                    .side
                    .as_deref()
                    .map(str::to_ascii_uppercase)
                    .as_deref()
                    == Some("BUY");
            if is_opening_event {
                open_lots.push_back((size, price));
            } else if is_closing_event {
                let mut remaining_to_match = size;
                while remaining_to_match > 0.0 {
                    let Some(&mut (lot_size, lot_price)) = open_lots.front_mut() else {
                        // Closed more than this activity window ever recorded
                        // buying (history truncated by max_trades_per_sync,
                        // or a pre-existing position) — nothing left to
                        // attribute the remainder against.
                        break;
                    };
                    let matched = remaining_to_match.min(lot_size);
                    realized_total += (price - lot_price) * matched;
                    remaining_to_match -= matched;
                    let leftover = lot_size - matched;
                    if leftover <= 0.0 {
                        open_lots.pop_front();
                    } else {
                        open_lots.front_mut().unwrap().0 = leftover;
                    }
                }
            }
        }
    }
    realized_total
}

fn pnl_from_account_state(
    identity: &AccountIdentity,
    positions: &[AccountPositionSnapshot],
    recent_trades: &[AccountTradeSnapshot],
    total_position_value: f64,
) -> AccountPnlSnapshot {
    let initial_position_value = positions
        .iter()
        .map(|position| {
            if position.initial_value > 0.0 {
                position.initial_value
            } else {
                position.size * position.average_price
            }
        })
        .sum::<f64>();
    let unrealized_cash_pnl = positions
        .iter()
        .map(|position| position.cash_pnl)
        .sum::<f64>();
    let realized_pnl = realized_pnl_from_trade_history(recent_trades);
    let total_bought = positions
        .iter()
        .filter_map(|position| position.total_bought)
        .sum::<f64>();
    // Excludes REDEEM entries: a redemption is a resolution payout, not
    // trading volume, so folding it in here would inflate this stat with
    // numbers that don't represent actual buy/sell activity.
    let recent_trade_notional = recent_trades
        .iter()
        .filter(|trade| trade.event_type.as_deref() != Some("REDEEM"))
        .map(|trade| trade.size.unwrap_or_default() * trade.price.unwrap_or_default())
        .sum::<f64>();

    AccountPnlSnapshot {
        identity: identity.clone(),
        sampled_at: Utc::now(),
        total_position_value,
        initial_position_value,
        unrealized_cash_pnl,
        realized_pnl,
        total_pnl: unrealized_cash_pnl + realized_pnl,
        total_bought,
        open_position_count: positions
            .iter()
            .filter(|position| position.size > 0.0)
            .count(),
        recent_trade_count: recent_trades.len(),
        recent_trade_notional,
    }
}

fn side_from_position(position: &AccountPositionSnapshot) -> Option<TradeSide> {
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

fn read_string_any(value: &Value, fields: &[&str]) -> Option<String> {
    fields.iter().find_map(|field| {
        value.get(field).and_then(|inner| {
            inner
                .as_str()
                .map(ToString::to_string)
                .or_else(|| inner.as_i64().map(|number| number.to_string()))
                .or_else(|| inner.as_u64().map(|number| number.to_string()))
        })
    })
}

fn read_number_any(value: &Value, fields: &[&str]) -> Option<f64> {
    fields
        .iter()
        .find_map(|field| value.get(field).and_then(parse_number))
}

fn read_i64_any(value: &Value, fields: &[&str]) -> Option<i64> {
    fields.iter().find_map(|field| {
        value.get(field).and_then(|inner| {
            inner
                .as_i64()
                .or_else(|| inner.as_u64().and_then(|number| i64::try_from(number).ok()))
                .or_else(|| inner.as_str().and_then(|text| text.parse::<i64>().ok()))
        })
    })
}

fn read_bool_any(value: &Value, fields: &[&str]) -> Option<bool> {
    fields.iter().find_map(|field| {
        value.get(field).and_then(|inner| {
            inner.as_bool().or_else(|| {
                inner
                    .as_str()
                    .and_then(|text| match text.to_ascii_lowercase().as_str() {
                        "1" | "true" | "yes" => Some(true),
                        "0" | "false" | "no" => Some(false),
                        _ => None,
                    })
            })
        })
    })
}

fn parse_number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|text| text.parse::<f64>().ok()))
}

fn parse_total_value(value: &Value) -> Option<f64> {
    parse_number(value).or_else(|| {
        read_number_any(
            value,
            &[
                "value",
                "totalValue",
                "total_value",
                "currentValue",
                "current_value",
            ],
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn loads_positions_and_trades_into_account_snapshot() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/positions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "proxyWallet": "0xabc",
                    "conditionId": "0xcondition",
                    "asset": "yes-token",
                    "outcome": "Yes",
                    "size": 10.0,
                    "avgPrice": 0.4,
                    "curPrice": 0.5,
                    "currentValue": 5.0,
                    "cashPnl": 1.0,
                    "realizedPnl": 0.0,
                    "title": "Will X happen?"
                }
            ])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/activity"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "proxyWallet": "0xabc",
                    "conditionId": "0xcondition",
                    "asset": "yes-token",
                    "outcome": "Yes",
                    "type": "TRADE",
                    "side": "BUY",
                    "size": 10.0,
                    "price": 0.4,
                    "transactionHash": "0xtx"
                }
            ])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/value"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": 5.0})))
            .mount(&server)
            .await;

        let client =
            PolymarketDataAccountClient::new(server.uri(), Duration::from_secs(5), true).unwrap();
        let snapshot = client
            .load_account_snapshot(
                &AccountIdentity {
                    user_address: Some("0xabc".to_string()),
                    funder_address: None,
                },
                0.0,
                10,
                10,
            )
            .await
            .expect("snapshot should load");

        assert_eq!(snapshot.positions.len(), 1);
        assert_eq!(snapshot.recent_trades.len(), 1);
        assert_eq!(snapshot.pnl_snapshot.total_position_value, 5.0);
        assert_eq!(snapshot.pnl_snapshot.total_pnl, 1.0);
        assert_eq!(
            snapshot.portfolio_snapshot.positions[0].market_id,
            "0xcondition"
        );
        assert_eq!(
            snapshot.portfolio_snapshot.positions[0].side,
            TradeSide::Yes
        );
    }

    #[tokio::test]
    async fn cleanup_positions_do_not_consume_open_market_slots() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/positions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "conditionId": "0xactive",
                    "asset": "active-yes-token",
                    "outcome": "Yes",
                    "size": 10.0,
                    "avgPrice": 0.4,
                    "curPrice": 0.5,
                    "currentValue": 5.0,
                    "cashPnl": 1.0,
                    "realizedPnl": 0.0,
                    "title": "Active market"
                },
                {
                    "conditionId": "0xresolved",
                    "asset": "resolved-yes-token",
                    "outcome": "Yes",
                    "size": 8.0,
                    "avgPrice": 0.6,
                    "curPrice": 1.0,
                    "currentValue": 8.0,
                    "cashPnl": 3.2,
                    "realizedPnl": 0.0,
                    "redeemable": true,
                    "title": "Resolved market"
                },
                {
                    "conditionId": "0xmergeable",
                    "asset": "mergeable-no-token",
                    "outcome": "No",
                    "size": 4.0,
                    "avgPrice": 0.2,
                    "curPrice": 0.5,
                    "currentValue": 2.0,
                    "cashPnl": 1.2,
                    "realizedPnl": 0.0,
                    "mergeable": true,
                    "title": "Mergeable market"
                },
                {
                    "conditionId": "0xclosed",
                    "asset": "closed-no-token",
                    "outcome": "No",
                    "size": 3.0,
                    "avgPrice": 0.3,
                    "curPrice": 0.0,
                    "currentValue": 0.0,
                    "cashPnl": -0.9,
                    "realizedPnl": 0.0,
                    "closed": true,
                    "title": "Closed market"
                }
            ])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/activity"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/value"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": 15.0})))
            .mount(&server)
            .await;

        let client =
            PolymarketDataAccountClient::new(server.uri(), Duration::from_secs(5), true).unwrap();
        let snapshot = client
            .load_account_snapshot(
                &AccountIdentity {
                    user_address: Some("0xabc".to_string()),
                    funder_address: None,
                },
                0.0,
                10,
                10,
            )
            .await
            .expect("snapshot should load");

        assert_eq!(snapshot.positions.len(), 4);
        assert_eq!(snapshot.portfolio_snapshot.positions.len(), 1);
        assert_eq!(
            snapshot.portfolio_snapshot.positions[0].market_id,
            "0xactive"
        );
        assert_eq!(snapshot.portfolio_snapshot.open_market_count(), 1);
    }

    #[tokio::test]
    async fn realized_pnl_survives_a_fully_closed_position() {
        // Mirrors a real fill pair: bought 1.960783 @ 0.5099998317 (~$1.00 cost),
        // later sold all of it @ 0.69 (~$1.3524 proceeds) — a real ~$0.3524
        // realized gain. `/positions` no longer returns this market at all once
        // it is fully exited, so `positions` here is empty; the fix must still
        // surface the gain via trade-history reconciliation.
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/positions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/activity"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "conditionId": "0xiran",
                    "asset": "iran-yes-token",
                    "outcome": "Yes",
                    "type": "TRADE",
                    "side": "SELL",
                    "size": 1.96,
                    "price": 0.69,
                    "timestamp": 1783999709,
                    "transactionHash": "0xsell"
                },
                {
                    "conditionId": "0xiran",
                    "asset": "iran-yes-token",
                    "outcome": "Yes",
                    "type": "TRADE",
                    "side": "BUY",
                    "size": 1.960783,
                    "price": 0.5099998317,
                    "timestamp": 1783964288,
                    "transactionHash": "0xbuy"
                }
            ])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/value"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": 0.0})))
            .mount(&server)
            .await;

        let client =
            PolymarketDataAccountClient::new(server.uri(), Duration::from_secs(5), true).unwrap();
        let snapshot = client
            .load_account_snapshot(
                &AccountIdentity {
                    user_address: Some("0xabc".to_string()),
                    funder_address: None,
                },
                0.0,
                10,
                10,
            )
            .await
            .expect("snapshot should load");

        assert_eq!(snapshot.positions.len(), 0);
        assert!((snapshot.pnl_snapshot.realized_pnl - 0.3524).abs() < 1e-3);
        assert!((snapshot.pnl_snapshot.total_pnl - 0.3524).abs() < 1e-3);
    }

    #[tokio::test]
    async fn realized_pnl_includes_a_post_resolution_redemption() {
        // Mirrors the real Dynamo Kyiv redemption: bought 2.222221 @ 0.4499997975
        // (~$1.0275 cost) as a plain CLOB BUY, then the market resolved in our
        // favor and the position was closed via a REDEEM event (no SELL order
        // was ever placed) paying out $2.222221 — a real ~$1.1947 realized gain
        // that `/trades` alone would never see, since REDEEM only appears in
        // `/activity`.
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/positions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/activity"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {
                    "conditionId": "0xdynamo-win",
                    "asset": "",
                    "outcome": "",
                    "type": "REDEEM",
                    "side": "",
                    "size": 2.222221,
                    "usdcSize": 2.222221,
                    "price": 0,
                    "timestamp": 1784245007,
                    "transactionHash": "0xredeem"
                },
                {
                    "conditionId": "0xdynamo-win",
                    "asset": "dynamo-no-token",
                    "outcome": "No",
                    "type": "TRADE",
                    "side": "BUY",
                    "size": 2.222221,
                    "usdcSize": 1.027489,
                    "price": 0.4499997975,
                    "timestamp": 1784133344,
                    "transactionHash": "0xbuy"
                }
            ])))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/value"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": 0.0})))
            .mount(&server)
            .await;

        let client =
            PolymarketDataAccountClient::new(server.uri(), Duration::from_secs(5), true).unwrap();
        let snapshot = client
            .load_account_snapshot(
                &AccountIdentity {
                    user_address: Some("0xabc".to_string()),
                    funder_address: None,
                },
                0.0,
                10,
                10,
            )
            .await
            .expect("snapshot should load");

        assert_eq!(snapshot.positions.len(), 0);
        assert!((snapshot.pnl_snapshot.realized_pnl - 1.194732).abs() < 1e-3);
        // The REDEEM payout must not be counted as trading notional — only the
        // BUY leg (its real cash cost, $1.027489) should contribute.
        assert!((snapshot.pnl_snapshot.recent_trade_notional - 1.027489).abs() < 1e-6);
    }

    #[test]
    fn realized_pnl_from_trade_history_matches_partial_fifo_fills() {
        let trades = vec![
            AccountTradeSnapshot {
                proxy_wallet: None,
                side: Some("buy".to_string()),
                asset: Some("token".to_string()),
                condition_id: Some("0xmarket".to_string()),
                size: Some(5.0),
                price: Some(0.4),
                timestamp: Some(1),
                title: None,
                slug: None,
                outcome: None,
                transaction_hash: None,
                event_type: None,
                raw: Value::Null,
            },
            AccountTradeSnapshot {
                proxy_wallet: None,
                side: Some("BUY".to_string()),
                asset: Some("token".to_string()),
                condition_id: Some("0xmarket".to_string()),
                size: Some(5.0),
                price: Some(0.6),
                timestamp: Some(2),
                title: None,
                slug: None,
                outcome: None,
                transaction_hash: None,
                event_type: None,
                raw: Value::Null,
            },
            AccountTradeSnapshot {
                proxy_wallet: None,
                side: Some("SELL".to_string()),
                asset: Some("token".to_string()),
                condition_id: Some("0xmarket".to_string()),
                size: Some(6.0),
                price: Some(0.8),
                timestamp: Some(3),
                title: None,
                slug: None,
                outcome: None,
                transaction_hash: None,
                event_type: None,
                raw: Value::Null,
            },
        ];

        // FIFO: first 5 sold against the 0.4 lot (+0.4*5=2.0), next 1 against
        // the 0.6 lot (+0.2*1=0.2) => 2.2 total realized; one lot of 4 @ 0.6
        // remains open (unrealized, not counted here).
        let realized = realized_pnl_from_trade_history(&trades);
        assert!((realized - 2.2).abs() < 1e-9);
    }
}
