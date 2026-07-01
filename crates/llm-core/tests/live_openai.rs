use llm_core::{LlmProvider, OpenAiResponsesProvider};
use shared_types::PromptRecord;
use std::env;

#[tokio::test]
#[ignore = "requires .env.test and configured AI proxy"]
async fn live_openai_provider_returns_search_plan_json() {
    dotenvy::from_filename(".env.test").expect(".env.test should load");
    assert_eq!(
        env_value("AI_POLYMARKET_LIVE_E2E", "0"),
        "1",
        "set AI_POLYMARKET_LIVE_E2E=1 in .env.test to run live e2e"
    );

    let provider = OpenAiResponsesProvider::new(
        env_value(
            "AI_POLYMARKET_LLM_BASE_URL",
            "http://joe-ubuntu:8317/v1/responses",
        ),
        env_value("AI_POLYMARKET_LLM_MODEL", "gpt-5.5"),
        env::var("OPENAI_API_KEY").expect("OPENAI_API_KEY should be set"),
    );
    let prompt = PromptRecord {
        name: "live_search_plan_contract".to_string(),
        version: "test".to_string(),
        rendered_text: r#"Return only valid JSON in this exact shape:
{"keywords":["OpenAI","GPT-6","2027"],"search_queries":["OpenAI GPT-6 before 2027"]}
Do not include markdown."#
            .to_string(),
    };

    let output = provider
        .build_search_plan(&prompt, "Will OpenAI release GPT-6 before 2027?")
        .await
        .expect("AI provider should return parseable JSON");

    assert!(!output.parsed.keywords.is_empty());
    assert!(!output.parsed.search_queries.is_empty());
}

fn env_value(name: &str, default_value: &str) -> String {
    env::var(name).unwrap_or_else(|_| default_value.to_string())
}
