use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchQueryPlan {
    pub keywords: Vec<String>,
    pub search_queries: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchResult {
    pub title: String,
    pub content: String,
    pub url: String,
    pub source: String,
    pub author: Option<String>,
    pub published_at: Option<DateTime<Utc>>,
    pub score: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SearchSourceState {
    Ok,
    Failed,
    TimedOut,
    Skipped,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchSourceStatus {
    pub source: String,
    pub state: SearchSourceState,
    pub count: Option<usize>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchResponse {
    pub query: String,
    pub results: Vec<SearchResult>,
    pub source_statuses: Vec<SearchSourceStatus>,
    pub total_results: usize,
    pub raw_meta: Value,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchEvidenceBundle {
    pub query_plan: SearchQueryPlan,
    pub responses: Vec<SearchResponse>,
}

impl SearchEvidenceBundle {
    pub fn all_results(&self) -> Vec<SearchResult> {
        let mut by_url_or_title = BTreeMap::new();

        for response in &self.responses {
            for result in &response.results {
                let key = if result.url.trim().is_empty() {
                    format!("{}:{}", result.source, result.title)
                } else {
                    result.url.clone()
                };
                by_url_or_title.entry(key).or_insert_with(|| result.clone());
            }
        }

        by_url_or_title.into_values().collect()
    }
}
