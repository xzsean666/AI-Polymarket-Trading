use app_orchestrator::{RunRequest, TradingAgent};
use shared_types::{ExecutionMode, SystemConfig};
use std::env;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

#[tokio::test]
#[ignore = "requires .env.test, SSR Search API, Polymarket public API, and AI proxy"]
async fn live_dry_run_uses_ssr_search_polymarket_and_configured_ai() {
    load_test_env();

    let temp_dir = TempDir::new().expect("tempdir should create");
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
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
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
