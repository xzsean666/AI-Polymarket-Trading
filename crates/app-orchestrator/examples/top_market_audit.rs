use anyhow::{Context, Result};
use app_orchestrator::{load_config, RunRequest, TradingAgent};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use shared_types::{ExecutionMode, MarketCandidate, OrderRequest, TradeAction};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> Result<()> {
    load_optional_env_files();

    let workspace = workspace_root();
    let limit = env_usize("AI_POLYMARKET_AUDIT_LIMIT", 1).max(1);
    let top_market_limit = env_usize("AI_POLYMARKET_AUDIT_TOP_MARKET_LIMIT", limit.max(100));
    let rank_filter = csv_usize_env("AI_POLYMARKET_AUDIT_RANKS");
    let concurrency = env_usize("AI_POLYMARKET_AUDIT_CONCURRENCY", 1).max(1);
    let market_timeout_seconds = env_usize("AI_POLYMARKET_AUDIT_MARKET_TIMEOUT_SECONDS", 240);
    let evidence_limit = env_usize("AI_POLYMARKET_AUDIT_EVIDENCE_LIMIT", 5).max(1);
    let max_order_amount = env_f64("AI_POLYMARKET_AUDIT_MAX_ORDER_AMOUNT", 1.0);
    let generated_at = Utc::now();
    let date_slug = generated_at.format("%Y-%m-%d").to_string();
    let data_dir = env_path(
        "AI_POLYMARKET_AUDIT_DATA_DIR",
        workspace.join("data/top-market-audit"),
    );
    let markdown_path = env_path(
        "AI_POLYMARKET_AUDIT_MARKDOWN",
        workspace.join(format!("docs/polymarket-top-market-audit-{date_slug}.md")),
    );
    let json_path = env_path(
        "AI_POLYMARKET_AUDIT_JSON",
        workspace.join(format!("docs/polymarket-top-market-audit-{date_slug}.json")),
    );

    let config_path = env_path(
        "AI_POLYMARKET_CONFIG",
        workspace.join("configs/production.example.toml"),
    );
    let mut config = load_config(&config_path).await?;
    config.application.default_execution_mode = ExecutionMode::DryRun;
    config.audit.directory = data_dir.join("audit");
    config.account.trading_records_directory = data_dir.join("trading-records");
    config.account.sync_positions_on_run = false;
    config.prompts.directory =
        env_path("AI_POLYMARKET_AUDIT_PROMPT_DIR", workspace.join("prompts"));
    if let Some(sources) =
        csv_env("AI_POLYMARKET_AUDIT_SOURCES").or_else(|| csv_env("AI_POLYMARKET_E2E_SOURCES"))
    {
        config.search_api.default_sources = sources;
    }

    let top_markets = fetch_top_markets(&config.polymarket.gamma_base_url, top_market_limit)
        .await
        .context("failed to fetch Polymarket top markets")?;
    let selection_limit = if rank_filter.is_some() {
        usize::MAX
    } else {
        limit
    };
    let selected_markets = top_markets
        .into_iter()
        .enumerate()
        .filter(|(index, _)| {
            rank_filter
                .as_ref()
                .is_none_or(|ranks| ranks.contains(&(index + 1)))
        })
        .take(selection_limit)
        .map(|(index, market)| (index + 1, market))
        .collect::<Vec<_>>();
    if selected_markets.is_empty() {
        anyhow::bail!("no usable top Polymarket markets found");
    }

    let agent = Arc::new(TradingAgent::from_config(config.clone())?);
    let semaphore = Arc::new(Semaphore::new(concurrency));
    let mut join_set = JoinSet::new();

    for (rank, market) in selected_markets.into_iter() {
        let agent = Arc::clone(&agent);
        let semaphore = Arc::clone(&semaphore);
        join_set.spawn(async move {
            let _permit = semaphore
                .acquire_owned()
                .await
                .expect("audit concurrency semaphore should not close");
            probe_market(
                agent,
                rank,
                market,
                max_order_amount,
                evidence_limit,
                market_timeout_seconds,
            )
            .await
        });
    }

    let make_report = |markets: Vec<MarketProbe>| AuditReport {
        generated_at,
        config_path: config_path.display().to_string(),
        limit,
        top_market_limit,
        concurrency,
        market_timeout_seconds,
        search_sources: config.search_api.default_sources.clone(),
        llm_provider: config.llm.provider.clone(),
        llm_model: config.llm.model.clone(),
        gamma_base_url: config.polymarket.gamma_base_url.clone(),
        data_dir: data_dir.display().to_string(),
        markets,
    };

    let mut markets = Vec::new();
    while let Some(result) = join_set.join_next().await {
        markets.push(result.context("top market probe task failed")?);
        markets.sort_by_key(|market| market.rank);
        let partial_report = make_report(markets.clone());
        write_report_files(&partial_report, &markdown_path, &json_path)?;
        println!(
            "completed={}/{} problem_markets={}",
            partial_report.markets.len(),
            limit,
            partial_report.problem_count()
        );
    }

    let report = make_report(markets);
    write_report_files(&report, &markdown_path, &json_path)?;
    println!("markdown_path={}", markdown_path.display());
    println!("json_path={}", json_path.display());
    println!("markets={}", report.markets.len());
    println!("problem_markets={}", report.problem_count());

    Ok(())
}

