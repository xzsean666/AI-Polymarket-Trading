use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde_json::Value;
use shared_types::MarketCandidate;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

const GAMMA_MAX_ATTEMPTS: usize = 3;
/// Upper bound on a Gamma search response body to avoid unbounded memory use.
const MAX_GAMMA_RESPONSE_BYTES: usize = 32 * 1024 * 1024;

/// Filter for listing a broad universe of markets (opportunity scanning), as
/// opposed to text-searching for one question.
#[derive(Clone, Debug)]
pub struct MarketScanFilter {
    /// Minimum Gamma `liquidityNum`.
    pub min_liquidity: f64,
    /// Only markets whose end date is at or before this instant …
    pub close_before: DateTime<Utc>,
    /// … and strictly after this instant (excludes already-ended-but-open markets).
    pub close_after: DateTime<Utc>,
    /// Upper bound on how many markets to return.
    pub limit: usize,
    /// Polymarket Gamma numeric tag IDs to restrict scanning to (e.g. Weather
    /// = 84, Geopolitics = 100265). Empty = no restriction, scan the full
    /// universe like before this field existed. Gamma's `/markets` endpoint
    /// only reliably accepts one numeric `tag_id` per call (confirmed live:
    /// comma-separated values are rejected, and `tag_slug` does not filter
    /// `/markets` at all, only `/events`) — one call is made per configured
    /// tag and results are merged + deduped by market id.
    pub tag_ids: Vec<i64>,
}

#[async_trait]
pub trait MarketFinder: Send + Sync {
    async fn find_markets(
        &self,
        question: &str,
        search_terms: &[String],
    ) -> Result<Vec<MarketCandidate>>;

    /// List active, tradeable markets matching a liquidity / close-time filter,
    /// ordered by volume (descending). Used by the opportunity scanner. The
    /// default returns nothing so finders that only support text search opt out
    /// cleanly.
    async fn list_markets(&self, _filter: &MarketScanFilter) -> Result<Vec<MarketCandidate>> {
        Ok(Vec::new())
    }

    /// Refresh one already-selected market by its stable Gamma market id. The
    /// default keeps custom/test finders source-compatible while opting out.
    async fn refresh_market(&self, _market: &MarketCandidate) -> Result<Option<MarketCandidate>> {
        Ok(None)
    }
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
        // Pooled idle connections don't survive a flaky SOCKS5 proxy silently
        // dropping them; force a fresh connection per request rather than
        // reusing one that may have gone stale (seen as "broken pipe").
        let client = Client::builder()
            .timeout(timeout)
            .pool_max_idle_per_host(0)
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
        // Polymarket public-search ranks short, salient queries far better than
        // full sentences: filler words ("Will ... their match on ...?") make it
        // return nothing or only stale markets. Add an entity+date query so a
        // verbose natural-language question still surfaces the live market.
        if let Some(salient) = salient_market_query(question) {
            if !queries.iter().any(|existing| existing == &salient) {
                queries.push(salient);
            }
        }

        tracing::debug!(
            question_len = question.len(),
            query_count = queries.len(),
            search_terms = ?search_terms,
            "starting Polymarket market discovery"
        );

        let mut merged: Vec<MarketCandidate> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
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
            // Merge across all queries rather than returning the first non-empty
            // batch. A verbose question can match only stale/closed markets on
            // the first query while a later keyword query surfaces the live
            // market; short-circuiting would miss it. Dedupe by market id.
            for candidate in candidates {
                if seen.insert(candidate.market_id.clone()) {
                    merged.push(candidate);
                }
            }
        }

        // Re-rank the merged set: best token-overlap first, then deepest
        // liquidity as a tie-breaker (mirrors the per-query ordering).
        merged.sort_by(|left, right| {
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
        merged.truncate(self.market_limit);

        tracing::debug!(
            candidate_count = merged.len(),
            "Polymarket market discovery completed"
        );
        Ok(merged)
    }

    async fn list_markets(&self, filter: &MarketScanFilter) -> Result<Vec<MarketCandidate>> {
        self.list_markets_impl(filter).await
    }

    async fn refresh_market(&self, market: &MarketCandidate) -> Result<Option<MarketCandidate>> {
        self.refresh_market_impl(market).await
    }
}

