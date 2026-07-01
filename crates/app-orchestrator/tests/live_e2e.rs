use app_orchestrator::{RunRequest, TradingAgent};
use serde_json::Value;
use shared_types::{ExecutionMode, SystemConfig, TradeAction};
use std::env;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[tokio::test]
#[ignore = "requires .env.test, SSR Search API, Polymarket public API, and AI proxy"]
async fn live_dry_run_uses_ssr_search_polymarket_and_configured_ai() {
    load_test_env();

    let temp_dir = TempDir::new().expect("tempdir should create");
    let top_market = fetch_real_top_market()
        .await
        .expect("top Polymarket market should be available");
    let mut config = SystemConfig::default();
    config.llm.provider = env_value("AI_POLYMARKET_LLM_PROVIDER", "openai");
    config.llm.model = env_value("AI_POLYMARKET_LLM_MODEL", "gpt-5.5");
    config.llm.base_url = env_value(
        "AI_POLYMARKET_LLM_BASE_URL",
        "http://joe-ubuntu:8317/v1/responses",
    );
    config.search_api.base_url = env_value("AI_POLYMARKET_SEARCH_API_BASE_URL", "http://ssr:10000");
    config.search_api.default_sources = csv_env("AI_POLYMARKET_E2E_SOURCES", &["news", "reddit"]);
    config.search_api.bypass_proxy = true;
    config.audit.directory = temp_dir.path().join("audit");
    config.prompts.directory = workspace_path(env_value("AI_POLYMARKET_E2E_PROMPT_DIR", "prompts"));
    config.risk.allow_live_trading = false;

    let agent = TradingAgent::from_config(config).expect("agent should build");
    let response = agent
        .run(RunRequest {
            question: top_market.question.clone(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: None,
        })
        .await
        .expect("live dry-run should complete");

    assert!(std::fs::metadata(&response.audit_path).is_ok());
    assert!(matches!(
        response.execution_mode,
        shared_types::ExecutionMode::DryRun
    ));
    assert_eq!(response.status, shared_types::RunStatus::Completed);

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
        TradeAction::NoTrade | TradeAction::NeedsReview => None,
    };
    if matches!(
        response.decision.action,
        TradeAction::BuyYes | TradeAction::BuyNo
    ) {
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
    println!("audit_path={}", response.audit_path);
}

fn load_test_env() {
    dotenvy::from_path(workspace_path(".env.test")).expect(".env.test should load");
    assert_eq!(
        env_value("AI_POLYMARKET_LIVE_E2E", "0"),
        "1",
        "set AI_POLYMARKET_LIVE_E2E=1 in .env.test to run live e2e"
    );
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

async fn fetch_real_top_market() -> anyhow::Result<RealTopMarket> {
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
    let balanced_market = usable_markets
        .iter()
        .find(|market| market.yes_price >= min_yes_price && market.yes_price <= max_yes_price)
        .cloned();

    balanced_market
        .or_else(|| usable_markets.first().cloned())
        .ok_or_else(|| {
            anyhow::anyhow!("no usable market found in Polymarket top {top_market_limit}")
        })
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
