use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared_types::{SearchResponse, SearchResult, SearchSourceState, SearchSourceStatus};
use std::time::Duration;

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
        let mut builder = Client::builder().timeout(timeout);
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
        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .with_context(|| format!("failed to call Search API for query '{query}'"))?;
        let status = response.status();
        tracing::debug!(
            url = %url,
            query = %query,
            status = %status,
            "Search API HTTP response received"
        );

        let api_response: SearchApiResponse = response
            .error_for_status()
            .with_context(|| format!("Search API returned error status for query '{query}'"))?
            .json()
            .await
            .with_context(|| format!("failed to decode Search API response for query '{query}'"))?;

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
    query: String,
    #[serde(default)]
    results: Vec<SearchApiResult>,
    #[serde(default)]
    sources: Value,
    #[serde(default)]
    meta: Value,
}

impl SearchApiResponse {
    fn into_search_response(self, result_limit: usize) -> SearchResponse {
        let mut results = self
            .results
            .into_iter()
            .map(SearchApiResult::into_search_result)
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

#[derive(Clone, Debug, Deserialize, Serialize)]
struct SearchApiResult {
    #[serde(default)]
    title: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    score: Option<f64>,
}

impl SearchApiResult {
    fn into_search_result(self) -> SearchResult {
        SearchResult {
            title: self.title,
            content: self.content,
            url: self.url,
            source: self.source,
            author: self.author,
            published_at: self.published_at.as_deref().and_then(parse_utc_timestamp),
            score: self.score.unwrap_or_default(),
        }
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
}