impl GammaMarketFinder {
    async fn refresh_market_impl(
        &self,
        market: &MarketCandidate,
    ) -> Result<Option<MarketCandidate>> {
        let url = format!("{}/markets/{}", self.base_url, market.market_id);
        for attempt in 1..=GAMMA_MAX_ATTEMPTS {
            let response = match self.client.get(&url).send().await {
                Ok(response) => response,
                Err(error) if attempt < GAMMA_MAX_ATTEMPTS => {
                    tracing::warn!(
                        market_id = %market.market_id,
                        attempt,
                        error = %error,
                        "Polymarket market refresh failed; retrying"
                    );
                    tokio::time::sleep(retry_delay(attempt)).await;
                    continue;
                }
                Err(error) => return Err(error).context("failed to refresh Polymarket market"),
            };

            let status = response.status();
            if (status.is_server_error() || status.as_u16() == 429) && attempt < GAMMA_MAX_ATTEMPTS
            {
                tracing::warn!(
                    market_id = %market.market_id,
                    attempt,
                    status = %status,
                    "Polymarket market refresh returned retriable status; retrying"
                );
                tokio::time::sleep(retry_delay(attempt)).await;
                continue;
            }

            let response = response
                .error_for_status()
                .context("Polymarket market refresh returned an error status")?;
            let bytes = read_capped_body(response, MAX_GAMMA_RESPONSE_BYTES)
                .await
                .context("failed to read Polymarket market refresh response")?;
            let raw: Value = serde_json::from_slice(&bytes)
                .context("failed to decode Polymarket market refresh response")?;
            return Ok(parse_refreshed_market(market, &raw, Utc::now()));
        }
        bail!("Polymarket market refresh did not return a response after retries")
    }

    /// Uses the Gamma `/markets` endpoint (not `/public-search`) which supports
    /// `liquidity_num_min` / `end_date_min` / `end_date_max` / `order`. Fans
    /// out to one call per configured tag (see `MarketScanFilter::tag_ids`),
    /// merging and deduping by market id; with no tags configured this makes
    /// exactly one untagged call, same as before tag filtering existed.
    async fn list_markets_impl(&self, filter: &MarketScanFilter) -> Result<Vec<MarketCandidate>> {
        if filter.tag_ids.is_empty() {
            return self.list_markets_for_tag(filter, None).await;
        }

        let mut collected: Vec<MarketCandidate> = Vec::new();
        // Indexes into `collected` by market id (rather than a plain seen-set)
        // so a market appearing under a second configured tag has that tag
        // MERGED into its existing entry's `source_tag_ids`, instead of being
        // dropped as a duplicate and losing that association.
        let mut index_by_id: BTreeMap<String, usize> = BTreeMap::new();
        for &tag_id in &filter.tag_ids {
            let tagged = self.list_markets_for_tag(filter, Some(tag_id)).await?;
            for candidate in tagged {
                if let Some(&idx) = index_by_id.get(&candidate.market_id) {
                    for id in candidate.source_tag_ids {
                        if !collected[idx].source_tag_ids.contains(&id) {
                            collected[idx].source_tag_ids.push(id);
                        }
                    }
                } else {
                    index_by_id.insert(candidate.market_id.clone(), collected.len());
                    collected.push(candidate);
                }
            }
        }
        collected.truncate(filter.limit);
        tracing::debug!(
            tag_count = filter.tag_ids.len(),
            candidate_count = collected.len(),
            "Polymarket market universe listed for scanning across configured tags"
        );
        Ok(collected)
    }