async fn probe_market(
    agent: Arc<TradingAgent>,
    rank: usize,
    top_market: TopMarket,
    max_order_amount: f64,
    evidence_limit: usize,
    market_timeout_seconds: usize,
) -> MarketProbe {
    let started_at = Utc::now();
    let start = Instant::now();
    let response = tokio::time::timeout(
        Duration::from_secs(market_timeout_seconds as u64),
        agent.run(RunRequest {
            question: top_market.question.clone(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(max_order_amount),
            search_sources: None,
            portfolio_snapshot: None,
        }),
    )
    .await;
    let duration_ms = start.elapsed().as_millis();

    match response {
        Ok(Ok(response)) => {
            let audit_path = response.audit_path.clone();
            let audit = std::fs::read_to_string(&audit_path)
                .ok()
                .and_then(|content| serde_json::from_str::<Value>(&content).ok());
            let search_plan = audit.as_ref().map(extract_search_plan).unwrap_or_default();
            let search_responses = audit
                .as_ref()
                .map(extract_search_responses)
                .unwrap_or_default();
            let evidence = audit
                .as_ref()
                .map(|value| extract_evidence_samples(value, evidence_limit))
                .unwrap_or_default();
            let evidence_quality = audit
                .as_ref()
                .map(|value| extract_evidence_quality(value, Utc::now()))
                .unwrap_or_default();
            let llm_output_excerpt = audit
                .as_ref()
                .and_then(extract_analysis_output_text)
                .map(|text| truncate(&text, 2_000));
            let selected_market = response.selected_market.as_ref().map(SelectedMarket::from);
            let order_request = response.order_request.as_ref().map(OrderSummary::from);
            let flags = build_flags(
                &top_market,
                response.selected_market.as_ref(),
                &response.decision,
                search_plan.keywords.len(),
                search_plan.search_queries.len(),
                evidence.len(),
                &evidence_quality,
            );
            let probability_gap_vs_top_yes = response.decision.probability - top_market.yes_price;
            let selected_matches_top_market = response
                .selected_market
                .as_ref()
                .is_some_and(|market| market_matches_top(market, &top_market));

            MarketProbe {
                rank,
                started_at,
                duration_ms,
                top_market,
                status: Some(format!("{:?}", response.status)),
                selected_market,
                selected_matches_top_market,
                decision: Some(DecisionSummary {
                    action: format!("{:?}", response.decision.action),
                    probability: response.decision.probability,
                    market_probability: response.decision.market_probability,
                    edge: response.decision.edge,
                    confidence: response.decision.confidence,
                    reasoning: response.decision.reasoning.clone(),
                    supporting_evidence: response
                        .decision
                        .supporting_evidence
                        .iter()
                        .map(EvidenceItemSummary::from)
                        .collect(),
                    opposing_evidence: response
                        .decision
                        .opposing_evidence
                        .iter()
                        .map(EvidenceItemSummary::from)
                        .collect(),
                }),
                probability_gap_vs_top_yes: Some(probability_gap_vs_top_yes),
                risk_reason_code: Some(response.risk_result.reason_code.clone()),
                order_request,
                search_plan,
                search_responses,
                evidence,
                evidence_quality,
                llm_output_excerpt,
                audit_path: Some(audit_path),
                error: None,
                flags,
            }
        }
        Ok(Err(error)) => MarketProbe {
            rank,
            started_at,
            duration_ms,
            top_market,
            status: None,
            selected_market: None,
            selected_matches_top_market: false,
            decision: None,
            probability_gap_vs_top_yes: None,
            risk_reason_code: None,
            order_request: None,
            search_plan: SearchPlanSummary::default(),
            search_responses: Vec::new(),
            evidence: Vec::new(),
            evidence_quality: EvidenceQualitySummary::default(),
            llm_output_excerpt: None,
            audit_path: None,
            error: Some(format!("{error:#}")),
            flags: vec!["workflow_error".to_string()],
        },
        Err(_) => MarketProbe {
            rank,
            started_at,
            duration_ms,
            top_market,
            status: None,
            selected_market: None,
            selected_matches_top_market: false,
            decision: None,
            probability_gap_vs_top_yes: None,
            risk_reason_code: None,
            order_request: None,
            search_plan: SearchPlanSummary::default(),
            search_responses: Vec::new(),
            evidence: Vec::new(),
            evidence_quality: EvidenceQualitySummary::default(),
            llm_output_excerpt: None,
            audit_path: None,
            error: Some(format!(
                "market probe exceeded timeout of {market_timeout_seconds} seconds"
            )),
            flags: vec!["workflow_timeout".to_string()],
        },
    }
}

async fn fetch_top_markets(base_url: &str, limit: usize) -> Result<Vec<TopMarket>> {
    let url = format!("{}/markets", base_url.trim_end_matches('/'));
    let markets: Vec<Value> = reqwest::Client::new()
        .get(url)
        .query(&[
            ("active", "true"),
            ("closed", "false"),
            ("limit", &limit.to_string()),
            ("order", "volumeNum"),
            ("ascending", "false"),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(markets
        .into_iter()
        .filter_map(parse_top_market)
        .collect::<Vec<_>>())
}

fn parse_top_market(value: Value) -> Option<TopMarket> {
    if value.get("active").and_then(Value::as_bool) != Some(true)
        || value.get("closed").and_then(Value::as_bool) != Some(false)
        || value.get("acceptingOrders").and_then(Value::as_bool) != Some(true)
    {
        return None;
    }

    let token_ids = parse_string_array(value.get("clobTokenIds"))?;
    let prices = parse_number_array(value.get("outcomePrices"))?;
    Some(TopMarket {
        id: read_string(&value, "id")?,
        condition_id: read_string(&value, "conditionId"),
        question: read_string(&value, "question")?,
        slug: read_string(&value, "slug"),
        yes_token_id: token_ids.first()?.clone(),
        no_token_id: token_ids.get(1)?.clone(),
        yes_price: *prices.first()?,
        no_price: *prices.get(1)?,
        liquidity: read_number(&value, "liquidityNum")
            .or_else(|| read_number(&value, "liquidityClob"))
            .or_else(|| read_number(&value, "liquidity")),
        volume: read_number(&value, "volumeNum").or_else(|| read_number(&value, "volume")),
        end_date: read_string(&value, "endDate"),
    })
}

fn extract_search_plan(audit: &Value) -> SearchPlanSummary {
    let plan = &audit["search_evidence"]["query_plan"];
    SearchPlanSummary {
        keywords: string_array(&plan["keywords"]),
        search_queries: string_array(&plan["search_queries"]),
    }
}

fn extract_search_responses(audit: &Value) -> Vec<SearchResponseSummary> {
    audit["search_evidence"]["responses"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|response| SearchResponseSummary {
            query: response["query"].as_str().unwrap_or_default().to_string(),
            total_results: response["total_results"]
                .as_u64()
                .map(|value| value as usize),
            returned_results: response["results"]
                .as_array()
                .map_or(0, |results| results.len()),
            source_statuses: response["source_statuses"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|status| SourceStatusSummary {
                    source: status["source"].as_str().unwrap_or_default().to_string(),
                    state: status["state"].as_str().unwrap_or_default().to_string(),
                    count: status["count"].as_u64().map(|value| value as usize),
                    error: status["error"].as_str().map(ToString::to_string),
                })
                .collect(),
        })
        .collect()
}

fn extract_evidence_samples(audit: &Value, limit: usize) -> Vec<SearchEvidenceSummary> {
    let mut evidence = Vec::new();
    for response in audit["search_evidence"]["responses"]
        .as_array()
        .into_iter()
        .flatten()
    {
        for result in response["results"].as_array().into_iter().flatten() {
            let source = result["source"].as_str().unwrap_or_default().to_string();
            let title = result["title"].as_str().unwrap_or_default().to_string();
            let url = result["url"].as_str().unwrap_or_default().to_string();
            let publisher = evidence_publisher(&title, &url, &source);
            let source_tier = source_tier(&source, &title, &url, &publisher);
            evidence.push(SearchEvidenceSummary {
                query: response["query"].as_str().unwrap_or_default().to_string(),
                source,
                publisher,
                source_tier: source_tier.label.to_string(),
                title,
                url,
                published_at: result["published_at"].as_str().map(ToString::to_string),
                score: result["score"].as_f64(),
                content_excerpt: truncate(result["content"].as_str().unwrap_or_default(), 500),
            });
        }
    }
    let now = Utc::now();
    evidence.sort_by(|left, right| compare_evidence_samples(left, right, now));
    evidence.truncate(limit);
    evidence
}

fn extract_evidence_quality(audit: &Value, now: DateTime<Utc>) -> EvidenceQualitySummary {
    let mut total_results = 0usize;
    let mut dated_results = 0usize;
    let mut fresh_7d_results = 0usize;
    let mut recent_30d_results = 0usize;
    let mut stale_over_365d_results = 0usize;
    let mut missing_date_results = 0usize;
    let mut newest_published_at: Option<DateTime<Utc>> = None;
    let mut oldest_published_at: Option<DateTime<Utc>> = None;
    let mut source_tier_counts = BTreeMap::<String, (u8, usize)>::new();
    let mut publisher_counts = BTreeMap::<String, usize>::new();
    let mut best_source_tier: Option<SourceTierInfo> = None;

    for response in audit["search_evidence"]["responses"]
        .as_array()
        .into_iter()
        .flatten()
    {
        for result in response["results"].as_array().into_iter().flatten() {
            total_results += 1;
            let source = result["source"].as_str().unwrap_or_default();
            let title = result["title"].as_str().unwrap_or_default();
            let url = result["url"].as_str().unwrap_or_default();
            let publisher = evidence_publisher(title, url, source);
            let tier = source_tier(source, title, url, &publisher);

            let entry = source_tier_counts
                .entry(tier.label.to_string())
                .or_insert((tier.rank, 0));
            entry.1 += 1;
            *publisher_counts.entry(publisher).or_insert(0) += 1;
            if best_source_tier
                .as_ref()
                .is_none_or(|best| tier.rank < best.rank)
            {
                best_source_tier = Some(tier);
            }

            let Some(published_at) = result["published_at"]
                .as_str()
                .and_then(parse_utc_timestamp)
            else {
                missing_date_results += 1;
                continue;
            };
            dated_results += 1;
            newest_published_at = Some(
                newest_published_at
                    .map(|newest| newest.max(published_at))
                    .unwrap_or(published_at),
            );
            oldest_published_at = Some(
                oldest_published_at
                    .map(|oldest| oldest.min(published_at))
                    .unwrap_or(published_at),
            );

            let age_days = (now - published_at).num_days().max(0);
            if age_days <= 7 {
                fresh_7d_results += 1;
            }
            if age_days <= 30 {
                recent_30d_results += 1;
            }
            if age_days > 365 {
                stale_over_365d_results += 1;
            }
        }
    }

    let mut source_tier_counts = source_tier_counts
        .into_iter()
        .map(|(tier, (rank, count))| SourceTierCount { tier, rank, count })
        .collect::<Vec<_>>();
    source_tier_counts.sort_by_key(|item| item.rank);

    let mut top_publishers = publisher_counts
        .into_iter()
        .map(|(publisher, count)| PublisherCount { publisher, count })
        .collect::<Vec<_>>();
    top_publishers.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.publisher.cmp(&right.publisher))
    });
    top_publishers.truncate(8);

    EvidenceQualitySummary {
        total_results,
        dated_results,
        fresh_7d_results,
        recent_30d_results,
        stale_over_365d_results,
        missing_date_results,
        newest_published_at: newest_published_at.map(|value| value.to_rfc3339()),
        oldest_published_at: oldest_published_at.map(|value| value.to_rfc3339()),
        best_source_tier: best_source_tier.as_ref().map(|tier| tier.label.to_string()),
        best_source_tier_rank: best_source_tier.map(|tier| tier.rank),
        source_tier_counts,
        top_publishers,
    }
}

