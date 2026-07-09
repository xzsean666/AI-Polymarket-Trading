use app_orchestrator::{RunRequest, TradingAgent};
use serde_json::{json, Value};
use shared_types::{
    ExecutionMode, LlmBackendConfig, PortfolioSnapshot, PositionSnapshot, RunStatus,
    SearchSourceState, SystemConfig, TradeAction, TradeSide,
};
use std::fs;
use tempfile::TempDir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

struct E2eFixture {
    agent: TradingAgent,
    _search_server: MockServer,
    _gamma_server: MockServer,
    _data_server: MockServer,
    _temp_dir: TempDir,
}

#[tokio::test]
async fn dry_run_with_exact_market_writes_audit() {
    let fixture = E2eFixture::new(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: Some(vec!["news".to_string(), "reddit".to_string()]),
            portfolio_snapshot: None,
        })
        .await
        .expect("workflow should complete");

    assert_eq!(response.status, RunStatus::Completed);
    assert_eq!(response.decision.action, TradeAction::NoTrade);
    assert_eq!(response.risk_result.reason_code, "decision_not_executable");
    assert!(response.selected_market.is_some());
    assert!(fs::metadata(&response.audit_path).is_ok());
    assert!(response.trading_record_path.is_some());
}

#[tokio::test]
async fn research_only_does_not_create_order_request() {
    let fixture = E2eFixture::new(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::ResearchOnly),
            max_order_amount: Some(5.0),
            search_sources: None,
            portfolio_snapshot: None,
        })
        .await
        .expect("research workflow should complete");

    assert_eq!(response.status, RunStatus::Completed);
    assert!(response.order_request.is_none());
    assert!(response.order_response.is_none());
}

#[tokio::test]
async fn ambiguous_market_candidates_force_needs_review() {
    let fixture = E2eFixture::new(SearchShape::AllOk, MarketShape::Ambiguous).await;

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: None,
            portfolio_snapshot: None,
        })
        .await
        .expect("workflow should complete");

    assert!(matches!(
        response.decision.action,
        TradeAction::NeedsReview | TradeAction::NoTrade
    ));
    assert!(response.selected_market.is_none());
    assert_eq!(response.risk_result.reason_code, "decision_not_executable");
}

#[tokio::test]
async fn loose_market_match_is_not_selected() {
    let fixture = E2eFixture::new(SearchShape::AllOk, MarketShape::LooseOpenAiOnly).await;

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: None,
            portfolio_snapshot: None,
        })
        .await
        .expect("workflow should complete");

    assert!(matches!(
        response.decision.action,
        TradeAction::NeedsReview | TradeAction::NoTrade
    ));
    assert!(response.selected_market.is_none());
}

#[tokio::test]
async fn source_failure_is_preserved_in_audit_record() {
    let fixture = E2eFixture::new(SearchShape::OneFailedSource, MarketShape::ExactSingle).await;

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: Some(vec!["news".to_string(), "reddit".to_string()]),
            portfolio_snapshot: None,
        })
        .await
        .expect("workflow should complete");

    let audit_text = fs::read_to_string(&response.audit_path).expect("audit file should exist");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit should be json");
    let statuses = audit["search_evidence"]["responses"][0]["source_statuses"]
        .as_array()
        .expect("statuses should be array");

    assert!(statuses.iter().any(|status| {
        status["source"] == "reddit" && status["state"] == json!(SearchSourceState::Failed)
    }));
    assert!(audit["portfolio_snapshot"]["positions"]
        .as_array()
        .expect("portfolio positions should be array")
        .is_empty());
}

#[tokio::test]
async fn escalation_collects_supplemental_search_evidence_before_review() {
    let fixture =
        E2eFixture::new_with_escalation(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: Some(vec!["news".to_string(), "reddit".to_string()]),
            portfolio_snapshot: None,
        })
        .await
        .expect("workflow should complete");

    let audit_text = fs::read_to_string(&response.audit_path).expect("audit file should exist");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit should be json");
    let queries = audit["search_evidence"]["query_plan"]["search_queries"]
        .as_array()
        .expect("search queries should be array");
    let responses = audit["search_evidence"]["responses"]
        .as_array()
        .expect("search responses should be array");

    assert!(queries.iter().any(|query| {
        query
            .as_str()
            .is_some_and(|text| text.contains("Selected Polymarket market"))
    }));
    assert!(
        responses.len() > 4,
        "supplemental review search responses should be merged into audit"
    );
}