    async fn list_markets_for_tag(
        &self,
        filter: &MarketScanFilter,
        tag_id: Option<i64>,
    ) -> Result<Vec<MarketCandidate>> {
        let url = format!("{}/markets", self.base_url);
        let min_liquidity = filter.min_liquidity.max(0.0).to_string();
        // Gamma expects RFC3339 without sub-second precision here.
        let end_min = filter.close_after.format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let end_max = filter.close_before.format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let tag_id_str = tag_id.map(|id| id.to_string());

        let mut collected: Vec<MarketCandidate> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();
        let mut offset = 0usize;
        // Page size is capped at 100 by the API; paginate until we have enough
        // candidates, hit an empty page, or exhaust a sane page budget.
        const PAGE: usize = 100;
        const MAX_PAGES: usize = 30;
        for _ in 0..MAX_PAGES {
            if collected.len() >= filter.limit {
                break;
            }
            let offset_str = offset.to_string();
            let mut query = vec![
                ("closed", "false"),
                ("active", "true"),
                ("liquidity_num_min", min_liquidity.as_str()),
                ("end_date_min", end_min.as_str()),
                ("end_date_max", end_max.as_str()),
                ("order", "volumeNum"),
                ("ascending", "false"),
                ("limit", "100"),
                ("offset", offset_str.as_str()),
            ];
            if let Some(tag_id_str) = tag_id_str.as_deref() {
                query.push(("tag_id", tag_id_str));
            }
            let bytes = match self
                .client
                .get(&url)
                .query(&query)
                .send()
                .await
                .and_then(reqwest::Response::error_for_status)
            {
                Ok(response) => read_capped_body(response, MAX_GAMMA_RESPONSE_BYTES).await?,
                Err(error) => {
                    return Err(error).context("failed to list Polymarket markets");
                }
            };
            let page: Value = serde_json::from_slice(&bytes)
                .context("failed to decode Polymarket markets list response")?;
            let Some(markets) = page.as_array() else {
                break;
            };
            if markets.is_empty() {
                break;
            }
            for market in markets {
                // Empty question passed as `question` yields a 0.0 match_score,
                // which is fine — the scanner samples randomly, not by relevance.
                if let Some(mut candidate) = parse_market("", market) {
                    if let Some(id) = tag_id {
                        candidate.source_tag_ids = vec![id];
                    }
                    // Only genuinely tradeable markets.
                    if candidate.accepting_orders != Some(false)
                        && candidate.has_required_token_ids()
                        && seen.insert(candidate.market_id.clone())
                    {
                        collected.push(candidate);
                    }
                }
            }
            offset += PAGE;
        }

        collected.truncate(filter.limit);
        Ok(collected)
    }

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

/// Interrogatives and filler words that are dropped from a salient query even
/// when capitalized (e.g. a sentence-initial "Will"). Kept small on purpose —
/// only words that reliably dilute Polymarket's public-search ranking.
const STOPWORDS: &[&str] = &[
    "will", "would", "is", "are", "was", "were", "do", "does", "did", "the", "a", "an", "who",
    "what", "when", "where", "which", "why", "how", "on", "in", "at", "to", "of", "by", "for",
    "and", "or", "be", "their", "his", "her", "its",
];

/// Build a compact "entity + date" query from a natural-language question.
///
/// Keeps capitalized entities (e.g. "France") and any token containing a digit
/// (dates like `2026-07-09`, amounts like `100k`), dropping interrogatives and
/// filler. Returns `None` when the result would be empty or identical to the
/// original question, so the caller only adds it as an extra query variant when
/// it actually differs.
fn salient_market_query(question: &str) -> Option<String> {
    let mut tokens = Vec::new();
    for raw in question.split_whitespace() {
        let token = raw.trim_matches(|character: char| !character.is_alphanumeric());
        if token.is_empty() {
            continue;
        }
        let lower = token.to_ascii_lowercase();
        let has_digit = token.chars().any(|character| character.is_ascii_digit());
        let is_entity = token.chars().next().is_some_and(char::is_uppercase)
            && !STOPWORDS.contains(&lower.as_str());
        if has_digit || is_entity {
            tokens.push(token.to_string());
        }
    }
    if tokens.is_empty() {
        return None;
    }
    let query = tokens.join(" ");
    if query == question {
        return None;
    }
    Some(query)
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

    // Drop markets that cannot be traded now. Polymarket's public-search ranks
    // stale historical markets highly for verbose natural-language questions; if
    // a closed or already-expired market survives as a candidate it can win
    // selection and force every decision to no_trade. Filtering here also lets
    // find_markets fall through to other queries instead of short-circuiting on
    // a batch of stale hits.
    if closed {
        return None;
    }
    if end_date.is_some_and(|end| end <= Utc::now()) {
        return None;
    }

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
        source_tag_ids: Vec::new(),
    })
}