fn extract_analysis_output_text(audit: &Value) -> Option<String> {
    let output = audit["llm_outputs"].as_array()?.get(1)?;
    extract_response_text(output)
}

fn extract_response_text(response: &Value) -> Option<String> {
    if let Some(text) = response.get("output_text").and_then(Value::as_str) {
        return Some(text.to_string());
    }
    if let Some(text) = response
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
    {
        return Some(text.to_string());
    }
    let output = response.get("output")?.as_array()?;
    let mut pieces = Vec::new();
    for item in output {
        for content in item.get("content").and_then(Value::as_array)? {
            if let Some(text) = content.get("text").and_then(Value::as_str) {
                pieces.push(text.to_string());
            }
        }
    }
    (!pieces.is_empty()).then(|| pieces.join("\n"))
}

fn build_flags(
    top_market: &TopMarket,
    selected_market: Option<&MarketCandidate>,
    decision: &shared_types::TradeDecision,
    keyword_count: usize,
    search_query_count: usize,
    evidence_count: usize,
    evidence_quality: &EvidenceQualitySummary,
) -> Vec<String> {
    let mut flags = Vec::new();
    if selected_market.is_none() {
        flags.push("missing_selected_market".to_string());
    } else if !selected_market.is_some_and(|market| market_matches_top(market, top_market)) {
        flags.push("selected_market_mismatch".to_string());
    }
    if keyword_count == 0 {
        flags.push("missing_keywords".to_string());
    }
    if search_query_count == 0 {
        flags.push("missing_search_queries".to_string());
    }
    if evidence_count == 0 {
        flags.push("no_search_evidence".to_string());
    }
    if evidence_quality.total_results > 0 && evidence_quality.dated_results == 0 {
        flags.push("missing_evidence_dates".to_string());
    }
    if evidence_quality.total_results > 0 && evidence_quality.fresh_7d_results == 0 {
        flags.push("no_fresh_evidence".to_string());
    }
    if evidence_quality
        .best_source_tier_rank
        .is_some_and(|rank| rank >= 5)
    {
        flags.push("weak_source_quality".to_string());
    }
    if !decision.probability.is_finite() || !(0.0..=1.0).contains(&decision.probability) {
        flags.push("invalid_probability".to_string());
    }
    if decision.confidence < 0.60 {
        flags.push("low_confidence".to_string());
    }
    if let Some(edge) = decision.edge {
        let expected_edge = match decision.action {
            TradeAction::SellYes => top_market.yes_price - decision.probability,
            TradeAction::BuyNo => (1.0 - decision.probability) - top_market.no_price,
            TradeAction::SellNo => top_market.no_price - (1.0 - decision.probability),
            TradeAction::BuyYes | TradeAction::NoTrade | TradeAction::NeedsReview => {
                decision.probability - top_market.yes_price
            }
        };
        if (edge - expected_edge).abs() > 0.03 {
            flags.push("edge_price_mismatch".to_string());
        }
    }
    flags
}

