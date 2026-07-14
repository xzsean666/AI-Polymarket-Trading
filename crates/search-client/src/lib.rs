use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared_types::{SearchResponse, SearchResult, SearchSourceState, SearchSourceStatus};
use std::time::Duration;

const SEARCH_MAX_ATTEMPTS: usize = 3;
/// Upper bound on a Search API response body to avoid unbounded memory use.
const MAX_SEARCH_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

#[async_trait]
pub trait SearchProvider: Send + Sync {
    async fn search(&self, query: &str, sources: &[String]) -> Result<SearchResponse>;
}

#[derive(Clone)]
pub struct SearchApiClient {
    client: Client,
    base_url: String,
    result_limit: usize,
}

impl SearchApiClient {
    pub fn new(
        base_url: impl Into<String>,
        timeout: Duration,
        result_limit: usize,
        bypass_proxy: bool,
    ) -> Result<Self> {
        // Pooled idle connections don't survive a flaky SOCKS5 proxy silently
        // dropping them; force a fresh connection per request rather than
        // reusing one that may have gone stale (seen as "broken pipe").
        let mut builder = Client::builder().timeout(timeout).pool_max_idle_per_host(0);
        if bypass_proxy {
            builder = builder.no_proxy();
        }
        let client = builder
            .build()
            .context("failed to build Search API HTTP client")?;

        Ok(Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            result_limit,
        })
    }

    /// POST the search body with bounded retry/backoff on transient network
    /// errors and retriable statuses (5xx/429), returning the capped body bytes.
    async fn send_with_retry(&self, url: &str, body: &Value, query: &str) -> Result<Vec<u8>> {
        for attempt in 1..=SEARCH_MAX_ATTEMPTS {
            let response = match self.client.post(url).json(body).send().await {
                Ok(response) => response,
                Err(error) if attempt < SEARCH_MAX_ATTEMPTS => {
                    tracing::warn!(url = %url, query = %query, attempt, error = %error, "Search API call failed; retrying");
                    tokio::time::sleep(retry_delay(attempt)).await;
                    continue;
                }
                Err(error) => {
                    return Err(error)
                        .with_context(|| format!("failed to call Search API for query '{query}'"))
                }
            };

            let status = response.status();
            tracing::debug!(url = %url, query = %query, status = %status, "Search API HTTP response received");
            if (status.is_server_error() || status.as_u16() == 429) && attempt < SEARCH_MAX_ATTEMPTS
            {
                tracing::warn!(url = %url, query = %query, attempt, status = %status, "Search API returned retriable status; retrying");
                tokio::time::sleep(retry_delay(attempt)).await;
                continue;
            }

            let response = response
                .error_for_status()
                .with_context(|| format!("Search API returned error status for query '{query}'"))?;
            return read_capped_body(response, MAX_SEARCH_RESPONSE_BYTES)
                .await
                .with_context(|| {
                    format!("failed to read Search API response for query '{query}'")
                });
        }
        bail!("Search API did not return a response for query '{query}' after retries")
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

#[async_trait]
impl SearchProvider for SearchApiClient {
    async fn search(&self, query: &str, sources: &[String]) -> Result<SearchResponse> {
        let mut body = json!({ "query": query });
        if !sources.is_empty() {
            body["sources"] = json!(sources);
        }

        let url = format!("{}/search", self.base_url);
        tracing::debug!(
            url = %url,
            query = %query,
            sources = ?sources,
            result_limit = self.result_limit,
            "calling Search API"
        );
        let bytes = self.send_with_retry(&url, &body, query).await?;
        let api_response: SearchApiResponse = match serde_json::from_slice(&bytes) {
            Ok(parsed) => parsed,
            Err(error) => {
                // Log a bounded prefix of the body so a recurring decode failure
                // is diagnosable (e.g. an HTML error page or a shape change)
                // instead of an opaque serde message. The error is still
                // returned so the caller's partial-evidence handling kicks in.
                let preview: String = String::from_utf8_lossy(&bytes).chars().take(300).collect();
                tracing::warn!(
                    query = %query,
                    error = %error,
                    body_preview = %preview,
                    "failed to decode Search API response"
                );
                return Err(error).with_context(|| {
                    format!("failed to decode Search API response for query '{query}'")
                });
            }
        };

        let search_response = api_response.into_search_response(self.result_limit);
        tracing::debug!(
            query = %search_response.query,
            result_count = search_response.results.len(),
            total_results = search_response.total_results,
            source_statuses = ?search_response.source_statuses,
            "Search API response decoded"
        );

        Ok(search_response)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct SearchApiResponse {
    #[serde(default)]
    query: String,
    // Parsed as raw values so a single malformed result (e.g. an explicit null
    // title or a stringified score from one scraper source) cannot fail
    // deserialization of the entire response and drop all evidence for the
    // query. Each item is converted defensively in `search_result_from_value`.
    #[serde(default)]
    results: Vec<Value>,
    #[serde(default)]
    sources: Value,
    #[serde(default)]
    meta: Value,
}

impl SearchApiResponse {
    fn into_search_response(self, result_limit: usize) -> SearchResponse {
        let mut results = self
            .results
            .iter()
            .map(search_result_from_value)
            .collect::<Vec<_>>();
        results.truncate(result_limit);

        SearchResponse {
            query: self.query,
            total_results: self
                .meta
                .get("total_results")
                .and_then(Value::as_u64)
                .map(|value| value as usize)
                .unwrap_or(results.len()),
            results,
            source_statuses: parse_source_statuses(&self.sources),
            raw_meta: self.meta,
        }
    }
}

/// Convert one raw search result into a `SearchResult`, tolerating missing,
/// null, or mistyped fields. Heterogeneous upstream scrapers occasionally emit
/// an explicit `null` where a string is expected, or a numeric/stringified
/// score; a strict struct would fail the whole batch, so every field is read
/// defensively here.
fn search_result_from_value(value: &Value) -> SearchResult {
    let string_field = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let optional_string = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .map(ToString::to_string)
    };
    let score = value
        .get("score")
        .and_then(|raw| {
            raw.as_f64()
                .or_else(|| raw.as_str().and_then(|text| text.parse::<f64>().ok()))
        })
        .unwrap_or_default();

    SearchResult {
        title: string_field("title"),
        content: string_field("content"),
        url: string_field("url"),
        source: string_field("source"),
        author: optional_string("author"),
        published_at: optional_string("published_at")
            .as_deref()
            .and_then(parse_utc_timestamp),
        score,
    }
}

fn parse_source_statuses(sources: &Value) -> Vec<SearchSourceStatus> {
    let Some(object) = sources.as_object() else {
        return Vec::new();
    };

    object
        .iter()
        .map(|(source, status)| SearchSourceStatus {
            source: source.clone(),
            state: status
                .get("status")
                .and_then(Value::as_str)
                .map(parse_source_state)
                .unwrap_or(SearchSourceState::Unknown),
            count: status
                .get("count")
                .and_then(Value::as_u64)
                .map(|value| value as usize),
            error: status
                .get("error")
                .and_then(Value::as_str)
                .map(ToString::to_string),
        })
        .collect()
}

fn parse_source_state(value: &str) -> SearchSourceState {
    match value {
        "ok" => SearchSourceState::Ok,
        "failed" => SearchSourceState::Failed,
        "timed_out" => SearchSourceState::TimedOut,
        "skipped" => SearchSourceState::Skipped,
        _ => SearchSourceState::Unknown,
    }
}

fn parse_utc_timestamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_statuses_are_preserved() {
        let statuses = parse_source_statuses(&json!({
            "news": {"status": "ok", "count": 3},
            "x": {"status": "failed", "error": "blocked"}
        }));

        assert_eq!(statuses.len(), 2);
        assert!(statuses
            .iter()
            .any(|status| status.state == SearchSourceState::Failed));
    }

    #[test]
    fn timestamps_parse_from_iso_utc() {
        let parsed = parse_utc_timestamp("2026-06-30T04:02:15.000Z");

        assert!(parsed.is_some());
    }

    #[test]
    fn decodes_response_with_null_and_mistyped_result_fields() {
        // A single result with an explicit null title and a stringified score
        // must not fail decoding of the whole response.
        let bytes = serde_json::to_vec(&json!({
            "query": "france",
            "results": [
                {"title": null, "content": "body", "url": "u", "source": "news", "score": "0.9"},
                {"title": "ok", "content": "c2", "url": "u2", "source": "x", "score": 0.5}
            ],
            "meta": {"total_results": 2}
        }))
        .unwrap();

        let parsed: SearchApiResponse =
            serde_json::from_slice(&bytes).expect("response should decode leniently");
        let response = parsed.into_search_response(10);
        assert_eq!(response.results.len(), 2);
        assert_eq!(response.results[0].title, "");
        assert_eq!(response.results[0].score, 0.9);
        assert_eq!(response.results[1].title, "ok");
        assert_eq!(response.total_results, 2);
    }
}
