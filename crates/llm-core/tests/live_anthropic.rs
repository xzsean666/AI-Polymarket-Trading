use llm_core::{AnthropicMessagesProvider, LlmProvider};
use shared_types::PromptRecord;
use std::env;

#[tokio::test]
#[ignore = "requires .env and a reachable Anthropic Messages endpoint"]
async fn live_anthropic_provider_returns_search_plan_json() {
    // Keys/endpoint live in .env for this deployment; ignore if absent so the
    // test still runs against an already-populated environment.
    let _ = dotenvy::dotenv();

    let provider = AnthropicMessagesProvider::new(
        env_value_any(
            &["ANTHROPIC_BASE_URL", "AI_POLYMARKET_LLM_BASE_URL"],
            "https://api.anthropic.com/v1/messages",
        ),
        env_value_any(
            &["ANTHROPIC_MODEL", "AI_POLYMARKET_LLM_MODEL"],
            "claude-opus-4-8",
        ),
        env::var("ANTHROPIC_API_KEY").expect("ANTHROPIC_API_KEY should be set"),
    )
    .with_reasoning_effort(env_value_any_optional(&[
        "ANTHROPIC_REASONING_EFFORT",
        "AI_POLYMARKET_LLM_REASONING_EFFORT",
    ]));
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
        .expect("Anthropic provider should return parseable JSON");

    assert!(!output.parsed.keywords.is_empty());
    assert!(!output.parsed.search_queries.is_empty());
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