#[tokio::test]
async fn portfolio_snapshot_is_preserved_in_response_and_audit_record() {
    let fixture = E2eFixture::new(SearchShape::AllOk, MarketShape::ExactSingle).await;
    let portfolio_snapshot = PortfolioSnapshot {
        positions: vec![PositionSnapshot {
            market_id: "1".to_string(),
            token_id: "yes-token".to_string(),
            side: TradeSide::Yes,
            size: 10.0,
            average_price: 0.4,
            current_price: 0.45,
            realized_pnl: 0.0,
            unrealized_pnl: 0.5,
            entry_held_side_probability: None,
            entry_edge: None,
            entry_decision_run_id: None,
        }],
        total_exposure: 0.0,
        daily_realized_pnl: 0.0,
        updated_at: None,
    };

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: None,
            portfolio_snapshot: Some(portfolio_snapshot),
        })
        .await
        .expect("workflow should complete");

    assert_eq!(response.portfolio_snapshot.positions.len(), 1);

    let audit_text = fs::read_to_string(&response.audit_path).expect("audit file should exist");
    let audit: Value = serde_json::from_str(&audit_text).expect("audit should be json");
    assert_eq!(
        audit["portfolio_snapshot"]["positions"][0]["market_id"],
        "1"
    );
}

#[tokio::test]
async fn account_sync_writes_ai_record_and_pnl_trend() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let response = fixture
        .agent
        .run(RunRequest {
            question: "Will OpenAI release GPT-6 before 2027?".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: None,
            portfolio_snapshot: None,
        })
        .await
        .expect("workflow should complete");

    assert!(response.account_snapshot.is_some());
    assert_eq!(response.portfolio_snapshot.positions.len(), 1);

    let records = fixture
        .agent
        .list_trading_records(10)
        .await
        .expect("trading records should load");
    let pnl_trend = fixture
        .agent
        .list_pnl_trend(10)
        .await
        .expect("pnl trend should load");
    let outcomes = fixture
        .agent
        .list_position_outcomes(10)
        .await
        .expect("position outcomes should load");

    assert_eq!(records.records.len(), 1);
    assert!(records.records[0].decision_trace.is_some());
    assert_eq!(pnl_trend.points.len(), 1);
    assert_eq!(pnl_trend.points[0].total_position_value, 5.0);
    assert_eq!(pnl_trend.points[0].total_pnl, 1.0);
    assert_eq!(outcomes.records.len(), 1);
    assert_eq!(outcomes.records[0].total_pnl, 1.0);
    assert!(!outcomes.records[0].is_loss);
}

#[tokio::test]
async fn empty_question_is_rejected_before_external_calls() {
    let fixture = E2eFixture::new(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let error = fixture
        .agent
        .run(RunRequest {
            question: "   ".to_string(),
            execution_mode: Some(ExecutionMode::DryRun),
            max_order_amount: Some(5.0),
            search_sources: None,
            portfolio_snapshot: None,
        })
        .await
        .expect_err("empty question should be rejected");

    assert!(error.to_string().contains("question must not be empty"));
}

impl E2eFixture {
    async fn new(search_shape: SearchShape, market_shape: MarketShape) -> Self {
        Self::new_internal(search_shape, market_shape, false, false).await
    }

    async fn new_with_account_sync(search_shape: SearchShape, market_shape: MarketShape) -> Self {
        Self::new_internal(search_shape, market_shape, true, false).await
    }

    async fn new_with_escalation(search_shape: SearchShape, market_shape: MarketShape) -> Self {
        Self::new_internal(search_shape, market_shape, false, true).await
    }

    async fn new_internal(
        search_shape: SearchShape,
        market_shape: MarketShape,
        account_sync: bool,
        escalation: bool,
    ) -> Self {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let prompt_dir = temp_dir.path().join("prompts");
        let audit_dir = temp_dir.path().join("audit");
        let trading_records_dir = temp_dir.path().join("trading-records");
        fs::create_dir_all(&prompt_dir).expect("prompt dir should create");
        write_test_prompts(&prompt_dir);

        let search_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(search_body(search_shape)))
            .mount(&search_server)
            .await;

        let gamma_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/public-search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(market_body(market_shape)))
            .mount(&gamma_server)
            .await;

        let data_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/positions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(account_positions_body()))
            .mount(&data_server)
            .await;
        Mock::given(method("GET"))
            .and(path("/trades"))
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
        config.search_api.result_limit_per_query = 10;
        config.search_api.bypass_proxy = true;
        if escalation {
            config.llm.escalation = Some(LlmBackendConfig {
                provider: "heuristic".to_string(),
                model: "heuristic-v1".to_string(),
                reasoning_effort: None,
                api_key_env: None,
                base_url: None,
            });
        }
        config.polymarket.gamma_base_url = gamma_server.uri();
        config.polymarket.market_limit = 10;
        config.risk.min_liquidity = 0.0;
        config.account.user_address = Some("0xabc".to_string());
        config.account.data_api_base_url = data_server.uri();
        config.account.sync_positions_on_run = account_sync;
        config.account.trading_records_directory = trading_records_dir;

        Self {
            agent: TradingAgent::from_config(config).expect("agent should build"),
            _search_server: search_server,
            _gamma_server: gamma_server,
            _data_server: data_server,
            _temp_dir: temp_dir,
        }
    }
}

