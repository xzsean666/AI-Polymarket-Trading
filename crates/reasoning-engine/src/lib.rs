use anyhow::Result;
use chrono::{DateTime, Utc};
use llm_core::LlmProvider;
use prompt_manager::PromptManager;
use serde_json::{json, Value};
use shared_types::{MarketCandidate, PromptRecord, SearchQueryPlan, SearchResult, TradeDecision};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// Matches today's behavior for any engine that doesn't opt into a higher
/// limit (i.e. the primary screener).
const DEFAULT_EVIDENCE_LIMIT: usize = 20;
/// Bounds worst-case prompt size even when `use_full_content` is on — at a
/// raised item limit of 30 that's <=180K chars (~45-50K tokens) worst case,
/// for the one selectively-triggered escalation call, not per scanned market.
const FULL_CONTENT_MAX_CHARS: usize = 6_000;

#[derive(Clone)]
pub struct ReasoningEngine {
    prompt_manager: PromptManager,
    llm_provider: Arc<dyn LlmProvider>,
    search_plan_cache: Arc<Mutex<BTreeMap<String, CachedSearchPlan>>>,
    /// Whether this engine's backend has the web_search tool (the escalation
    /// judge). Drives the {{internet_boundary}} directive: the judge is told to
    /// actively search for current facts; the plain screener is told it has no
    /// browser and must rely on the provided Evidence block.
    web_search: bool,
    /// How many ranked evidence items to inline into the analysis prompt.
    /// Kept low (default 20) for the cheap primary screener; the escalation
    /// judge — which only fires for candidates that already cleared the
    /// screen — can afford more.
    evidence_limit: usize,
    /// Use each evidence item's full crawled document text (`SearchResult::
    /// full_content`, capped at `FULL_CONTENT_MAX_CHARS`) instead of the
    /// short `content` summary, when available. Off by default so the
    /// primary screener's prompt size/cost is unchanged.
    use_full_content: bool,
}

#[derive(Clone, Debug)]
struct CachedSearchPlan {
    parsed: SearchQueryPlan,
    raw: Value,
}

/// Carries weather-market-specific context into the search-plan prompt.
/// `resolution_context` is a snippet of the market's own description/
/// resolution-source text (e.g. naming a specific weather station) — see
/// `app-orchestrator`'s `weather_resolution_context`, the only builder of
/// this struct today.
pub struct WeatherPromptContext<'a> {
    pub resolution_context: Option<&'a str>,
}

impl ReasoningEngine {
    pub fn new(prompt_manager: PromptManager, llm_provider: Arc<dyn LlmProvider>) -> Self {
        Self {
            prompt_manager,
            llm_provider,
            search_plan_cache: Arc::new(Mutex::new(BTreeMap::new())),
            web_search: false,
            evidence_limit: DEFAULT_EVIDENCE_LIMIT,
            use_full_content: false,
        }
    }

    /// Mark this engine as web-search enabled (the escalation judge). Its
    /// evidence-analysis prompt then instructs the model to actively web_search
    /// for current decisive facts before estimating.
    pub fn with_web_search(mut self, web_search: bool) -> Self {
        self.web_search = web_search;
        self
    }

    /// How many ranked evidence items to inline into the analysis prompt.
    pub fn with_evidence_limit(mut self, evidence_limit: usize) -> Self {
        self.evidence_limit = evidence_limit;
        self
    }

    /// Use each evidence item's full crawled document text instead of the
    /// short summary, when the search backend provided it.
    pub fn with_full_content(mut self, use_full_content: bool) -> Self {
        self.use_full_content = use_full_content;
        self
    }

    pub async fn build_search_plan(
        &self,
        question: &str,
    ) -> Result<(SearchQueryPlan, PromptRecord, Value)> {
        let cache_scope = format!("question:{}", normalized_search_plan_scope(question));
        self.build_search_plan_for_scope(&cache_scope, question, None)
            .await
    }

    pub async fn build_market_search_plan(
        &self,
        market_id: &str,
        question: &str,
        weather: Option<WeatherPromptContext<'_>>,
    ) -> Result<(SearchQueryPlan, PromptRecord, Value)> {
        let market_id = market_id.trim();
        if market_id.is_empty() {
            return self.build_search_plan_for_scope(
                &format!("question:{}", normalized_search_plan_scope(question)),
                question,
                weather,
            )
            .await;
        }
        let cache_scope = format!("market:{market_id}");
        self.build_search_plan_for_scope(&cache_scope, question, weather)
            .await
    }

