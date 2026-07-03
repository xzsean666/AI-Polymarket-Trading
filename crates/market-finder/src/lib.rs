use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde_json::Value;
use shared_types::MarketCandidate;
use std::collections::BTreeSet;
use std::time::Duration;

const GAMMA_MAX_ATTEMPTS: usize = 3;
/// Upper bound on a Gamma search response body to avoid unbounded memory use.
const MAX_GAMMA_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

#[async_trait]
pub trait MarketFinder: Send + Sync {
    async fn find_markets(
        &self,
        question: &str,
        search_terms: &[String],
    ) -> Result<Vec<MarketCandidate>>;
}

#[derive(Clone)]
pub struct GammaMarketFinder {
    client: Client,
    base_url: String,
    public_search_path: String,
    market_limit: usize,
}

impl GammaMarketFinder {
    pub fn new(
        base_url: impl Into<String>,
        public_search_path: impl Into<String>,
        timeout: Duration,
        market_limit: usize,
    ) -> Result<Self> {
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .context("failed to build Polymarket Gamma HTTP client")?;

        Ok(Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            public_search_path: public_search_path.into(),
            market_limit,
        })
    }
}

#[async_trait]
impl MarketFinder for GammaMarketFinder {
    async fn find_markets(
        &self,
        question: &str,
        search_terms: &[String],
    ) -> Result<Vec<MarketCandidate>> {
        let mut queries = vec![question.to_string()];
        if !search_terms.is_empty() {
            let keyword_query = search_terms
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            if keyword_query != question {
                queries.push(keyword_query);
            }
        }

        tracing::debug!(
            question_len = question.len(),
            query_count = queries.len(),
            search_terms = ?search_terms,
            "starting Polymarket market discovery"
        );

        for (index, query) in queries.into_iter().enumerate() {
            tracing::debug!(
                query_index = index + 1,
                query = %query,
                "Polymarket market search attempt started"
            );
            let candidates = self.search_once(question, &query).await?;
            tracing::debug!(
                query_index = index + 1,
                query = %query,
                candidate_count = candidates.len(),
                top_market_id = candidates.first().map(|candidate| candidate.market_id.as_str()).unwrap_or("none"),
                top_match_score = candidates.first().map(|candidate| candidate.match_score),
                "Polymarket market search attempt completed"
            );
            if !candidates.is_empty() {
                return Ok(candidates);
            }
        }

        tracing::debug!("Polymarket market discovery returned no candidates");
        Ok(Vec::new())
    }
}

impl GammaMarketFinder {
    async fn search_once(&self, question: &str, query: &str) -> Result<Vec<MarketCandidate>> {
        let url = format!("{}{}", self.base_url, self.public_search_path);
        let limit = self.market_limit.to_string();
        tracing::debug!(
            url = %url,
            query = %query,
            limit = self.market_limit,
            "calling Polymarket public search"
        );
        let bytes = self.get_with_retry(&url, query, limit.as_str()).await?;
        let response: Value = serde_json::from_slice(&bytes)
            .context("failed to decode Polymarket public search response")?;

        let candidates = parse_public_search_markets(question, &response, self.market_limit);
        tracing::debug!(
            query = %query,
            candidate_count = candidates.len(),
            "Polymarket public search response decoded"
        );

        Ok(candidates)
    }