#[derive(Clone, Copy)]
enum SearchShape {
    AllOk,
    OneFailedSource,
}

#[derive(Clone, Copy)]
enum MarketShape {
    ExactSingle,
    Ambiguous,
    LooseOpenAiOnly,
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

fn search_body(shape: SearchShape) -> Value {
    let sources = match shape {
        SearchShape::AllOk => json!({
            "news": {"status": "ok", "count": 8},
            "reddit": {"status": "ok", "count": 1}
        }),
        SearchShape::OneFailedSource => json!({
            "news": {"status": "ok", "count": 8},
            "reddit": {"status": "failed", "count": 0, "error": "mock failure"}
        }),
    };

    json!({
        "query": "OpenAI GPT-6",
        "results": search_results(),
        "sources": sources,
        "meta": {
            "took_ms": 12,
            "total_results": 9,
            "from_cache": []
        }
    })
}

fn search_results() -> Vec<Value> {
    (0..9)
        .map(|index| {
            json!({
                "source": if index == 8 { "reddit" } else { "news" },
                "title": format!("OpenAI GPT-6 evidence item {index}"),
                "url": format!("https://example.com/openai-gpt6/{index}"),
                "content": "Official reporting says OpenAI has not confirmed GPT-6 timing. The release remains unclear.",
                "author": "Example",
                "published_at": "2026-07-01T00:00:00Z",
                "score": 0.9
            })
        })
        .collect()
}

fn market_body(shape: MarketShape) -> Value {
    match shape {
        MarketShape::ExactSingle => json!({
            "events": [
                {
                    "markets": [
                        market("1", "Will OpenAI release GPT-6 before 2027?", 0.42)
                    ]
                }
            ]
        }),
        MarketShape::Ambiguous => json!({
            "events": [
                {
                    "markets": [
                        market("1", "Will OpenAI release GPT-6 before 2027?", 0.42),
                        market("2", "Will OpenAI release GPT-6 before 2027?", 0.43)
                    ]
                }
            ]
        }),
        MarketShape::LooseOpenAiOnly => json!({
            "events": [
                {
                    "markets": [
                        market("3", "Will OpenAI release a social network in 2026?", 0.52)
                    ]
                }
            ]
        }),
    }
}

fn account_positions_body() -> Value {
    json!([
        {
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
        }
    ])
}

fn account_trades_body() -> Value {
    json!([
        {
            "proxyWallet": "0xabc",
            "conditionId": "0x1",
            "asset": "yes-token",
            "outcome": "Yes",
            "side": "BUY",
            "size": 10.0,
            "price": 0.4,
            "transactionHash": "0xtx"
        }
    ])
}

fn market(id: &str, question: &str, yes_price: f64) -> Value {
    json!({
        "id": id,
        "question": question,
        "conditionId": format!("0x{id}"),
        "slug": format!("market-{id}"),
        "clobTokenIds": "[\"yes-token\", \"no-token\"]",
        "outcomePrices": format!("[\"{yes_price}\", \"{}\"]", 1.0 - yes_price),
        "liquidity": "1000",
        "liquidityNum": 1000,
        "active": true,
        "closed": false,
        "acceptingOrders": true,
        "endDate": "2027-01-01T00:00:00Z"
    })
}