fn parse_refreshed_market(
    previous: &MarketCandidate,
    raw_market: &Value,
    observed_at: DateTime<Utc>,
) -> Option<MarketCandidate> {
    let mut refreshed = parse_market(&previous.question, raw_market)?;
    if refreshed.market_id != previous.market_id {
        return None;
    }
    refreshed.match_score = previous.match_score;
    refreshed.rationale = previous.rationale.clone();
    // This timestamp represents when these outcome prices were observed by this
    // process, which is the freshness risk gate's actual safety boundary.
    refreshed.price_updated_at = Some(observed_at);
    // `parse_market` has no tag_id context on a refresh call, so without this
    // a refreshed candidate would silently lose its tag association and any
    // tag-gated evidence source (e.g. the weather hint) would stop firing on
    // subsequent monitor cycles for an already-held position.
    refreshed.source_tag_ids = previous.source_tag_ids.clone();
    Some(refreshed)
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

    #[test]
    fn drops_closed_and_expired_markets() {
        let closed = json!({
            "id": "1",
            "question": "Will France or Germany win their Euro 2020 match?",
            "active": true,
            "closed": true,
            "endDate": "2021-06-23T00:00:00Z"
        });
        assert!(parse_market("Will France win on 2026-07-09?", &closed).is_none());

        let expired = json!({
            "id": "2",
            "question": "Will France win on 2020-06-23?",
            "active": true,
            "closed": false,
            "endDate": "2020-06-23T00:00:00Z"
        });
        assert!(parse_market("Will France win?", &expired).is_none());
    }

    #[test]
    fn keeps_open_future_market() {
        let open = json!({
            "id": "3",
            "question": "Will France win on 2099-07-09?",
            "active": true,
            "closed": false,
            "liquidity": "780000",
            "endDate": "2099-07-09T20:00:00Z"
        });
        let candidate = parse_market("Will France win on 2099-07-09?", &open)
            .expect("open market should parse");
        assert!(!candidate.closed);
        assert_eq!(candidate.liquidity, Some(780000.0));
    }

    #[test]
    fn refreshed_market_uses_observation_time_and_preserves_selection_metadata() {
        let observed_at = DateTime::parse_from_rfc3339("2026-07-13T06:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let previous = MarketCandidate {
            market_id: "3".to_string(),
            condition_id: Some("0x3".to_string()),
            question: "Will France win on 2099-07-09?".to_string(),
            slug: Some("france-win".to_string()),
            yes_token_id: Some("yes".to_string()),
            no_token_id: Some("no".to_string()),
            yes_price: Some(0.4),
            no_price: Some(0.6),
            liquidity: Some(1000.0),
            active: true,
            closed: false,
            accepting_orders: Some(true),
            price_updated_at: None,
            end_date: None,
            match_score: 0.91,
            rationale: "pinned scanner market".to_string(),
            raw_market: json!({}),
            source_tag_ids: vec![84],
        };
        let raw = json!({
            "id": "3",
            "question": "Will France win on 2099-07-09?",
            "clobTokenIds": "[\"yes\", \"no\"]",
            "outcomePrices": "[\"0.55\", \"0.45\"]",
            "active": true,
            "closed": false,
            "acceptingOrders": true,
            "endDate": "2099-07-09T20:00:00Z",
            "updatedAt": "2026-07-01T00:00:00Z"
        });

        let refreshed = parse_refreshed_market(&previous, &raw, observed_at).unwrap();
        assert_eq!(refreshed.yes_price, Some(0.55));
        assert_eq!(refreshed.price_updated_at, Some(observed_at));
        assert_eq!(refreshed.match_score, 0.91);
        assert_eq!(refreshed.rationale, "pinned scanner market");
        assert_eq!(refreshed.source_tag_ids, vec![84]);
    }

    #[test]
    fn salient_query_keeps_entities_and_dates() {
        assert_eq!(
            salient_market_query("Will France win their match on 2026-07-09?").as_deref(),
            Some("France 2026-07-09")
        );
        assert_eq!(
            salient_market_query("Will Bitcoin close above 100k on 2026-12-31?").as_deref(),
            Some("Bitcoin 100k 2026-12-31")
        );
        // Nothing salient beyond filler -> None (caller falls back to the raw query).
        assert!(salient_market_query("who will win").is_none());
    }
}