fn market_matches_top(market: &MarketCandidate, top_market: &TopMarket) -> bool {
    market.market_id == top_market.id
        || market.condition_id.as_deref() == top_market.condition_id.as_deref()
        || (market.yes_token_id.as_deref() == Some(top_market.yes_token_id.as_str())
            && market.no_token_id.as_deref() == Some(top_market.no_token_id.as_str()))
}

fn write_report_files(report: &AuditReport, markdown_path: &Path, json_path: &Path) -> Result<()> {
    if let Some(parent) = markdown_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if let Some(parent) = json_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::write(markdown_path, render_markdown(report))?;
    std::fs::write(json_path, serde_json::to_vec_pretty(report)?)?;
    Ok(())
}

fn render_markdown(report: &AuditReport) -> String {
    let mut output = String::new();
    writeln!(output, "# Polymarket Top Market Audit").unwrap();
    writeln!(output).unwrap();
    writeln!(output, "- Generated at: {}", report.generated_at).unwrap();
    writeln!(output, "- Config: `{}`", report.config_path).unwrap();
    writeln!(
        output,
        "- LLM: `{}` / `{}`",
        report.llm_provider, report.llm_model
    )
    .unwrap();
    writeln!(
        output,
        "- Search sources: `{}`",
        report.search_sources.join(", ")
    )
    .unwrap();
    writeln!(output, "- Limit: `{}`", report.limit).unwrap();
    writeln!(
        output,
        "- Top market fetch limit: `{}`",
        report.top_market_limit
    )
    .unwrap();
    writeln!(output, "- Concurrency: `{}`", report.concurrency).unwrap();
    writeln!(
        output,
        "- Per-market timeout seconds: `{}`",
        report.market_timeout_seconds
    )
    .unwrap();
    writeln!(output, "- Problem markets: `{}`", report.problem_count()).unwrap();
    writeln!(output).unwrap();

    writeln!(output, "## Summary").unwrap();
    writeln!(output).unwrap();
    writeln!(
        output,
        "| # | Top Market | YES | NO | Match | AI P(YES) | Gap | Action | Conf | Risk | Evidence | Fresh 7d | Best Source | Flags |"
    )
    .unwrap();
    writeln!(
        output,
        "|---:|---|---:|---:|---|---:|---:|---|---:|---|---:|---:|---|---|"
    )
    .unwrap();
    for market in &report.markets {
        writeln!(
            output,
            "| {} | {} | {:.4} | {:.4} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            market.rank,
            md(truncate(&market.top_market.question, 80)),
            market.top_market.yes_price,
            market.top_market.no_price,
            if market.selected_matches_top_market {
                "yes"
            } else {
                "no"
            },
            market
                .decision
                .as_ref()
                .map(|decision| format!("{:.4}", decision.probability))
                .unwrap_or_else(|| "n/a".to_string()),
            market
                .probability_gap_vs_top_yes
                .map(|gap| format!("{gap:.4}"))
                .unwrap_or_else(|| "n/a".to_string()),
            market
                .decision
                .as_ref()
                .map(|decision| decision.action.as_str())
                .unwrap_or("n/a"),
            market
                .decision
                .as_ref()
                .map(|decision| format!("{:.2}", decision.confidence))
                .unwrap_or_else(|| "n/a".to_string()),
            market.risk_reason_code.as_deref().unwrap_or("n/a"),
            market.evidence.len(),
            market.evidence_quality.fresh_7d_results,
            market
                .evidence_quality
                .best_source_tier
                .as_deref()
                .unwrap_or("n/a"),
            md(market.flags.join(", "))
        )
        .unwrap();
    }
    writeln!(output).unwrap();

    for market in &report.markets {
        writeln!(
            output,
            "## {}. {}",
            market.rank,
            md(&market.top_market.question)
        )
        .unwrap();
        writeln!(output).unwrap();
        writeln!(output, "- Top market ID: `{}`", market.top_market.id).unwrap();
        writeln!(
            output,
            "- Condition ID: `{}`",
            market
                .top_market
                .condition_id
                .as_deref()
                .unwrap_or("unknown")
        )
        .unwrap();
        writeln!(
            output,
            "- YES/NO price: `{:.4}` / `{:.4}`",
            market.top_market.yes_price, market.top_market.no_price
        )
        .unwrap();
        writeln!(output, "- Duration: `{} ms`", market.duration_ms).unwrap();
        writeln!(
            output,
            "- Audit path: `{}`",
            market.audit_path.as_deref().unwrap_or("n/a")
        )
        .unwrap();
        if let Some(error) = &market.error {
            writeln!(output, "- Error: `{}`", md(error)).unwrap();
        }
        if !market.flags.is_empty() {
            writeln!(output, "- Flags: `{}`", md(market.flags.join(", "))).unwrap();
        }
        writeln!(output).unwrap();

        writeln!(output, "### Market Selection").unwrap();
        match &market.selected_market {
            Some(selected) => {
                writeln!(output, "- Selected ID: `{}`", selected.market_id).unwrap();
                writeln!(
                    output,
                    "- Selected condition: `{}`",
                    selected.condition_id.as_deref().unwrap_or("unknown")
                )
                .unwrap();
                writeln!(output, "- Selected question: {}", md(&selected.question)).unwrap();
                writeln!(
                    output,
                    "- Matches top market: `{}`",
                    market.selected_matches_top_market
                )
                .unwrap();
            }
            None => {
                writeln!(output, "- No market selected.").unwrap();
            }
        }
        writeln!(output).unwrap();

        writeln!(output, "### Search Plan").unwrap();
        writeln!(
            output,
            "- Keywords: `{}`",
            md(market.search_plan.keywords.join(", "))
        )
        .unwrap();
        writeln!(output, "- Queries:").unwrap();
        for query in &market.search_plan.search_queries {
            writeln!(output, "  - {}", md(query)).unwrap();
        }
        writeln!(output).unwrap();

        writeln!(output, "### Search Responses").unwrap();
        writeln!(output, "| Query | Returned | Total | Source Statuses |").unwrap();
        writeln!(output, "|---|---:|---:|---|").unwrap();
        for response in &market.search_responses {
            writeln!(
                output,
                "| {} | {} | {} | {} |",
                md(truncate(&response.query, 80)),
                response.returned_results,
                response
                    .total_results
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "n/a".to_string()),
                md(response.status_text())
            )
            .unwrap();
        }
        writeln!(output).unwrap();

        writeln!(output, "### Evidence Quality").unwrap();
        writeln!(
            output,
            "- Results: `{}` total, `{}` dated, `{}` fresh within 7d, `{}` recent within 30d, `{}` older than 365d, `{}` missing dates",
            market.evidence_quality.total_results,
            market.evidence_quality.dated_results,
            market.evidence_quality.fresh_7d_results,
            market.evidence_quality.recent_30d_results,
            market.evidence_quality.stale_over_365d_results,
            market.evidence_quality.missing_date_results
        )
        .unwrap();
        writeln!(
            output,
            "- Time range: `{}` to `{}`",
            market
                .evidence_quality
                .oldest_published_at
                .as_deref()
                .unwrap_or("n/a"),
            market
                .evidence_quality
                .newest_published_at
                .as_deref()
                .unwrap_or("n/a")
        )
        .unwrap();
        writeln!(
            output,
            "- Best source tier: `{}`",
            market
                .evidence_quality
                .best_source_tier
                .as_deref()
                .unwrap_or("n/a")
        )
        .unwrap();
        if !market.evidence_quality.source_tier_counts.is_empty() {
            let counts = market
                .evidence_quality
                .source_tier_counts
                .iter()
                .map(|item| format!("{}={}", item.tier, item.count))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(output, "- Source tiers: `{}`", md(counts)).unwrap();
        }
        if !market.evidence_quality.top_publishers.is_empty() {
            let publishers = market
                .evidence_quality
                .top_publishers
                .iter()
                .map(|item| format!("{}={}", item.publisher, item.count))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(output, "- Top publishers: `{}`", md(publishers)).unwrap();
        }
        writeln!(output).unwrap();

        writeln!(output, "### Evidence Sample").unwrap();
        writeln!(
            output,
            "| Source | Publisher | Tier | Published | Title | URL |"
        )
        .unwrap();
        writeln!(output, "|---|---|---|---|---|---|").unwrap();
        for evidence in &market.evidence {
            writeln!(
                output,
                "| {} | {} | {} | {} | {} | {} |",
                md(&evidence.source),
                md(&evidence.publisher),
                md(&evidence.source_tier),
                md(evidence.published_at.as_deref().unwrap_or("n/a")),
                md(truncate(&evidence.title, 120)),
                md(&evidence.url)
            )
            .unwrap();
        }
        writeln!(output).unwrap();

        writeln!(output, "### LLM Decision").unwrap();
        if let Some(decision) = &market.decision {
            writeln!(output, "- Action: `{}`", decision.action).unwrap();
            writeln!(output, "- Probability YES: `{:.4}`", decision.probability).unwrap();
            writeln!(output, "- Confidence: `{:.4}`", decision.confidence).unwrap();
            writeln!(
                output,
                "- Edge: `{}`",
                decision
                    .edge
                    .map(|edge| format!("{edge:.4}"))
                    .unwrap_or_else(|| "n/a".to_string())
            )
            .unwrap();
            writeln!(output, "- Reasoning: {}", md(&decision.reasoning)).unwrap();
        }
        if let Some(text) = &market.llm_output_excerpt {
            writeln!(output).unwrap();
            writeln!(output, "LLM raw output excerpt:").unwrap();
            writeln!(output).unwrap();
            writeln!(output, "```json").unwrap();
            writeln!(output, "{}", text).unwrap();
            writeln!(output, "```").unwrap();
        }
        writeln!(output).unwrap();
    }

    output
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct AuditReport {
    generated_at: DateTime<Utc>,
    config_path: String,
    limit: usize,
    top_market_limit: usize,
    concurrency: usize,
    market_timeout_seconds: usize,
    search_sources: Vec<String>,
    llm_provider: String,
    llm_model: String,
    gamma_base_url: String,
    data_dir: String,
    markets: Vec<MarketProbe>,
}