    async fn build_search_plan_for_scope(
        &self,
        cache_scope: &str,
        question: &str,
        weather: Option<WeatherPromptContext<'_>>,
    ) -> Result<(SearchQueryPlan, PromptRecord, Value)> {
        tracing::debug!(
            question_len = question.len(),
            "rendering search-plan prompt"
        );
        let mut variables = BTreeMap::new();
        variables.insert("question".to_string(), question.to_string());
        let template_name = match &weather {
            Some(ctx) => {
                variables.insert(
                    "resolution_context".to_string(),
                    ctx.resolution_context.unwrap_or("").to_string(),
                );
                "extract_keywords_weather"
            }
            None => "extract_keywords",
        };
        let prompt = self.prompt_manager.render(template_name, &variables)?;
        tracing::debug!(
            prompt_name = %prompt.name,
            rendered_len = prompt.rendered_text.len(),
            "search-plan prompt rendered"
        );
        let cache_key = search_plan_cache_key(&prompt, cache_scope);
        if let Some(cached) = self
            .search_plan_cache
            .lock()
            .expect("search plan cache mutex")
            .get(&cache_key)
            .cloned()
        {
            tracing::debug!(
                cache_scope = cache_scope,
                keyword_count = cached.parsed.keywords.len(),
                search_query_count = cached.parsed.search_queries.len(),
                "search plan cache hit"
            );
            return Ok((
                cached.parsed.clone(),
                prompt,
                json!({
                    "provider": "search_plan_cache",
                    "cache_hit": true,
                    "cache_scope": cache_scope,
                    "parsed": cached.parsed,
                    "cached_raw": cached.raw,
                }),
            ));
        }

        let output = self
            .llm_provider
            .build_search_plan(&prompt, question)
            .await?;
        self.search_plan_cache
            .lock()
            .expect("search plan cache mutex")
            .insert(
                cache_key,
                CachedSearchPlan {
                    parsed: output.parsed.clone(),
                    raw: output.raw.clone(),
                },
            );
        tracing::debug!(
            keyword_count = output.parsed.keywords.len(),
            search_query_count = output.parsed.search_queries.len(),
            "search plan parsed from LLM output"
        );

        Ok((output.parsed, prompt, output.raw))
    }

    pub async fn analyze_evidence(
        &self,
        question: &str,
        selected_market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
    ) -> Result<(TradeDecision, PromptRecord, Value)> {
        self.analyze_evidence_with_position_context(
            question,
            selected_market,
            evidence,
            "Existing position: none. This is a new-entry analysis; do not recommend sell_yes or sell_no.",
        )
        .await
    }

    pub async fn analyze_position_evidence(
        &self,
        question: &str,
        selected_market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
        position_context: &str,
    ) -> Result<(TradeDecision, PromptRecord, Value)> {
        self.analyze_evidence_with_position_context(
            question,
            selected_market,
            evidence,
            position_context,
        )
        .await
    }

