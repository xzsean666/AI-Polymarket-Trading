use app_orchestrator::{RunRequest, TradingAgent};
use serde_json::Value;
use shared_types::{ExecutionMode, RunStatus, SystemConfig, TradeAction};
use std::env;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[tokio::test]
#[ignore = "requires .env.test, SSR Search API, Polymarket public API, and AI proxy"]
async fn live_dry_run_uses_ssr_search_polymarket_and_configured_ai() {
    load_test_env();

    let temp_dir = TempDir::new().expect("tempdir should create");
    let top_markets = fetch_real_top_markets()
        .await
        .expect("top Polymarket markets should be available");
    let mut config = SystemConfig::default();
    config.llm.provider = "openai".to_string();
    config.llm.model = env_value_any(&["OPENAI_MODEL", "AI_POLYMARKET_LLM_MODEL"], "gpt-5.5");
    config.llm.reasoning_effort = env_value_any_optional(&[
        "OPENAI_REASONING_EFFORT",
        "AI_POLYMARKET_LLM_REASONING_EFFORT",
    ]);
    config.llm.base_url = env_value_any(
        &["OPENAI_BASE_URL", "AI_POLYMARKET_LLM_BASE_URL"],
        "http://joe-ubuntu:8317/v1/responses",
    );
    config.search_api.base_url = env_value("AI_POLYMARKET_SEARCH_API_BASE_URL", "http://ssr:10000");
    config.search_api.default_sources = csv_env("AI_POLYMARKET_E2E_SOURCES", &["news", "reddit"]);
    config.search_api.bypass_proxy = true;
    config.audit.directory = temp_dir.path().join("audit");
    config.account.trading_records_directory = temp_dir.path().join("trading-records");
    config.prompts.directory = workspace_path(env_value("AI_POLYMARKET_E2E_PROMPT_DIR", "prompts"));
    config.risk.allow_live_trading = false;

    let agent = TradingAgent::from_config(config).expect("agent should build");
    let max_attempts = env_value("AI_POLYMARKET_E2E_MARKET_ATTEMPTS", "5")
        .parse::<usize>()
        .unwrap_or(5);
    let mut last_mismatch = String::new();
    let mut selected_run: Option<(RealTopMarket, shared_types::WorkflowResponse)> = None;

    for top_market in top_markets.into_iter().take(max_attempts) {
        let response = agent
            .run(RunRequest {
                question: top_market.question.clone(),
                execution_mode: Some(ExecutionMode::DryRun),
                max_order_amount: Some(5.0),
                search_sources: None,
                portfolio_snapshot: None,
            })
            .await
            .expect("live dry-run should complete");
        let selected_matches_top_market = response.selected_market.as_ref().is_some_and(|market| {
            market.market_id == top_market.id
                && market.yes_token_id.as_deref() == Some(top_market.yes_token_id.as_str())
                && market.no_token_id.as_deref() == Some(top_market.no_token_id.as_str())
        });

        if selected_matches_top_market {
            selected_run = Some((top_market, response));
            break;
        }

        last_mismatch = format!(
            "candidate_id={} status={:?} risk={} selected_market={:?}",
            top_market.id,
            response.status,
            response.risk_result.reason_code,
            response
                .selected_market
                .as_ref()
                .map(|market| market.market_id.as_str())
        );
    }

    let (top_market, response) = selected_run.unwrap_or_else(|| {
        panic!("no top Polymarket market was confirmed after {max_attempts} attempts; last_mismatch={last_mismatch}")
    });

    assert!(std::fs::metadata(&response.audit_path).is_ok());
    assert!(matches!(
        response.execution_mode,
        shared_types::ExecutionMode::DryRun
    ));
    assert!(
        matches!(response.status, RunStatus::Completed | RunStatus::Rejected),
        "live dry-run should finish the workflow or be rejected by risk, not fail"
    );

    let selected_market = response
        .selected_market
        .as_ref()
        .expect("exact top market question should select a Polymarket market");
    assert_eq!(selected_market.market_id, top_market.id);
    assert_eq!(
        selected_market.yes_token_id,
        Some(top_market.yes_token_id.clone())
    );
    assert_eq!(
        selected_market.no_token_id,
        Some(top_market.no_token_id.clone())
    );

    let ai_chosen_token_id = match response.decision.action {
        TradeAction::BuyYes => selected_market.yes_token_id.as_deref(),
        TradeAction::BuyNo => selected_market.no_token_id.as_deref(),
        TradeAction::SellYes
        | TradeAction::SellNo
        | TradeAction::NoTrade
        | TradeAction::NeedsReview => None,
    };
    let decision_is_executable = matches!(
        response.decision.action,
        TradeAction::BuyYes | TradeAction::BuyNo
    );
    if decision_is_executable && response.risk_result.is_allowed() {
        assert_eq!(
            response
                .order_request
                .as_ref()
                .map(|order| order.token_id.as_str()),
            ai_chosen_token_id
        );
    } else {
        assert!(response.order_request.is_none());
    }

    println!("workflow_status={:?}", response.status);
    println!("top_market_id={}", top_market.id);
    println!("top_market_question={}", top_market.question);
    println!("top_market_yes_price={}", top_market.yes_price);
    println!("top_market_yes_token_id={}", top_market.yes_token_id);
    println!("top_market_no_token_id={}", top_market.no_token_id);
    println!("ai_action={:?}", response.decision.action);
    println!("ai_probability={}", response.decision.probability);
    println!("ai_confidence={}", response.decision.confidence);
    println!(
        "ai_chosen_token_id={}",
        ai_chosen_token_id.unwrap_or("none")
    );
    println!("risk_reason_code={}", response.risk_result.reason_code);
    println!(
        "portfolio_positions={}",
        response.portfolio_snapshot.positions.len()
    );
    println!("audit_path={}", response.audit_path);
}