impl AuditReport {
    fn problem_count(&self) -> usize {
        self.markets
            .iter()
            .filter(|market| {
                market.error.is_some() || market.flags.iter().any(|flag| flag != "low_confidence")
            })
            .count()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MarketProbe {
    rank: usize,
    started_at: DateTime<Utc>,
    duration_ms: u128,
    top_market: TopMarket,
    status: Option<String>,
    selected_market: Option<SelectedMarket>,
    selected_matches_top_market: bool,
    decision: Option<DecisionSummary>,
    probability_gap_vs_top_yes: Option<f64>,
    risk_reason_code: Option<String>,
    order_request: Option<OrderSummary>,
    search_plan: SearchPlanSummary,
    search_responses: Vec<SearchResponseSummary>,
    evidence: Vec<SearchEvidenceSummary>,
    evidence_quality: EvidenceQualitySummary,
    llm_output_excerpt: Option<String>,
    audit_path: Option<String>,
    error: Option<String>,
    flags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TopMarket {
    id: String,
    condition_id: Option<String>,
    question: String,
    slug: Option<String>,
    yes_token_id: String,
    no_token_id: String,
    yes_price: f64,
    no_price: f64,
    liquidity: Option<f64>,
    volume: Option<f64>,
    end_date: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SelectedMarket {
    market_id: String,
    condition_id: Option<String>,
    question: String,
    yes_price: Option<f64>,
    no_price: Option<f64>,
    yes_token_id: Option<String>,
    no_token_id: Option<String>,
}

impl From<&MarketCandidate> for SelectedMarket {
    fn from(market: &MarketCandidate) -> Self {
        Self {
            market_id: market.market_id.clone(),
            condition_id: market.condition_id.clone(),
            question: market.question.clone(),
            yes_price: market.yes_price,
            no_price: market.no_price,
            yes_token_id: market.yes_token_id.clone(),
            no_token_id: market.no_token_id.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct OrderSummary {
    market_id: String,
    token_id: String,
    side: String,
    price: f64,
    amount: f64,
}

impl From<&OrderRequest> for OrderSummary {
    fn from(order: &OrderRequest) -> Self {
        Self {
            market_id: order.market_id.clone(),
            token_id: order.token_id.clone(),
            side: format!("{:?}", order.side),
            price: order.price,
            amount: order.amount,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct DecisionSummary {
    action: String,
    probability: f64,
    market_probability: Option<f64>,
    edge: Option<f64>,
    confidence: f64,
    reasoning: String,
    supporting_evidence: Vec<EvidenceItemSummary>,
    opposing_evidence: Vec<EvidenceItemSummary>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct EvidenceItemSummary {
    source: String,
    title: String,
    url: String,
    summary: String,
}

impl From<&shared_types::EvidenceItem> for EvidenceItemSummary {
    fn from(item: &shared_types::EvidenceItem) -> Self {
        Self {
            source: item.source.clone(),
            title: item.title.clone(),
            url: item.url.clone(),
            summary: item.summary.clone(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct SearchPlanSummary {
    keywords: Vec<String>,
    search_queries: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SearchResponseSummary {
    query: String,
    total_results: Option<usize>,
    returned_results: usize,
    source_statuses: Vec<SourceStatusSummary>,
}

impl SearchResponseSummary {
    fn status_text(&self) -> String {
        self.source_statuses
            .iter()
            .map(|status| {
                format!(
                    "{}:{}{}",
                    status.source,
                    status.state,
                    status
                        .count
                        .map(|count| format!("({count})"))
                        .unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SourceStatusSummary {
    source: String,
    state: String,
    count: Option<usize>,
    error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SearchEvidenceSummary {
    query: String,
    source: String,
    publisher: String,
    source_tier: String,
    title: String,
    url: String,
    published_at: Option<String>,
    score: Option<f64>,
    content_excerpt: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct EvidenceQualitySummary {
    total_results: usize,
    dated_results: usize,
    fresh_7d_results: usize,
    recent_30d_results: usize,
    stale_over_365d_results: usize,
    missing_date_results: usize,
    newest_published_at: Option<String>,
    oldest_published_at: Option<String>,
    best_source_tier: Option<String>,
    best_source_tier_rank: Option<u8>,
    source_tier_counts: Vec<SourceTierCount>,
    top_publishers: Vec<PublisherCount>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SourceTierCount {
    tier: String,
    rank: u8,
    count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PublisherCount {
    publisher: String,
    count: usize,
}

#[derive(Clone, Debug)]
struct SourceTierInfo {
    rank: u8,
    label: &'static str,
}

fn evidence_publisher(title: &str, url: &str, source: &str) -> String {
    title
        .rsplit_once(" - ")
        .map(|(_, publisher)| publisher.trim())
        .filter(|publisher| !publisher.is_empty())
        .map(ToString::to_string)
        .or_else(|| host_from_url(url))
        .unwrap_or_else(|| source.to_string())
}

fn source_tier(source: &str, title: &str, url: &str, publisher: &str) -> SourceTierInfo {
    let host = host_from_url(url).unwrap_or_default();
    let haystack = format!(
        "{} {} {} {}",
        source.to_ascii_lowercase(),
        title.to_ascii_lowercase(),
        host.to_ascii_lowercase(),
        publisher.to_ascii_lowercase()
    );

    if text_contains_any(
        &haystack,
        &[
            ".gov",
            "fifa.com",
            "uefa.com",
            "mlb.com",
            "nba.com",
            "nfl.com",
            "sec.gov",
            "federalreserve.gov",
            "bls.gov",
            "bea.gov",
            "census.gov",
            "who.int",
            "un.org",
            "official",
        ],
    ) {
        return SourceTierInfo {
            rank: 1,
            label: "official",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "reuters",
            "associated press",
            "apnews",
            "bbc",
            "new york times",
            "nytimes",
            "wall street journal",
            "wsj",
            "bloomberg",
            "financial times",
            "ft.com",
            "cnbc",
            "nbc news",
            "nbcnews",
            "abc news",
            "cbs news",
            "washington post",
            "politico",
            "axios",
            "npr",
            "the guardian",
            "al jazeera",
        ],
    ) {
        return SourceTierInfo {
            rank: 2,
            label: "wire_or_major",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "espn",
            "the athletic",
            "skysports",
            "sky sports",
            "sports illustrated",
            "coindesk",
            "coin desk",
            "cointelegraph",
            "variety",
            "hollywood reporter",
        ],
    ) {
        return SourceTierInfo {
            rank: 3,
            label: "subject_specialist",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "polymarket",
            "kalshi",
            "predictit",
            "odds",
            "betting",
            "sportsbook",
            "draftkings",
            "fanduel",
            "betfair",
        ],
    ) {
        return SourceTierInfo {
            rank: 4,
            label: "market_data_or_odds",
        };
    }

    if text_contains_any(
        &haystack,
        &["news.google.com", "google news", "yahoo", "msn"],
    ) {
        return SourceTierInfo {
            rank: 5,
            label: "aggregator",
        };
    }

    if text_contains_any(
        &haystack,
        &[
            "reddit",
            "x.com",
            "twitter",
            "youtube",
            "tiktok",
            "facebook",
            "instagram",
            "threads",
        ],
    ) {
        return SourceTierInfo {
            rank: 6,
            label: "social",
        };
    }

    SourceTierInfo {
        rank: 7,
        label: "unknown_or_secondary",
    }
}

fn text_contains_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}

fn host_from_url(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = rest.split('/').next()?.trim().trim_start_matches("www.");
    (!host.is_empty()).then(|| host.to_string())
}

fn parse_utc_timestamp(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn compare_evidence_samples(
    left: &SearchEvidenceSummary,
    right: &SearchEvidenceSummary,
    now: DateTime<Utc>,
) -> std::cmp::Ordering {
    recency_bucket(age_days(left.published_at.as_deref(), now))
        .cmp(&recency_bucket(age_days(
            right.published_at.as_deref(),
            now,
        )))
        .then_with(|| {
            source_tier_rank(&left.source_tier).cmp(&source_tier_rank(&right.source_tier))
        })
        .then_with(|| {
            right
                .score
                .unwrap_or_default()
                .partial_cmp(&left.score.unwrap_or_default())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}

fn age_days(value: Option<&str>, now: DateTime<Utc>) -> Option<i64> {
    value
        .and_then(parse_utc_timestamp)
        .map(|published_at| (now - published_at).num_days().max(0))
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

fn source_tier_rank(label: &str) -> u8 {
    match label {
        "official" => 1,
        "wire_or_major" => 2,
        "subject_specialist" => 3,
        "market_data_or_odds" => 4,
        "aggregator" => 5,
        "social" => 6,
        _ => 7,
    }
}

fn load_optional_env_files() {
    for path in [
        workspace_root().join(".env.test"),
        workspace_root().join(".env.production"),
    ] {
        if path.exists() {
            let _ = dotenvy::from_path(path);
        }
    }
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn env_path(name: &str, default_path: PathBuf) -> PathBuf {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(|value| {
            let path = PathBuf::from(value);
            if path.is_absolute() {
                path
            } else {
                workspace_root().join(path)
            }
        })
        .unwrap_or(default_path)
}

fn env_usize(name: &str, default_value: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default_value)
}

fn env_f64(name: &str, default_value: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(default_value)
}

fn csv_env(name: &str) -> Option<Vec<String>> {
    std::env::var(name).ok().map(|value| {
        value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    })
}

fn csv_usize_env(name: &str) -> Option<Vec<usize>> {
    std::env::var(name).ok().map(|value| {
        value
            .split(',')
            .map(str::trim)
            .filter_map(|item| item.parse::<usize>().ok())
            .collect::<Vec<_>>()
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

fn parse_string_array(value: Option<&Value>) -> Option<Vec<String>> {
    let value = value?;
    if let Some(items) = value.as_array() {
        return Some(
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect(),
        );
    }

    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Vec<String>>(text).ok())
}

fn parse_number_array(value: Option<&Value>) -> Option<Vec<f64>> {
    let value = value?;
    if let Some(items) = value.as_array() {
        return Some(items.iter().filter_map(parse_number).collect());
    }

    value
        .as_str()
        .and_then(|text| serde_json::from_str::<Vec<Value>>(text).ok())
        .map(|items| items.iter().filter_map(parse_number).collect())
}

fn parse_number(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|text| text.parse::<f64>().ok()))
}

fn string_array(value: &Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(ToString::to_string)
        .collect()
}

fn truncate(text: &str, max_chars: usize) -> String {
    let mut value = text.chars().take(max_chars).collect::<String>();
    if text.chars().count() > max_chars {
        value.push_str("...");
    }
    value
}

fn md(text: impl AsRef<str>) -> String {
    text.as_ref().replace('|', "\\|").replace(['\n', '\r'], " ")
}
