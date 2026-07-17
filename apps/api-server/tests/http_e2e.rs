use api_server::{build_router, build_router_with_auth};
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
    assert!(body["trading_record_path"]
        .as_str()
        .is_some_and(|path| path.contains("trading-records")));
}

#[tokio::test]
async fn positions_close_endpoint_rejects_without_confirm() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/positions/close")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"condition_ids": ["0x1"], "confirm": false}).to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn positions_close_endpoint_rejects_empty_targets_without_close_all() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/positions/close")
                .header("content-type", "application/json")
                .body(Body::from(json!({"confirm": true}).to_string()))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn positions_close_endpoint_dry_run_returns_sell_decision() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/positions/close")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"condition_ids": ["0x1"], "confirm": true}).to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    let reports = body.as_array().expect("response should be a json array");
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0]["decision"]["action"], "sell_yes");
    // DryRun (the default when execution_mode is omitted) never calls the
    // trade executor.
    assert!(reports[0]["order_response"].is_null());
}

#[tokio::test]
async fn positions_cleanup_endpoint_rejects_without_confirm() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/positions/cleanup")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"condition_ids": ["0x1"], "confirm": false}).to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn positions_cleanup_endpoint_rejects_empty_targets_without_cleanup_all() {
    let fixture = HttpFixture::new().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/positions/cleanup")
                .header("content-type", "application/json")
                .body(Body::from(json!({"confirm": true}).to_string()))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn positions_cleanup_endpoint_dry_run_returns_redeem_report() {
    let fixture = HttpFixture::new_with_redeemable_position().await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/positions/cleanup")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"condition_ids": ["0x2"], "confirm": true}).to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    let reports = body.as_array().expect("response should be a json array");
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0]["cleanup_required"], true);
    assert!(reports[0]["order_request"].is_null());
}

#[tokio::test]
async fn protected_endpoints_require_api_key_when_configured() {
    let fixture = HttpFixture::new_with_api_key(Some("test-secret")).await;

    let health_response = fixture
        .router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("response should return");
    assert_eq!(health_response.status(), StatusCode::OK);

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
                        "execution_mode": "dry_run"
                    })
                    .to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn protected_endpoints_accept_bearer_api_key() {
    let fixture = HttpFixture::new_with_api_key(Some("test-secret")).await;
    let response = fixture
        .router
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/runs")
                .header("content-type", "application/json")
                .header("authorization", "Bearer test-secret")
                .body(Body::from(
                    json!({
                        "question": "Will OpenAI release GPT-6 before 2027?",
                        "execution_mode": "dry_run",
                        "max_order_amount": 5
                    })
                    .to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("response should return");

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn account_endpoints_return_snapshot_records_and_pnl_trend() {
    let fixture = HttpFixture::new().await;

    let run_response = fixture
        .router
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/runs")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "question": "Will OpenAI release GPT-6 before 2027?",
                        "execution_mode": "dry_run",
                        "max_order_amount": 5
                    })
                    .to_string(),
                ))
                .expect("request should build"),
        )
        .await
        .expect("run response should return");
    assert_eq!(run_response.status(), StatusCode::OK);

    let snapshot_response = fixture
        .router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/account/snapshot")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("snapshot response should return");
    assert_eq!(snapshot_response.status(), StatusCode::OK);
    let snapshot_body = json_body(snapshot_response).await;
    assert_eq!(snapshot_body["positions"].as_array().unwrap().len(), 1);
    assert_eq!(snapshot_body["pnl_snapshot"]["total_position_value"], 5.0);

    let records_response = fixture
        .router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/trading-records?limit=10")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("records response should return");
    assert_eq!(records_response.status(), StatusCode::OK);
    let records_body = json_body(records_response).await;
    assert_eq!(records_body["records"].as_array().unwrap().len(), 1);
    assert_eq!(
        records_body["records"][0]["decision_trace"]["llm_output_count"],
        2
    );

    let outcomes_response = fixture
        .router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/account/position-outcomes?limit=10")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("position outcomes response should return");
    assert_eq!(outcomes_response.status(), StatusCode::OK);
    let outcomes_body = json_body(outcomes_response).await;
    assert_eq!(outcomes_body["records"].as_array().unwrap().len(), 2);
    assert_eq!(outcomes_body["records"][0]["total_pnl"], 1.0);
    assert_eq!(outcomes_body["records"][0]["is_loss"], false);
    assert_eq!(outcomes_body["records"][1]["total_pnl"], 1.0);
    assert_eq!(outcomes_body["records"][1]["is_loss"], false);

    let account_log_response = fixture
        .router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/accounts/log?limit=10")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("account log response should return");
    assert_eq!(account_log_response.status(), StatusCode::OK);
    let account_log_body = json_body(account_log_response).await;
    assert_eq!(account_log_body["entries"].as_array().unwrap().len(), 5);

    let pnl_response = fixture
        .router
        .oneshot(
            Request::builder()
                .uri("/account/pnl-trend?limit=10")
                .body(Body::empty())
                .expect("request should build"),
        )
        .await
        .expect("pnl response should return");
    assert_eq!(pnl_response.status(), StatusCode::OK);
    let pnl_body = json_body(pnl_response).await;
    assert_eq!(pnl_body["points"].as_array().unwrap().len(), 2);
    assert_eq!(pnl_body["points"][0]["total_pnl"], 1.0);
    assert_eq!(pnl_body["points"][1]["total_pnl"], 1.0);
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

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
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
    _data_server: MockServer,
    _temp_dir: TempDir,
}