fn load_test_env() {
    dotenvy::from_path(workspace_path(".env.test")).expect(".env.test should load");
}

fn workspace_path(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(path)
    }
}

fn env_value(name: &str, default_value: &str) -> String {
    env::var(name).unwrap_or_else(|_| default_value.to_string())
}

fn env_value_any(names: &[&str], default_value: &str) -> String {
    names
        .iter()
        .find_map(|name| env::var(name).ok())
        .unwrap_or_else(|| default_value.to_string())
}

fn env_value_any_optional(names: &[&str]) -> Option<String> {
    names
        .iter()
        .find_map(|name| env::var(name).ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn csv_env(name: &str, default_values: &[&str]) -> Vec<String> {
    env::var(name)
        .ok()
        .map(|value| {
            value
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_else(|| default_values.iter().map(|item| item.to_string()).collect())
}

#[derive(Clone, Debug)]
struct RealTopMarket {
    id: String,
    question: String,
    yes_token_id: String,
    no_token_id: String,
    yes_price: f64,
}

async fn fetch_real_top_markets() -> anyhow::Result<Vec<RealTopMarket>> {
    let gamma_base_url = env_value(
        "AI_POLYMARKET_GAMMA_BASE_URL",
        "https://gamma-api.polymarket.com",
    );
    let top_market_limit = env_value("AI_POLYMARKET_E2E_TOP_MARKET_LIMIT", "100")
        .parse::<usize>()
        .unwrap_or(100);
    let min_yes_price = env_value("AI_POLYMARKET_E2E_MIN_YES_PRICE", "0.20")
        .parse::<f64>()
        .unwrap_or(0.20);
    let max_yes_price = env_value("AI_POLYMARKET_E2E_MAX_YES_PRICE", "0.80")
        .parse::<f64>()
        .unwrap_or(0.80);
    let url = format!("{}/markets", gamma_base_url.trim_end_matches('/'));
    let markets: Vec<Value> = reqwest::Client::new()
        .get(url)
        .query(&[
            ("active", "true"),
            ("closed", "false"),
            ("limit", &top_market_limit.to_string()),
            ("order", "volumeNum"),
            ("ascending", "false"),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let usable_markets = markets
        .iter()
        .filter_map(parse_real_top_market)
        .collect::<Vec<_>>();
    let (mut preferred_markets, fallback_markets): (Vec<_>, Vec<_>) = usable_markets
        .into_iter()
        .partition(|market| market.yes_price >= min_yes_price && market.yes_price <= max_yes_price);
    preferred_markets.extend(fallback_markets);

    if preferred_markets.is_empty() {
        anyhow::bail!("no usable market found in Polymarket top {top_market_limit}");
    }

    Ok(preferred_markets)
}

fn parse_real_top_market(value: &Value) -> Option<RealTopMarket> {
    if value.get("active").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    if value.get("closed").and_then(Value::as_bool) != Some(false) {
        return None;
    }
    if value.get("acceptingOrders").and_then(Value::as_bool) != Some(true) {
        return None;
    }

    let id = read_string(value, "id")?;
    let question = read_string(value, "question")?;
    let token_ids = parse_string_array(value.get("clobTokenIds"))?;
    let prices = parse_number_array(value.get("outcomePrices"))?;

    Some(RealTopMarket {
        id,
        question,
        yes_token_id: token_ids.first()?.clone(),
        no_token_id: token_ids.get(1)?.clone(),
        yes_price: *prices.first()?,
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
