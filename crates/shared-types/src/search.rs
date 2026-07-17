use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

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
    /// Full crawled document text, when the search backend provides it in the
    /// same response (e.g. Deep-Research-Backend's `/v1/research` inlines
    /// crawled markdown up to a size cap). `None` when unavailable — callers
    /// fall back to `content` (a short summary/snippet).
    #[serde(default)]
    pub full_content: Option<String>,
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
        let mut seen = BTreeSet::new();
        let mut results = Vec::new();

        for response in &self.responses {
            for result in &response.results {
                let key = if result.url.trim().is_empty() {
                    format!("{}:{}", result.source, result.title)
                } else {
                    result.url.clone()
                };
                if seen.insert(key) {
                    results.push(result.clone());
                }
            }
        }

        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(title: &str, url: &str, score: f64) -> SearchResult {
        SearchResult {
            title: title.to_string(),
            content: String::new(),
            url: url.to_string(),
            source: "news".to_string(),
            author: None,
            published_at: None,
            score,
            full_content: None,
        }
    }

    #[test]
    fn all_results_preserves_search_order_while_deduping() {
        let bundle = SearchEvidenceBundle {
            query_plan: SearchQueryPlan {
                keywords: Vec::new(),
                search_queries: Vec::new(),
            },
            responses: vec![
                SearchResponse {
                    query: "first".to_string(),
                    results: vec![
                        result("b title", "https://example.com/b", 0.9),
                        result("a title", "https://example.com/a", 0.8),
                    ],
                    source_statuses: Vec::new(),
                    total_results: 2,
                    raw_meta: Value::Null,
                },
                SearchResponse {
                    query: "second".to_string(),
                    results: vec![
                        result("duplicate", "https://example.com/b", 0.7),
                        result("c title", "https://example.com/c", 0.6),
                    ],
                    source_statuses: Vec::new(),
                    total_results: 2,
                    raw_meta: Value::Null,
                },
            ],
        };

        let urls = bundle
            .all_results()
            .into_iter()
            .map(|item| item.url)
            .collect::<Vec<_>>();

        assert_eq!(
            urls,
            vec![
                "https://example.com/b",
                "https://example.com/a",
                "https://example.com/c",
            ]
        );
    }
}