    async fn analyze_evidence_with_position_context(
        &self,
        question: &str,
        selected_market: Option<&MarketCandidate>,
        evidence: &[SearchResult],
        position_context: &str,
    ) -> Result<(TradeDecision, PromptRecord, Value)> {
        tracing::debug!(
            question_len = question.len(),
            selected_market_id = selected_market
                .map(|market| market.market_id.as_str())
                .unwrap_or("none"),
            evidence_count = evidence.len(),
            "rendering evidence-analysis prompt"
        );
        let mut variables = BTreeMap::new();
        variables.insert("question".to_string(), question.to_string());
        variables.insert(
            "market_question".to_string(),
            selected_market
                .map(|market| market.question.clone())
                .unwrap_or_else(|| "no selected market".to_string()),
        );
        variables.insert(
            "yes_price".to_string(),
            selected_market
                .and_then(|market| market.yes_price)
                .map(|price| price.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
        );
        variables.insert(
            "no_price".to_string(),
            selected_market
                .and_then(|market| market.no_price)
                .map(|price| price.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
        );
        variables.insert(
            "market_end_date".to_string(),
            selected_market
                .and_then(|market| market.end_date)
                .map(|end_date| end_date.to_rfc3339())
                .unwrap_or_else(|| "unknown".to_string()),
        );
        variables.insert(
            "market_description".to_string(),
            selected_market
                .and_then(|market| market.raw_market.get("description"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|description| !description.is_empty())
                .map(|description| truncate_market_description(description))
                .unwrap_or_else(|| "no description available".to_string()),
        );
        variables.insert("analysis_time".to_string(), Utc::now().to_rfc3339());
        variables.insert(
            "evidence".to_string(),
            evidence_summary(evidence, self.evidence_limit, self.use_full_content),
        );
        variables.insert("position_context".to_string(), position_context.to_string());
        // The judge (web_search=true) is told to actively search for current
        // decisive facts; the plain screener is told it has no browser. The
        // backend forces tool_choice=required when web_search is on, so the judge
        // really does run a live search before answering.
        let internet_boundary = if self.web_search {
            "- You HAVE a web_search tool and MUST use it: before estimating, search \
             the web for the current, decisive facts for this question (latest \
             price/score/result/lineup/official statement). Treat what you find as \
             primary evidence alongside the Evidence block below."
        } else {
            "- You have no web browser here. The Evidence block below is the \
             live web/search context retrieved for you — rely on it as your source \
             of truth for current facts."
        };
        variables.insert(
            "internet_boundary".to_string(),
            internet_boundary.to_string(),
        );

        let prompt = self
            .prompt_manager
            .render("analyze_search_evidence", &variables)?;
        tracing::debug!(
            prompt_name = %prompt.name,
            rendered_len = prompt.rendered_text.len(),
            "evidence-analysis prompt rendered"
        );
        // Fail safe: an LLM/provider error or unparseable JSON must degrade to a
        // conservative no_trade that is still recorded, never abort the run. A
        // hard error here would otherwise skip the risk/audit steps entirely.
        let mut output = match self
            .llm_provider
            .analyze_evidence(&prompt, question, selected_market, evidence)
            .await
        {
            Ok(output) => output,
            Err(error) => {
                tracing::warn!(
                    error = %format!("{error:#}"),
                    "evidence analysis failed; falling back to conservative no_trade"
                );
                let reasoning = format!(
                    "Evidence analysis did not produce a usable decision ({error:#}); defaulting to no_trade for capital preservation."
                );
                return Ok((
                    TradeDecision::conservative_no_trade(reasoning),
                    prompt,
                    serde_json::json!({ "error": format!("{error:#}") }),
                ));
            }
        };
        apply_evidence_quality_gate(&mut output.parsed, evidence, Utc::now());
        tracing::debug!(
            action = ?output.parsed.action,
            probability = output.parsed.probability,
            confidence = output.parsed.confidence,
            edge = ?output.parsed.edge,
            "trade decision parsed from LLM output"
        );

        Ok((output.parsed, prompt, output.raw))
    }
}

fn search_plan_cache_key(prompt: &PromptRecord, cache_scope: &str) -> String {
    format!(
        "{}:{}:{}",
        prompt.name,
        prompt.version,
        normalized_search_plan_scope(cache_scope)
    )
}

fn normalized_search_plan_scope(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn evidence_summary(evidence: &[SearchResult], limit: usize, use_full_content: bool) -> String {
    evidence_summary_at(evidence, Utc::now(), limit, use_full_content)
}

/// Gamma's `description` field states the market's actual resolution rules
/// (e.g. "resolves to 'Alberto Montes' if..."), which the bare question/title
/// often doesn't (confirmed live: bare UFC-matchup and "Team A vs Team B"
/// markets were being rejected as "unclear what YES represents" even though
/// this field, already fetched into `raw_market`, spells it out). Truncated
/// defensively — most are a few sentences, but nothing bounds Gamma's field
/// length, and this goes straight into every analysis prompt.
const MARKET_DESCRIPTION_MAX_CHARS: usize = 1500;

fn truncate_market_description(description: &str) -> String {
    if description.len() <= MARKET_DESCRIPTION_MAX_CHARS {
        return description.to_string();
    }
    let mut truncated = description
        .char_indices()
        .take_while(|(byte_index, _)| *byte_index < MARKET_DESCRIPTION_MAX_CHARS)
        .map(|(_, ch)| ch)
        .collect::<String>();
    truncated.push_str(" [truncated]");
    truncated
}

fn apply_evidence_quality_gate(
    decision: &mut TradeDecision,
    evidence: &[SearchResult],
    now: DateTime<Utc>,
) {
    if !matches!(
        decision.action,
        shared_types::TradeAction::BuyYes | shared_types::TradeAction::BuyNo
    ) {
        return;
    }

    let Some(reason) = evidence_quality_reject_reason(evidence, now) else {
        return;
    };

    decision.action = shared_types::TradeAction::NoTrade;
    decision.confidence = decision.confidence.min(0.60);
    decision.reasoning = format!(
        "{} Evidence quality gate downgraded the executable action to no_trade: {}.",
        decision.reasoning, reason
    );
}

fn evidence_quality_reject_reason(evidence: &[SearchResult], now: DateTime<Utc>) -> Option<String> {
    if evidence.is_empty() {
        return Some("no search evidence was available".to_string());
    }

    let ranked = ranked_evidence(evidence, now);
    let dated_count = ranked
        .iter()
        .filter(|item| item.item.published_at.is_some())
        .count();
    if dated_count == 0 {
        return Some("no evidence item had a publication timestamp".to_string());
    }

    let best_tier = ranked.iter().map(|item| item.source_tier.rank).min();
    if best_tier.is_some_and(|rank| rank >= 6) {
        return Some("best available source tier was social/secondary".to_string());
    }

    let fresh_high_quality_count = ranked
        .iter()
        .filter(|item| item.source_tier.rank <= 3 && item.age_days.is_some_and(|days| days <= 7))
        .count();
    if fresh_high_quality_count > 0 {
        return None;
    }

    let fresh_reputable_publishers = ranked
        .iter()
        .filter(|item| item.source_tier.rank <= 5 && item.age_days.is_some_and(|days| days <= 7))
        .map(|item| item.publisher.to_ascii_lowercase())
        .collect::<BTreeSet<_>>();
    if fresh_reputable_publishers.len() >= 2 {
        return None;
    }

    Some(
        "no high-quality source or two independent fresh market-data/aggregator publishers were found within the last 7 days"
            .to_string(),
    )
}

fn evidence_summary_at(
    evidence: &[SearchResult],
    now: DateTime<Utc>,
    limit: usize,
    use_full_content: bool,
) -> String {
    ranked_evidence(evidence, now)
        .into_iter()
        .take(limit)
        .enumerate()
        .map(|(index, ranked)| {
            let item = ranked.item;
            let content = if use_full_content {
                item.full_content.as_deref().unwrap_or(&item.content)
            } else {
                item.content.as_str()
            };
            let content = truncate_chars(content, FULL_CONTENT_MAX_CHARS);
            format!(
                "{}. [source={} publisher={} source_tier={} published_at={} age_days={} search_score={:.3}] {} ({})\n{}",
                index + 1,
                item.source,
                ranked.publisher,
                ranked.source_tier.label,
                item.published_at
                    .as_ref()
                    .map(|published_at| published_at.to_rfc3339())
                    .unwrap_or_else(|| "unknown".to_string()),
                ranked
                    .age_days
                    .map(|days| days.to_string())
                    .unwrap_or_else(|| "unknown".to_string()),
                item.score,
                item.title,
                item.url,
                content
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Truncates to at most `max_chars` characters, never splitting a multi-byte
/// UTF-8 character.
fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    text.chars().take(max_chars).collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct SourceTier {
    rank: u8,
    label: &'static str,
}

struct RankedEvidence<'a> {
    item: &'a SearchResult,
    publisher: String,
    source_tier: SourceTier,
    age_days: Option<i64>,
}

fn ranked_evidence(evidence: &[SearchResult], now: DateTime<Utc>) -> Vec<RankedEvidence<'_>> {
    let mut ranked = evidence
        .iter()
        .map(|item| {
            let publisher = evidence_publisher(item);
            let source_tier = source_tier(item);
            let age_days = item
                .published_at
                .as_ref()
                .map(|published_at| (now - *published_at).num_days().max(0));
            RankedEvidence {
                item,
                publisher,
                source_tier,
                age_days,
            }
        })
        .collect::<Vec<_>>();

    ranked.sort_by(compare_ranked_evidence);
    ranked
}

fn compare_ranked_evidence(left: &RankedEvidence<'_>, right: &RankedEvidence<'_>) -> Ordering {
    recency_bucket(left.age_days)
        .cmp(&recency_bucket(right.age_days))
        .then_with(|| left.source_tier.rank.cmp(&right.source_tier.rank))
        .then_with(|| {
            right
                .item
                .score
                .partial_cmp(&left.item.score)
                .unwrap_or(Ordering::Equal)
        })
}

fn recency_bucket(age_days: Option<i64>) -> u8 {
    match age_days {
        Some(days) if days <= 7 => 0,
        Some(days) if days <= 30 => 1,
        Some(days) if days <= 365 => 2,
        Some(_) => 3,
        None => 4,
    }
}

fn evidence_publisher(item: &SearchResult) -> String {
    item.title
        .rsplit_once(" - ")
        .map(|(_, publisher)| publisher.trim())
        .filter(|publisher| !publisher.is_empty())
        .map(ToString::to_string)
        .or_else(|| host_from_url(&item.url))
        .unwrap_or_else(|| item.source.clone())
}

/// Classify a source's reliability tier from the registrable domain of its URL
/// host only. Titles and the derived publisher string are attacker-controlled
/// (search results can put "Reuters" or "official" in any title), so they must
/// never grant a tier. A URL whose host does not match a known domain falls to
/// the lowest tier.
fn source_tier(item: &SearchResult) -> SourceTier {
    let Some(host) = host_from_url(&item.url) else {
        return SourceTier {
            rank: 7,
            label: "unknown_or_secondary",
        };
    };
    let host = host.to_ascii_lowercase();

    // Official: government, military, and international/governing-body domains.
    if host_has_suffix(&host, &[".gov", ".gov.uk", ".mil"])
        || host_matches_any(
            &host,
            &[
                "un.org",
                "who.int",
                "imf.org",
                "worldbank.org",
                "europa.eu",
                "fifa.com",
                "uefa.com",
                "mlb.com",
                "nba.com",
                "nfl.com",
                // Open-Meteo: free aggregator of official national
                // weather-model data (ECMWF/NOAA/DWD/etc), not itself a
                // government agency, but the numeric forecast it returns is a
                // direct model read, not an editorial claim — treated the
                // same as a government data feed. Covers both
                // `api.open-meteo.com` and `geocoding-api.open-meteo.com` via
                // the suffix match below.
                "open-meteo.com",
            ],
        )
    {
        return SourceTier {
            rank: 1,
            label: "official",
        };
    }

    if host_matches_any(
        &host,
        &[
            "reuters.com",
            "apnews.com",
            "ap.org",
            "bbc.com",
            "bbc.co.uk",
            "nytimes.com",
            "wsj.com",
            "bloomberg.com",
            "ft.com",
            "cnbc.com",
            "nbcnews.com",
            "abcnews.go.com",
            "cbsnews.com",
            "washingtonpost.com",
            "politico.com",
            "axios.com",
            "npr.org",
            "theguardian.com",
            "aljazeera.com",
        ],
    ) {
        return SourceTier {
            rank: 2,
            label: "wire_or_major",
        };
    }

    if host_matches_any(
        &host,
        &[
            "espn.com",
            "theathletic.com",
            "skysports.com",
            "si.com",
            "coindesk.com",
            "cointelegraph.com",
            "variety.com",
            "hollywoodreporter.com",
        ],
    ) {
        return SourceTier {
            rank: 3,
            label: "subject_specialist",
        };
    }

    if host_matches_any(
        &host,
        &[
            "polymarket.com",
            "kalshi.com",
            "predictit.org",
            "draftkings.com",
            "fanduel.com",
            "betfair.com",
            "oddschecker.com",
        ],
    ) {
        return SourceTier {
            rank: 4,
            label: "market_data_or_odds",
        };
    }

    if host_matches_any(
        &host,
        &[
            "news.google.com",
            "google.com",
            "news.yahoo.com",
            "yahoo.com",
            "msn.com",
            "bing.com",
        ],
    ) {
        return SourceTier {
            rank: 5,
            label: "aggregator",
        };
    }

    if host_matches_any(
        &host,
        &[
            "reddit.com",
            "x.com",
            "twitter.com",
            "youtube.com",
            "tiktok.com",
            "facebook.com",
            "instagram.com",
            "threads.net",
        ],
    ) {
        return SourceTier {
            rank: 6,
            label: "social",
        };
    }

    SourceTier {
        rank: 7,
        label: "unknown_or_secondary",
    }
}

/// True when `host` equals one of `domains` or is a subdomain of it
/// (e.g. `www.reuters.com` matches `reuters.com`), guarding against a suffix
/// like `notreuters.com` falsely matching `reuters.com`.
fn host_matches_any(host: &str, domains: &[&str]) -> bool {
    domains
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
}

/// True when `host` ends with one of the given TLD suffixes (e.g. `.gov`).
fn host_has_suffix(host: &str, suffixes: &[&str]) -> bool {
    suffixes.iter().any(|suffix| host.ends_with(suffix))
}

fn host_from_url(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = rest.split('/').next()?.trim().trim_start_matches("www.");
    (!host.is_empty()).then(|| host.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use llm_core::LlmOutput;
    use serde_json::json;
    use shared_types::TradeAction;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct CapturingLlmProvider {
        last_prompt: Arc<Mutex<Option<String>>>,
        search_plan_call_count: Arc<Mutex<usize>>,
    }

    #[async_trait::async_trait]
    impl LlmProvider for CapturingLlmProvider {
        async fn build_search_plan(
            &self,
            _prompt: &PromptRecord,
            question: &str,
        ) -> anyhow::Result<LlmOutput<SearchQueryPlan>> {
            *self
                .search_plan_call_count
                .lock()
                .expect("search plan count mutex") += 1;
            Ok(LlmOutput {
                parsed: SearchQueryPlan {
                    keywords: vec![question.to_string()],
                    search_queries: vec![format!("{question} latest")],
                },
                raw: json!({ "provider": "capturing" }),
            })
        }

        async fn analyze_evidence(
            &self,
            prompt: &PromptRecord,
            _question: &str,
            _market: Option<&MarketCandidate>,
            _evidence: &[SearchResult],
        ) -> anyhow::Result<LlmOutput<TradeDecision>> {
            *self.last_prompt.lock().expect("prompt mutex") = Some(prompt.rendered_text.clone());
            Ok(LlmOutput {
                parsed: TradeDecision {
                    action: TradeAction::NoTrade,
                    probability: 0.01,
                    market_probability: Some(0.01),
                    edge: Some(0.0),
                    confidence: 0.6,
                    reasoning: "test".to_string(),
                    supporting_evidence: Vec::new(),
                    opposing_evidence: Vec::new(),
                },
                raw: json!({}),
            })
        }
    }

    #[tokio::test]
    async fn market_search_plan_cache_reuses_keywords_by_market_id() {
        let prompt_dir = temp_prompt_dir("reasoning-engine-market-search-cache");
        std::fs::create_dir_all(&prompt_dir).expect("prompt dir");
        std::fs::write(
            prompt_dir.join("extract_keywords.txt"),
            "# version: v1\nQuestion: {{question}}\n",
        )
        .expect("prompt should write");
        let llm = CapturingLlmProvider::default();
        let call_count = Arc::clone(&llm.search_plan_call_count);
        let engine = ReasoningEngine::new(PromptManager::new(prompt_dir.clone()), Arc::new(llm));

        let first = engine
            .build_market_search_plan("market-1", "Will X happen?", None)
            .await
            .expect("first search plan should build");
        let second = engine
            .build_market_search_plan("market-1", "Will X happen? updated title", None)
            .await
            .expect("second search plan should use cache");

        assert_eq!(
            *call_count.lock().expect("search plan count mutex"),
            1,
            "same market id should only call the LLM once"
        );
        assert_eq!(first.0, second.0);
        assert_eq!(second.2["provider"], "search_plan_cache");
        assert_eq!(second.2["cache_hit"], true);
        let _ = std::fs::remove_dir_all(prompt_dir);
    }

    #[tokio::test]
    async fn weather_context_selects_weather_keyword_prompt() {
        let prompt_dir = temp_prompt_dir("reasoning-engine-weather-search-plan");
        std::fs::create_dir_all(&prompt_dir).expect("prompt dir");
        std::fs::write(
            prompt_dir.join("extract_keywords.txt"),
            "# version: v1\nQuestion: {{question}}\n",
        )
        .expect("prompt should write");
        std::fs::write(
            prompt_dir.join("extract_keywords_weather.txt"),
            "# version: v1\nQuestion: {{question}}\nResolution: {{resolution_context}}\n",
        )
        .expect("weather prompt should write");
        let llm = CapturingLlmProvider::default();
        let engine = ReasoningEngine::new(PromptManager::new(prompt_dir.clone()), Arc::new(llm));

        let (_, prompt, _) = engine
            .build_market_search_plan(
                "market-weather",
                "Will the highest temperature in London be 26°C on July 26?",
                Some(WeatherPromptContext {
                    resolution_context: Some("London City Airport Station (EGLC)"),
                }),
            )
            .await
            .expect("weather search plan should build");

        assert_eq!(prompt.name, "extract_keywords_weather");
        assert!(prompt.rendered_text.contains("London City Airport Station (EGLC)"));
        let _ = std::fs::remove_dir_all(prompt_dir);
    }

    #[tokio::test]
    async fn no_weather_context_uses_generic_keyword_prompt() {
        let prompt_dir = temp_prompt_dir("reasoning-engine-non-weather-search-plan");
        std::fs::create_dir_all(&prompt_dir).expect("prompt dir");
        std::fs::write(
            prompt_dir.join("extract_keywords.txt"),
            "# version: v1\nQuestion: {{question}}\n",
        )
        .expect("prompt should write");
        let llm = CapturingLlmProvider::default();
        let engine = ReasoningEngine::new(PromptManager::new(prompt_dir.clone()), Arc::new(llm));

        let (_, prompt, _) = engine
            .build_market_search_plan("market-sports", "Will Team A win?", None)
            .await
            .expect("search plan should build");

        assert_eq!(prompt.name, "extract_keywords");
        let _ = std::fs::remove_dir_all(prompt_dir);
    }

    #[test]
    fn evidence_summary_limits_items() {
        let evidence = (0..25)
            .map(|index| SearchResult {
                title: format!("title {index}"),
                content: "content".to_string(),
                url: format!("https://example.com/{index}"),
                source: "test".to_string(),
                author: None,
                published_at: None,
                score: 1.0,
                full_content: None,
            })
            .collect::<Vec<_>>();

        let summary = evidence_summary(&evidence, DEFAULT_EVIDENCE_LIMIT, false);

        assert!(summary.contains("20."));
        assert!(!summary.contains("21."));
        assert!(summary.contains("source_tier="));
        assert!(summary.contains("published_at="));
    }

    #[test]
    fn evidence_summary_prioritizes_recent_major_sources() {
        let now = DateTime::parse_from_rfc3339("2026-07-02T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let evidence = vec![
            SearchResult {
                title: "Old blog item".to_string(),
                content: "old".to_string(),
                url: "https://example-blog.test/old".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(400)),
                score: 0.99,
                full_content: None,
            },
            SearchResult {
                title: "Fresh official update - Reuters".to_string(),
                content: "fresh".to_string(),
                url: "https://www.reuters.com/world/fresh".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(1)),
                score: 0.10,
                full_content: None,
            },
        ];

        let summary = evidence_summary_at(&evidence, now, DEFAULT_EVIDENCE_LIMIT, false);

        assert!(summary.starts_with("1. [source=news publisher=Reuters source_tier=wire_or_major"));
    }

    #[test]
    fn evidence_summary_respects_raised_limit() {
        let evidence = (0..25)
            .map(|index| SearchResult {
                title: format!("title {index}"),
                content: "content".to_string(),
                url: format!("https://example.com/{index}"),
                source: "test".to_string(),
                author: None,
                published_at: None,
                score: 1.0,
                full_content: None,
            })
            .collect::<Vec<_>>();

        let summary = evidence_summary(&evidence, 25, false);

        assert!(summary.contains("25."));
    }

    #[test]
    fn evidence_summary_uses_full_content_when_enabled_and_present() {
        let evidence = vec![SearchResult {
            title: "title".to_string(),
            content: "short summary".to_string(),
            url: "https://example.com/a".to_string(),
            source: "test".to_string(),
            author: None,
            published_at: None,
            score: 1.0,
            full_content: Some("the full crawled document body".to_string()),
        }];

        let summary = evidence_summary(&evidence, DEFAULT_EVIDENCE_LIMIT, true);

        assert!(summary.contains("the full crawled document body"));
        assert!(!summary.contains("short summary"));
    }

    #[test]
    fn evidence_summary_falls_back_to_content_when_full_content_absent() {
        let evidence = vec![SearchResult {
            title: "title".to_string(),
            content: "short summary".to_string(),
            url: "https://example.com/a".to_string(),
            source: "test".to_string(),
            author: None,
            published_at: None,
            score: 1.0,
            full_content: None,
        }];

        let summary = evidence_summary(&evidence, DEFAULT_EVIDENCE_LIMIT, true);

        assert!(summary.contains("short summary"));
    }

    #[test]
    fn full_content_over_cap_is_truncated() {
        let long_content = "z".repeat(FULL_CONTENT_MAX_CHARS + 500);
        let evidence = vec![SearchResult {
            title: "title".to_string(),
            content: "short".to_string(),
            url: "https://example.com/a".to_string(),
            source: "test".to_string(),
            author: None,
            published_at: None,
            score: 1.0,
            full_content: Some(long_content),
        }];

        let summary = evidence_summary(&evidence, DEFAULT_EVIDENCE_LIMIT, true);

        assert_eq!(summary.matches('z').count(), FULL_CONTENT_MAX_CHARS);
    }

    #[test]
    fn source_tier_ignores_publisher_claimed_in_title() {
        // A blog cannot promote itself by putting "Reuters"/"official" in the title.
        let spoofed = SearchResult {
            title: "Result confirmed official - Reuters".to_string(),
            content: "spoof".to_string(),
            url: "https://totally-not-reuters.example/story".to_string(),
            source: "news".to_string(),
            author: None,
            published_at: Some(Utc::now()),
            score: 0.99,
            full_content: None,
        };
        assert_eq!(source_tier(&spoofed).rank, 7);

        // A lookalike subdomain suffix must not match the real domain.
        let lookalike = SearchResult {
            url: "https://notreuters.com/story".to_string(),
            ..spoofed.clone()
        };
        assert_eq!(source_tier(&lookalike).rank, 7);

        // The genuine domain (or a subdomain of it) is tier 2.
        let genuine = SearchResult {
            url: "https://www.reuters.com/story".to_string(),
            ..spoofed.clone()
        };
        assert_eq!(source_tier(&genuine).label, "wire_or_major");
    }

    #[test]
    fn source_tier_classifies_open_meteo_forecast_as_official() {
        let forecast = SearchResult {
            title: "Open-Meteo forecast for Seoul on 2026-07-22".to_string(),
            content: String::new(),
            url: "https://api.open-meteo.com/v1/forecast?latitude=37.57&longitude=126.98&daily=temperature_2m_max".to_string(),
            source: "weather".to_string(),
            author: None,
            published_at: None,
            score: 1.0,
            full_content: None,
        };
        assert_eq!(source_tier(&forecast).label, "official");

        let geocoding = SearchResult {
            url: "https://geocoding-api.open-meteo.com/v1/search?name=Seoul".to_string(),
            ..forecast
        };
        assert_eq!(source_tier(&geocoding).label, "official");
    }

    #[test]
    fn evidence_quality_gate_downgrades_buy_without_fresh_high_quality_source() {
        let now = DateTime::parse_from_rfc3339("2026-07-02T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let mut decision = TradeDecision {
            action: shared_types::TradeAction::BuyYes,
            probability: 0.70,
            market_probability: Some(0.60),
            edge: Some(0.10),
            confidence: 0.82,
            reasoning: "numeric edge".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let evidence = vec![SearchResult {
            title: "Betting odds roundup - Example Blog".to_string(),
            content: "odds".to_string(),
            url: "https://example-blog.test/odds".to_string(),
            source: "news".to_string(),
            author: None,
            published_at: Some(now - chrono::Duration::days(1)),
            score: 0.99,
            full_content: None,
        }];

        apply_evidence_quality_gate(&mut decision, &evidence, now);

        assert_eq!(decision.action, shared_types::TradeAction::NoTrade);
        assert!(decision.confidence <= 0.60);
        assert!(decision.reasoning.contains("Evidence quality gate"));
    }

    #[test]
    fn evidence_quality_gate_keeps_buy_with_fresh_major_source() {
        let now = DateTime::parse_from_rfc3339("2026-07-02T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let mut decision = TradeDecision {
            action: shared_types::TradeAction::BuyYes,
            probability: 0.70,
            market_probability: Some(0.60),
            edge: Some(0.10),
            confidence: 0.82,
            reasoning: "numeric edge".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let evidence = vec![SearchResult {
            title: "Official result confirmed - Reuters".to_string(),
            content: "confirmed".to_string(),
            url: "https://www.reuters.com/world/result".to_string(),
            source: "news".to_string(),
            author: None,
            published_at: Some(now - chrono::Duration::days(1)),
            score: 0.10,
            full_content: None,
        }];

        apply_evidence_quality_gate(&mut decision, &evidence, now);

        assert_eq!(decision.action, shared_types::TradeAction::BuyYes);
        assert_eq!(decision.confidence, 0.82);
    }

    #[test]
    fn evidence_quality_gate_keeps_buy_with_two_independent_fresh_aggregators() {
        let now = DateTime::parse_from_rfc3339("2026-07-13T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let mut decision = TradeDecision {
            action: shared_types::TradeAction::BuyNo,
            probability: 0.20,
            market_probability: None,
            edge: None,
            confidence: 0.60,
            reasoning: "corroborated result".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let evidence = vec![
            SearchResult {
                title: "Concrete result confirmed - Publisher One".to_string(),
                content: "same concrete result".to_string(),
                url: "https://news.google.com/articles/one".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(1)),
                score: 0.90,
                full_content: None,
            },
            SearchResult {
                title: "Concrete result independently confirmed - Publisher Two".to_string(),
                content: "same concrete result".to_string(),
                url: "https://news.google.com/articles/two".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(1)),
                score: 0.85,
                full_content: None,
            },
        ];

        apply_evidence_quality_gate(&mut decision, &evidence, now);

        assert_eq!(decision.action, shared_types::TradeAction::BuyNo);
        assert!(!decision.reasoning.contains("Evidence quality gate"));
    }

    #[test]
    fn evidence_quality_gate_keeps_buy_with_two_fresh_market_data_sources() {
        let now = DateTime::parse_from_rfc3339("2026-07-02T00:00:00Z")
            .expect("timestamp")
            .with_timezone(&Utc);
        let mut decision = TradeDecision {
            action: shared_types::TradeAction::BuyYes,
            probability: 0.70,
            market_probability: Some(0.60),
            edge: Some(0.10),
            confidence: 0.66,
            reasoning: "corroborated market-data edge".to_string(),
            supporting_evidence: Vec::new(),
            opposing_evidence: Vec::new(),
        };
        let evidence = vec![
            SearchResult {
                title: "Market odds update - DraftKings".to_string(),
                content: "odds".to_string(),
                url: "https://sportsbook.draftkings.com/event/example".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(1)),
                score: 0.90,
                full_content: None,
            },
            SearchResult {
                title: "Market odds update - FanDuel".to_string(),
                content: "odds".to_string(),
                url: "https://sportsbook.fanduel.com/event/example".to_string(),
                source: "news".to_string(),
                author: None,
                published_at: Some(now - chrono::Duration::days(1)),
                score: 0.80,
                full_content: None,
            },
        ];

        apply_evidence_quality_gate(&mut decision, &evidence, now);

        assert_eq!(decision.action, shared_types::TradeAction::BuyYes);
        assert_eq!(decision.confidence, 0.66);
    }

    #[tokio::test]
    async fn evidence_analysis_prompt_includes_market_end_date() {
        let prompt_dir = temp_prompt_dir("reasoning-engine-prompt-end-date");
        std::fs::create_dir_all(&prompt_dir).expect("prompt dir");
        std::fs::write(
            prompt_dir.join("analyze_search_evidence.txt"),
            "# version: test\nAnalysis time: {{analysis_time}}\nMarket end date: {{market_end_date}}\nEvidence: {{evidence}}\nExpired rule: expired markets must use no_trade.",
        )
        .expect("analysis prompt");
        std::fs::write(
            prompt_dir.join("extract_keywords.txt"),
            "# version: test\nQuestion: {{question}}",
        )
        .expect("keyword prompt");
        let llm = CapturingLlmProvider::default();
        let prompt_capture = Arc::clone(&llm.last_prompt);
        let engine = ReasoningEngine::new(PromptManager::new(prompt_dir.clone()), Arc::new(llm));
        let market = MarketCandidate {
            market_id: "hormuz".to_string(),
            condition_id: Some("0xhormuz".to_string()),
            question: "Strait of Hormuz traffic returns to normal by end of June?".to_string(),
            slug: None,
            yes_token_id: Some("yes".to_string()),
            no_token_id: Some("no".to_string()),
            yes_price: Some(0.0025),
            no_price: Some(0.9975),
            liquidity: Some(1_000.0),
            active: true,
            closed: false,
            accepting_orders: Some(true),
            price_updated_at: Some(Utc::now()),
            end_date: Some(
                DateTime::parse_from_rfc3339("2026-06-30T00:00:00Z")
                    .expect("end date")
                    .with_timezone(&Utc),
            ),
            match_score: 1.0,
            rationale: "test".to_string(),
            raw_market: json!({}),
            source_tag_ids: Vec::new(),
        };

        let _ = engine
            .analyze_evidence(
                &market.question,
                Some(&market),
                &[SearchResult {
                    title: "Post deadline report".to_string(),
                    content: "Traffic remained disrupted after the deadline.".to_string(),
                    url: "https://example.com/report".to_string(),
                    source: "news".to_string(),
                    author: None,
                    published_at: Some(Utc::now()),
                    score: 1.0,
                    full_content: None,
                }],
            )
            .await
            .expect("analysis should complete");

        let rendered = prompt_capture
            .lock()
            .expect("prompt mutex")
            .clone()
            .expect("prompt captured");
        assert!(rendered.contains("Market end date: 2026-06-30T00:00:00+00:00"));
        assert!(rendered.contains("expired markets must use no_trade"));
        let _ = std::fs::remove_dir_all(prompt_dir);
    }

    #[tokio::test]
    async fn evidence_analysis_prompt_includes_market_description() {
        let prompt_dir = temp_prompt_dir("reasoning-engine-prompt-description");
        std::fs::create_dir_all(&prompt_dir).expect("prompt dir");
        std::fs::write(
            prompt_dir.join("analyze_search_evidence.txt"),
            "# version: test\nDescription: {{market_description}}\nEvidence: {{evidence}}",
        )
        .expect("analysis prompt");
        std::fs::write(
            prompt_dir.join("extract_keywords.txt"),
            "# version: test\nQuestion: {{question}}",
        )
        .expect("keyword prompt");
        let llm = CapturingLlmProvider::default();
        let prompt_capture = Arc::clone(&llm.last_prompt);
        let engine = ReasoningEngine::new(PromptManager::new(prompt_dir.clone()), Arc::new(llm));
        let market = MarketCandidate {
            market_id: "ufc-fight".to_string(),
            condition_id: Some("0xufc".to_string()),
            question: "UFC Fight Night: Alberto Montes vs. Tommy McMillen".to_string(),
            slug: None,
            yes_token_id: Some("yes".to_string()),
            no_token_id: Some("no".to_string()),
            yes_price: Some(0.55),
            no_price: Some(0.45),
            liquidity: Some(1_000.0),
            active: true,
            closed: false,
            accepting_orders: Some(true),
            price_updated_at: Some(Utc::now()),
            end_date: None,
            match_score: 1.0,
            rationale: "test".to_string(),
            raw_market: json!({
                "description": "This market will resolve to 'Alberto Montes' if Alberto Montes is officially declared the winner."
            }),
            source_tag_ids: Vec::new(),
        };

        let _ = engine
            .analyze_evidence(&market.question, Some(&market), &[])
            .await
            .expect("analysis should complete");

        let rendered = prompt_capture
            .lock()
            .expect("prompt mutex")
            .clone()
            .expect("prompt captured");
        assert!(rendered.contains("resolve to 'Alberto Montes' if Alberto Montes is officially declared the winner"));
        let _ = std::fs::remove_dir_all(prompt_dir);
    }

    #[test]
    fn market_description_over_cap_is_truncated() {
        let long_description = "x".repeat(MARKET_DESCRIPTION_MAX_CHARS + 500);
        let truncated = truncate_market_description(&long_description);
        assert_eq!(truncated.len(), MARKET_DESCRIPTION_MAX_CHARS + " [truncated]".len());
        assert!(truncated.ends_with("[truncated]"));

        let short_description = "resolves to Alberto Montes if he wins.";
        assert_eq!(
            truncate_market_description(short_description),
            short_description
        );
    }

    fn temp_prompt_dir(name: &str) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        path
    }
}
