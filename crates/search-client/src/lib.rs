use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared_types::{SearchResponse, SearchResult, WeatherHint};
use std::time::Duration;

const SEARCH_MAX_ATTEMPTS: usize = 3;
/// Upper bound on a Search API response body to avoid unbounded memory use.
const MAX_SEARCH_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

#[async_trait]
pub trait SearchProvider: Send + Sync {
    async fn search(
        &self,
        query: &str,
        sources: &[String],
        weather_hint: Option<&WeatherHint>,
    ) -> Result<SearchResponse>;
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
    /// `sources` is unused: the backend behind this client (Deep-Research-
    /// Backend's `/v1/research`) has no named-source concept the way the
    /// previous Search API did — a query fans out internally to a composite
    /// of search sources server-side, with no per-request source selection.
    /// `weather_hint`, by contrast, IS a real per-request field: it reaches
    /// only the backend's weather-forecast provider (see that repo's
    /// composite wiring), never the other sources, and is omitted from the
    /// body entirely for the overwhelming majority of (non-weather) calls.
    async fn search(
        &self,
        query: &str,
        _sources: &[String],
        weather_hint: Option<&WeatherHint>,
    ) -> Result<SearchResponse> {
        let mut body = json!({ "query": query, "limit": self.result_limit, "mode": "online" });
        if let Some(hint) = weather_hint {
            body["hints"] = serde_json::to_value(hint)
                .context("failed to serialize weather hint")?;
        }

        let url = format!("{}/v1/research", self.base_url);
        tracing::debug!(
            url = %url,
            query = %query,
            result_limit = self.result_limit,
            "calling Search API"
        );
        let bytes = self.send_with_retry(&url, &body, query).await?;
        let api_response: ResearchApiResponse = match serde_json::from_slice(&bytes) {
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

        let search_response = api_response.into_search_response(query, self.result_limit);
        tracing::debug!(
            query = %search_response.query,
            result_count = search_response.results.len(),
            total_results = search_response.total_results,
            "Search API response decoded"
        );

        Ok(search_response)
    }
}

/// Mirrors Deep-Research-Backend's `/v1/research` response (SPEC.md §3).
#[derive(Clone, Debug, Deserialize, Serialize)]
struct ResearchApiResponse {
    // Parsed as raw values so a single malformed document (e.g. an explicit
    // null title, or a crawl that failed and left most fields empty) cannot
    // fail deserialization of the entire response and drop all evidence for
    // the query. Each item is converted defensively in
    // `search_result_from_research_document`.
    #[serde(default)]
    documents: Vec<Value>,
}

impl ResearchApiResponse {
    fn into_search_response(self, query: &str, result_limit: usize) -> SearchResponse {
        let mut results = self
            .documents
            .iter()
            .map(search_result_from_research_document)
            .collect::<Vec<_>>();
        results.truncate(result_limit);

        SearchResponse {
            query: query.to_string(),
            total_results: results.len(),
            results,
            // Per-source status breakdown doesn't exist in this backend's
            // response shape (it fans out to sources internally) — this
            // field is only ever logged/audited downstream, never gates
            // trading logic, so an empty list is a safe simplification
            // rather than fabricating a fake breakdown.
            source_statuses: Vec::new(),
            raw_meta: Value::Null,
        }
    }
}

/// Convert one raw `/v1/research` document into a `SearchResult`, tolerating
/// missing, null, or mistyped fields — a crawl failure leaves most fields
/// empty on a given document, and that must not fail the whole batch.
fn search_result_from_research_document(value: &Value) -> SearchResult {
    let string_field = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let url = string_field("url");
    // Registrable host of the document's own URL — a finer-grained, more
    // meaningful diversity signal than a flat scraper-category label, and
    // matches how downstream evidence-quality scoring already derives
    // reliability from the URL host rather than from `source`.
    let source = reqwest::Url::parse(&url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(ToString::to_string))
        .unwrap_or_else(|| "unknown".to_string());
    // This backend returns a `search_rank` (1-indexed position), not a
    // relevance score. Converting it to a monotonically decreasing value
    // keeps `score` meaningful as the tie-breaker downstream consumers use
    // it for, without inventing a fake precision.
    let score = value
        .get("search_rank")
        .and_then(Value::as_u64)
        .map(|rank| 1.0 / (rank.max(1) as f64))
        .unwrap_or_default();

    SearchResult {
        title: string_field("title"),
        content: string_field("summary"),
        url,
        source,
        author: None,
        published_at: value
            .get("published_at")
            .and_then(Value::as_str)
            .and_then(parse_utc_timestamp),
        score,
        // Already in this same response when the crawled page was small
        // enough to inline (SPEC.md §3) — no extra request needed. `None`
        // when the backend didn't inline it (`markdown_truncated: true`);
        // callers fall back to `content` (the summary) for that document.
        full_content: value
            .get("markdown")
            .and_then(Value::as_str)
            .map(String::from),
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
    fn timestamps_parse_from_iso_utc() {
        let parsed = parse_utc_timestamp("2026-06-30T04:02:15.000Z");

        assert!(parsed.is_some());
    }

    #[test]
    fn source_is_derived_from_document_url_host() {
        let result = search_result_from_research_document(&json!({
            "title": "t", "summary": "s", "url": "https://en.wikipedia.org/wiki/Foo", "search_rank": 1
        }));

        assert_eq!(result.source, "en.wikipedia.org");
    }

    #[test]
    fn score_decreases_monotonically_with_rank() {
        let first = search_result_from_research_document(&json!({"url": "u1", "search_rank": 1}));
        let second = search_result_from_research_document(&json!({"url": "u2", "search_rank": 2}));

        assert!(first.score > second.score);
    }

    #[test]
    fn decodes_response_with_null_and_mistyped_document_fields() {
        // A single document with an explicit null title (e.g. a failed crawl
        // that never got a title) must not fail decoding of the whole batch.
        let bytes = serde_json::to_vec(&json!({
            "query": "france",
            "status": "complete_with_failures",
            "documents": [
                {"title": null, "summary": "body", "url": "https://a.example.com/", "search_rank": 1},
                {"title": "ok", "summary": "c2", "url": "https://b.example.com/", "search_rank": 2}
            ]
        }))
        .unwrap();

        let parsed: ResearchApiResponse =
            serde_json::from_slice(&bytes).expect("response should decode leniently");
        let response = parsed.into_search_response("france", 10);
        assert_eq!(response.results.len(), 2);
        assert_eq!(response.results[0].title, "");
        assert_eq!(response.results[0].content, "body");
        assert_eq!(response.results[1].title, "ok");
        assert_eq!(response.total_results, 2);
    }

    #[test]
    fn full_content_maps_from_document_markdown() {
        let with_markdown = search_result_from_research_document(&json!({
            "url": "u", "search_rank": 1, "summary": "short", "markdown": "the full crawled document body"
        }));
        let without_markdown = search_result_from_research_document(&json!({
            "url": "u", "search_rank": 1, "summary": "short"
        }));

        assert_eq!(
            with_markdown.full_content.as_deref(),
            Some("the full crawled document body")
        );
        assert_eq!(without_markdown.full_content, None);
    }

    #[test]
    fn published_at_parses_when_present_and_is_none_when_absent() {
        let with_date = search_result_from_research_document(&json!({
            "url": "u", "search_rank": 1, "published_at": "2026-07-09T03:13:34+00:00"
        }));
        let without_date =
            search_result_from_research_document(&json!({"url": "u", "search_rank": 1}));

        assert!(with_date.published_at.is_some());
        assert!(without_date.published_at.is_none());
    }

    #[test]
    fn falls_back_to_unknown_source_for_unparseable_url() {
        let result =
            search_result_from_research_document(&json!({"url": "not a url", "search_rank": 1}));

        assert_eq!(result.source, "unknown");
    }
}
