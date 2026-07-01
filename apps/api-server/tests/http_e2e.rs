use api_server::build_router;
use app_orchestrator::TradingAgent;
use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use shared_types::SystemConfig;
use std::fs;
use std::sync::Arc;
use tempfile::TempDir;
use tower::ServiceExt;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await, json!({"status": "ok"}));
}

#[tokio::test]
async fn runs_endpoint_returns_dry_run_workflow_response() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/runs")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "question": "Will OpenAI release GPT-6 before 2027?",
                        "execution_mode": "dry_run",
                        "max_order_amount": 5,
                        "search_sources": ["news", "reddit"]
                    })
                    .to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["status"], "completed");
    assert_eq!(body["execution_mode"], "dry_run");
    assert_eq!(body["decision"]["action"], "no_trade");
    assert!(body["audit_path"]
        .as_str()
        .is_some_and(|path| path.contains("audit")));
}

#[tokio::test]
async fn runs_endpoint_returns_error_for_empty_question() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/runs")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "question": "   ",
                        "execution_mode": "dry_run"
                    })
                    .to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body = json_body(response).await;
    assert!(body["error"]
        .as_str()
        .expect("error should be string")
        .contains("question must not be empty"));
}

struct HttpFixture {
    router: axum::Router,
    _search_server: MockServer,
    _gamma_server: MockServer,
    _temp_dir: TempDir,
}

impl HttpFixture {
    async fn new() -> Self {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let prompt_dir = temp_dir.path().join("prompts");
        let audit_dir = temp_dir.path().join("audit");
        fs::create_dir_all(&prompt_dir).expect("prompt dir should create");
        write_test_prompts(&prompt_dir);

        let search_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(search_body()))
            .mount(&search_server)
            .await;

        let gamma_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/public-search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(market_body()))
            .mount(&gamma_server)
            .await;

        let mut config = SystemConfig::default();
        config.prompts.directory = prompt_dir;
        config.audit.directory = audit_dir;
        config.search_api.base_url = search_server.uri();
        config.search_api.default_sources = vec!["news".to_string(), "reddit".to_string()];
        config.search_api.bypass_proxy = true;
        config.polymarket.gamma_base_url = gamma_server.uri();
        config.risk.min_liquidity = 0.0;

        let agent = Arc::new(TradingAgent::from_config(config).expect("agent should build"));
        Self {
            router: build_router(agent),
            _search_server: search_server,
            _gamma_server: gamma_server,
            _temp_dir: temp_dir,
        }
    }
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body should collect");
    serde_json::from_slice(&bytes).expect("body should be json")
}

fn write_test_prompts(prompt_dir: &std::path::Path) {
    fs::write(
        prompt_dir.join("extract_keywords.txt"),
        "# version: test\nQuestion: {{question}}\nReturn JSON.",
    )
    .expect("extract prompt should write");
    fs::write(
        prompt_dir.join("analyze_search_evidence.txt"),
        "# version: test\nQuestion: {{question}}\nMarket: {{market_question}}\nEvidence: {{evidence}}",
    )
    .expect("analysis prompt should write");
}

fn search_body() -> Value {
    json!({
        "query": "OpenAI GPT-6",
        "results": (0..8).map(|index| {
            json!({
                "source": "news",
                "title": format!("OpenAI GPT-6 evidence item {index}"),
                "url": format!("https://example.com/openai-gpt6/{index}"),
                "content": "OpenAI has not confirmed GPT-6 timing. The release remains unclear.",
                "author": "Example",
                "published_at": "2026-07-01T00:00:00Z",
                "score": 0.9
            })
        }).collect::<Vec<_>>(),
        "sources": {
            "news": {"status": "ok", "count": 8},
            "reddit": {"status": "ok", "count": 0}
        },
        "meta": {
            "took_ms": 12,
            "total_results": 8,
            "from_cache": []
        }
    })
}

fn market_body() -> Value {
    json!({
        "events": [
            {
                "markets": [
                    {
                        "id": "1",
                        "question": "Will OpenAI release GPT-6 before 2027?",
                        "conditionId": "0x1",
                        "slug": "openai-gpt6-before-2027",
                        "clobTokenIds": "[\"yes-token\", \"no-token\"]",
                        "outcomePrices": "[\"0.42\", \"0.58\"]",
                        "liquidity": "1000",
                        "liquidityNum": 1000,
                        "active": true,
                        "closed": false,
                        "acceptingOrders": true,
                        "endDate": "2027-01-01T00:00:00Z"
                    }
                ]
            }
        ]
    })
}