    /// GET the Gamma search endpoint with bounded retry/backoff on transient
    /// network errors and retriable statuses (5xx/429), returning capped bytes.
    async fn get_with_retry(&self, url: &str, query: &str, limit: &str) -> Result<Vec<u8>> {
        for attempt in 1..=GAMMA_MAX_ATTEMPTS {
            let response = match self
                .client
                .get(url)
                .query(&[("q", query), ("limit", limit)])
                .send()
                .await
            {
                Ok(response) => response,
                Err(error) if attempt < GAMMA_MAX_ATTEMPTS => {
                    tracing::warn!(url = %url, query = %query, attempt, error = %error, "Polymarket public search failed; retrying");
                    tokio::time::sleep(retry_delay(attempt)).await;
                    continue;
                }
                Err(error) => return Err(error).context("failed to call Polymarket public search"),
            };

            let status = response.status();
            tracing::debug!(url = %url, query = %query, status = %status, "Polymarket public search HTTP response received");
            if (status.is_server_error() || status.as_u16() == 429) && attempt < GAMMA_MAX_ATTEMPTS
            {
                tracing::warn!(url = %url, query = %query, attempt, status = %status, "Polymarket public search returned retriable status; retrying");
                tokio::time::sleep(retry_delay(attempt)).await;
                continue;
            }

            let response = response
                .error_for_status()
                .context("Polymarket public search returned an error status")?;
            return read_capped_body(response, MAX_GAMMA_RESPONSE_BYTES)
                .await
                .context("failed to read Polymarket public search response");
        }
        bail!("Polymarket public search did not return a response after retries")
    }
}

fn retry_delay(attempt: usize) -> Duration {
    Duration::from_millis(500 * attempt as u64)
}

/// Read a response body into memory, aborting if it exceeds `max_bytes`.
async fn read_capped_body(response: reqwest::Response, max_bytes: usize) -> Result<Vec<u8>> {
    if let Some(len) = response.content_length() {
        if len as usize > max_bytes {
            bail!("response body of {len} bytes exceeds cap of {max_bytes} bytes");
        }
    }
    let mut response = response;
    let mut buffer = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .context("failed to read response body chunk")?
    {
        if buffer.len() + chunk.len() > max_bytes {
            bail!("response body exceeded cap of {max_bytes} bytes");
        }
        buffer.extend_from_slice(&chunk);
    }
    Ok(buffer)
}

fn parse_public_search_markets(
    question: &str,
    response: &Value,
    limit: usize,
) -> Vec<MarketCandidate> {
    let mut candidates = Vec::new();

    if let Some(events) = response.get("events").and_then(Value::as_array) {
        for event in events {
            if let Some(markets) = event.get("markets").and_then(Value::as_array) {
                for market in markets {
                    if let Some(candidate) = parse_market(question, market) {
                        candidates.push(candidate);
                    }
                }
            }
        }
    }

    if candidates.is_empty() {
        if let Some(markets) = response.get("markets").and_then(Value::as_array) {
            for market in markets {
                if let Some(candidate) = parse_market(question, market) {
                    candidates.push(candidate);
                }
            }
        }
    }

    candidates.sort_by(|left, right| {
        right
            .match_score
            .partial_cmp(&left.match_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                right
                    .liquidity
                    .partial_cmp(&left.liquidity)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });
    candidates.truncate(limit);
    candidates
}

fn parse_market(question: &str, raw_market: &Value) -> Option<MarketCandidate> {
    let market_id = read_string(raw_market, "id")?;
    let market_question = read_string(raw_market, "question")?;
    let active = raw_market
        .get("active")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let closed = raw_market
        .get("closed")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    let clob_token_ids = parse_string_array(raw_market.get("clobTokenIds"));
    let outcome_prices = parse_number_array(raw_market.get("outcomePrices"));
    let yes_token_id = clob_token_ids.first().cloned();
    let no_token_id = clob_token_ids.get(1).cloned();
    let yes_price = outcome_prices.first().copied();
    let no_price = outcome_prices.get(1).copied();
    let liquidity = read_number(raw_market, "liquidityNum")
        .or_else(|| read_number(raw_market, "liquidityClob"))
        .or_else(|| read_number(raw_market, "liquidity"));
    let price_updated_at =
        read_timestamp_any(raw_market, &["priceUpdatedAt", "updatedAt", "updated_at"]);
    let end_date = read_string(raw_market, "endDate")
        .as_deref()
        .and_then(parse_utc_timestamp);
    let match_score = token_overlap_score(question, &market_question);

    Some(MarketCandidate {
        market_id,
        condition_id: read_string(raw_market, "conditionId"),
        question: market_question.clone(),
        slug: read_string(raw_market, "slug"),
        yes_token_id,
        no_token_id,
        yes_price,
        no_price,
        liquidity,
        active,
        closed,
        accepting_orders: raw_market.get("acceptingOrders").and_then(Value::as_bool),
        price_updated_at,
        end_date,
        match_score,
        rationale: format!(
            "Matched by token overlap score {:.2} between user question and market question.",
            match_score
        ),
        raw_market: raw_market.clone(),
    })
}

fn read_string(value: &Value, field: &str) -> Option<String> {
    value.get(field).and_then(|inner| {
        inner
            .as_str()
            .map(ToString::to_string)
            .or_else(|| inner.as_i64().map(|number| number.to_string()))
            .or_else(|| inner.as_u64().map(|number| number.to_string()))
    })
}

fn read_number(value: &Value, field: &str) -> Option<f64> {
    value.get(field).and_then(parse_number)
}

fn read_timestamp_any(value: &Value, fields: &[&str]) -> Option<DateTime<Utc>> {
    fields.iter().find_map(|field| {
        read_string(value, field)
            .as_deref()
            .and_then(parse_utc_timestamp)
    })
}

fn parse_number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|text| text.parse::<f64>().ok()))
}