impl HttpFixture {
    async fn new() -> Self {
        Self::new_internal(None, false).await
    }

    async fn new_with_api_key(api_key: Option<&str>) -> Self {
        Self::new_internal(api_key, false).await
    }

    async fn new_with_redeemable_position() -> Self {
        Self::new_internal(None, true).await
    }

    async fn new_internal(api_key: Option<&str>, include_redeemable_position: bool) -> Self {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let prompt_dir = temp_dir.path().join("prompts");
        let audit_dir = temp_dir.path().join("audit");
        let trading_records_dir = temp_dir.path().join("trading-records");
        fs::create_dir_all(&prompt_dir).expect("prompt dir should create");
        write_test_prompts(&prompt_dir);

        let search_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/research"))
            .respond_with(ResponseTemplate::new(200).set_body_json(search_body()))
            .mount(&search_server)
            .await;

        let gamma_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/public-search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(market_body()))
            .mount(&gamma_server)
            .await;

        let data_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/positions"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(account_positions_body(include_redeemable_position)),
            )
            .mount(&data_server)
            .await;
        Mock::given(method("GET"))
            .and(path("/activity"))
            .respond_with(ResponseTemplate::new(200).set_body_json(account_trades_body()))
            .mount(&data_server)
            .await;
        Mock::given(method("GET"))
            .and(path("/value"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": 5.0})))
            .mount(&data_server)
            .await;

        let mut config = SystemConfig::default();
        config.prompts.directory = prompt_dir;
        config.audit.directory = audit_dir;
        config.search_api.base_url = search_server.uri();
        config.search_api.default_sources = vec!["news".to_string(), "reddit".to_string()];
        config.search_api.bypass_proxy = true;
        config.polymarket.gamma_base_url = gamma_server.uri();
        config.risk.min_liquidity = 0.0;
        config.account.user_address = Some("0xabc".to_string());
        config.account.data_api_base_url = data_server.uri();
        config.account.sync_positions_on_run = true;
        config.account.trading_records_directory = trading_records_dir;

        let agent = Arc::new(TradingAgent::from_config(config).expect("agent should build"));
        let router = match api_key {
            Some(api_key) => build_router_with_auth(agent, Some(api_key.to_string())),
            None => build_router(agent),
        };
        Self {
            router,
            _search_server: search_server,
            _gamma_server: gamma_server,
            _data_server: data_server,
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
        "execution_mode": "blocking",
        "status": "complete",
        "cached": 0,
        "crawled": 8,
        "pending": 0,
        "failed": 0,
        "documents": (0..8).map(|index| {
            json!({
                "status": "crawled",
                "title": format!("OpenAI GPT-6 evidence item {index}"),
                "url": format!("https://example.com/openai-gpt6/{index}"),
                "summary": "OpenAI has not confirmed GPT-6 timing. The release remains unclear.",
                "published_at": "2026-07-01T00:00:00Z",
                "search_rank": index + 1
            })
        }).collect::<Vec<_>>()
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

fn account_positions_body(include_redeemable_position: bool) -> Value {
    let mut positions = vec![json!({
        "proxyWallet": "0xabc",
        "conditionId": "0x1",
        "asset": "yes-token",
        "outcome": "Yes",
        "size": 10.0,
        "avgPrice": 0.4,
        "initialValue": 4.0,
        "curPrice": 0.5,
        "currentValue": 5.0,
        "cashPnl": 1.0,
        "realizedPnl": 0.0,
        "title": "Will OpenAI release GPT-6 before 2027?"
    })];
    if include_redeemable_position {
        positions.push(json!({
            "proxyWallet": "0xabc",
            "conditionId": "0x2",
            "asset": "resolved-token",
            "outcome": "No",
            "size": 3.0,
            "avgPrice": 0.6,
            "initialValue": 1.8,
            "curPrice": 0.0,
            "currentValue": 0.0,
            "cashPnl": -1.8,
            "realizedPnl": 0.0,
            "redeemable": true,
            "mergeable": false,
            "negativeRisk": false,
            "title": "Will a resolved market redeem?"
        }));
    }
    json!(positions)
}

fn account_trades_body() -> Value {
    json!([
        {
            "proxyWallet": "0xabc",
            "conditionId": "0x1",
            "asset": "yes-token",
            "outcome": "Yes",
            "type": "TRADE",
            "side": "BUY",
            "size": 10.0,
            "price": 0.4,
            "transactionHash": "0xtx"
        }
    ])
}
