use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct ApplicationConfig {
    pub bind_address: String,
    pub default_execution_mode: crate::ExecutionMode,
}

impl Default for ApplicationConfig {
    fn default() -> Self {
        Self {
            bind_address: "127.0.0.1:8080".to_string(),
            default_execution_mode: crate::ExecutionMode::DryRun,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct LlmConfig {
    pub provider: String,
    pub model: String,
    pub api_key_env: String,
    pub base_url: String,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: "heuristic".to_string(),
            model: "heuristic-v1".to_string(),
            api_key_env: "OPENAI_API_KEY".to_string(),
            base_url: "https://api.openai.com/v1/responses".to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchApiConfig {
    pub base_url: String,
    pub timeout_seconds: u64,
    pub result_limit_per_query: usize,
    pub default_sources: Vec<String>,
    pub bypass_proxy: bool,
}

impl Default for SearchApiConfig {
    fn default() -> Self {
        Self {
            base_url: "http://ssr:10000".to_string(),
            timeout_seconds: 60,
            result_limit_per_query: 10,
            default_sources: vec!["news".to_string(), "reddit".to_string(), "x".to_string()],
            bypass_proxy: true,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PolymarketConfig {
    pub gamma_base_url: String,
    pub public_search_path: String,
    pub market_limit: usize,
}

impl Default for PolymarketConfig {
    fn default() -> Self {
        Self {
            gamma_base_url: "https://gamma-api.polymarket.com".to_string(),
            public_search_path: "/public-search".to_string(),
            market_limit: 100,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct AuditConfig {
    pub directory: PathBuf,
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            directory: PathBuf::from("data/audit"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PromptConfig {
    pub directory: PathBuf,
}

impl Default for PromptConfig {
    fn default() -> Self {
        Self {
            directory: PathBuf::from("prompts"),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Default)]
pub struct SystemConfig {
    pub application: ApplicationConfig,
    pub llm: LlmConfig,
    pub search_api: SearchApiConfig,
    pub polymarket: PolymarketConfig,
    pub risk: crate::RiskLimits,
    pub audit: AuditConfig,
    pub prompts: PromptConfig,
}