fn parse_string_array(value: Option<&Value>) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };

    if let Some(items) = value.as_array() {
        return items
            .iter()
            .filter_map(Value::as_str)
            .map(ToString::to_string)
            .collect();
    }

    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Vec<String>>(text).ok())
        .unwrap_or_default()
}

fn parse_number_array(value: Option<&Value>) -> Vec<f64> {
    let Some(value) = value else {
        return Vec::new();
    };

    if let Some(items) = value.as_array() {
        return items.iter().filter_map(parse_number).collect();
    }

    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Vec<Value>>(text).ok())
        .map(|items| items.iter().filter_map(parse_number).collect())
        .unwrap_or_default()
}

fn token_overlap_score(question: &str, market_question: &str) -> f64 {
    let question_tokens = normalized_tokens(question);
    let market_tokens = normalized_tokens(market_question);

    if question_tokens.is_empty() || market_tokens.is_empty() {
        return 0.0;
    }

    let overlap = question_tokens.intersection(&market_tokens).count() as f64;
    let denominator = question_tokens.len().max(market_tokens.len()) as f64;
    overlap / denominator
}

fn normalized_tokens(text: &str) -> BTreeSet<String> {
    let stop_words = [
        "will", "the", "and", "or", "before", "after", "with", "from", "this", "that", "have",
        "into", "onto", "over", "under", "by", "on",
    ];

    text.split(|character: char| !character.is_alphanumeric())
        .map(str::trim)
        .filter(|word| word.len() >= 3)
        .map(|word| word.to_lowercase())
        .filter(|word| !stop_words.contains(&word.as_str()))
        .collect()
}

fn parse_utc_timestamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_stringified_token_ids_and_prices() {
        let market = json!({
            "id": "1",
            "question": "Will OpenAI release GPT-6 before 2027?",
            "conditionId": "0xabc",
            "clobTokenIds": "[\"yes\", \"no\"]",
            "outcomePrices": "[\"0.42\", \"0.58\"]",
            "liquidity": "1000",
            "active": true,
            "closed": false,
            "updatedAt": "2026-07-01T00:00:00Z"
        });

        let candidate = parse_market("OpenAI GPT-6", &market).expect("market should parse");

        assert_eq!(candidate.yes_token_id.as_deref(), Some("yes"));
        assert_eq!(candidate.no_token_id.as_deref(), Some("no"));
        assert_eq!(candidate.yes_price, Some(0.42));
        assert_eq!(candidate.no_price, Some(0.58));
        assert!(candidate.price_updated_at.is_some());
    }
}
