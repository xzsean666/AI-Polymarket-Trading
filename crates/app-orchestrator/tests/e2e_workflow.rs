use app_orchestrator::{ManualCleanupRequest, ManualCloseRequest, RunRequest, TradingAgent};
use audit_log::FileTradingRecordStore;
use serde_json::{json, Value};
use shared_types::{
    AccountIdentity, AiTradingRecord, ExecutionMode, LlmBackendConfig, MonitorMarketState,
    PortfolioSnapshot, PositionSnapshot, RiskResult, RunStatus, SystemConfig, TradeAction,
    TradeDecision, TradeSide,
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
async fn degraded_evidence_is_preserved_in_audit_record() {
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
    let results = audit["search_evidence"]["responses"][0]["results"]
        .as_array()
        .expect("results should be array");

    // The one document whose crawl failed (null title/summary) must still
    // show up in the evidence set rather than being silently dropped.
    assert!(results.iter().any(
        |result| result["url"] == "https://example.com/openai-gpt6/failed" && result["title"] == ""
    ));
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
            entry_source_tag_ids: Vec::new(),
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
async fn close_positions_rejects_without_confirm() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let error = fixture
        .agent
        .close_positions(ManualCloseRequest {
            condition_ids: vec!["0x1".to_string()],
            close_all: false,
            exit_fraction: None,
            execution_mode: None,
            confirm: false,
        })
        .await
        .expect_err("close should be rejected without confirm");

    assert!(error.to_string().contains("confirm"));
}

#[tokio::test]
async fn close_positions_rejects_out_of_range_exit_fraction() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let error = fixture
        .agent
        .close_positions(ManualCloseRequest {
            condition_ids: vec!["0x1".to_string()],
            close_all: false,
            exit_fraction: Some(1.5),
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect_err("close should be rejected for exit_fraction out of (0, 1]");

    assert!(error.to_string().contains("exit_fraction"));
}

#[tokio::test]
async fn close_positions_rejects_when_no_position_matches() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let error = fixture
        .agent
        .close_positions(ManualCloseRequest {
            condition_ids: vec!["0xdoesnotexist".to_string()],
            close_all: false,
            exit_fraction: None,
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect_err("close should be rejected when nothing matches");

    assert!(error.to_string().contains("no matching open positions"));
}

#[tokio::test]
async fn close_positions_dry_run_builds_sell_decision_for_targeted_position() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let reports = fixture
        .agent
        .close_positions(ManualCloseRequest {
            condition_ids: vec!["0x1".to_string()],
            close_all: false,
            exit_fraction: None,
            execution_mode: None, // defaults to DryRun
            confirm: true,
        })
        .await
        .expect("close should succeed");

    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].decision.action, TradeAction::SellYes);
    assert!(reports[0]
        .notes
        .contains(&"manual_close_requested=true".to_string()));
    // A real sell was attempted and evaluated by evaluate_exit (not silently
    // skipped) — the fixture's mocked market has no price timestamp, so
    // evaluate_exit correctly rejects on staleness grounds (pre-existing
    // risk-engine behavior, unrelated to the manual-close trigger itself).
    assert_eq!(
        reports[0].risk_result.reason_code,
        "missing_price_timestamp"
    );
    // DryRun never calls the trade executor.
    assert!(reports[0].order_response.is_none());
    assert!(reports[0].order_request.is_some());
}

#[tokio::test]
async fn close_positions_close_all_targets_every_open_position() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let reports = fixture
        .agent
        .close_positions(ManualCloseRequest {
            condition_ids: Vec::new(),
            close_all: true,
            exit_fraction: None,
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect("close_all should succeed");

    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].decision.action, TradeAction::SellYes);
}

#[tokio::test]
async fn close_positions_honors_partial_exit_fraction() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let reports = fixture
        .agent
        .close_positions(ManualCloseRequest {
            condition_ids: vec!["0x1".to_string()],
            close_all: false,
            exit_fraction: Some(0.5),
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect("close should succeed");

    // account_positions_body() has size 10.0 — half of that is 5.0.
    let order = reports[0]
        .order_request
        .as_ref()
        .expect("sell decision should build an order request");
    assert_eq!(order.amount, 5.0);
}

#[tokio::test]
async fn run_cleanup_rejects_without_confirm() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let error = fixture
        .agent
        .run_cleanup(ManualCleanupRequest {
            condition_ids: vec!["0x1".to_string()],
            cleanup_all: false,
            execution_mode: None,
            confirm: false,
        })
        .await
        .expect_err("cleanup should be rejected without confirm");

    assert!(error.to_string().contains("confirm"));
}

#[tokio::test]
async fn run_cleanup_rejects_without_targets() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let error = fixture
        .agent
        .run_cleanup(ManualCleanupRequest {
            condition_ids: Vec::new(),
            cleanup_all: false,
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect_err("cleanup should be rejected without condition_ids or cleanup_all");

    assert!(error.to_string().contains("condition_ids"));
}

#[tokio::test]
async fn run_cleanup_rejects_when_no_position_matches() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    let error = fixture
        .agent
        .run_cleanup(ManualCleanupRequest {
            condition_ids: vec!["0xdoesnotexist".to_string()],
            cleanup_all: false,
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect_err("cleanup should be rejected when nothing matches");

    assert!(error.to_string().contains("no matching open positions"));
}

#[tokio::test]
async fn run_cleanup_rejects_when_target_does_not_need_cleanup() {
    let fixture =
        E2eFixture::new_with_account_sync(SearchShape::AllOk, MarketShape::ExactSingle).await;

    // condition_id "0x1" exists but is an ordinary open position (not
    // closed/expired/redeemable/mergeable) — cleanup has nothing to do here.
    let error = fixture
        .agent
        .run_cleanup(ManualCleanupRequest {
            condition_ids: vec!["0x1".to_string()],
            cleanup_all: false,
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect_err("cleanup should be rejected when the target doesn't need cleanup");

    assert!(
        error.to_string().contains("does not require cleanup")
            || error.to_string().contains("currently require cleanup")
    );
}

#[tokio::test]
async fn run_cleanup_dry_run_reports_redeemable_position() {
    let fixture =
        E2eFixture::new_with_redeemable_position(SearchShape::AllOk, MarketShape::ExactSingle)
            .await;

    let reports = fixture
        .agent
        .run_cleanup(ManualCleanupRequest {
            condition_ids: vec!["0x2".to_string()],
            cleanup_all: false,
            execution_mode: None, // defaults to DryRun
            confirm: true,
        })
        .await
        .expect("cleanup should succeed");

    assert_eq!(reports.len(), 1);
    assert!(reports[0].cleanup_required);
    // The cleanup-to-USDC path short-circuits normal sell/hold monitoring —
    // no order is ever built for a redeemed/merged position.
    assert!(reports[0].order_request.is_none());
    assert!(reports[0].order_response.is_none());
}

#[tokio::test]
async fn run_cleanup_all_targets_every_position_needing_cleanup() {
    let fixture =
        E2eFixture::new_with_redeemable_position(SearchShape::AllOk, MarketShape::ExactSingle)
            .await;

    let reports = fixture
        .agent
        .run_cleanup(ManualCleanupRequest {
            condition_ids: Vec::new(),
            cleanup_all: true,
            execution_mode: None,
            confirm: true,
        })
        .await
        .expect("cleanup_all should succeed");

    assert_eq!(reports.len(), 1);
    assert!(reports[0].cleanup_required);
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

/// Regression test for a production incident: a held position's market fell
/// out of Polymarket's public-search index entirely (still active, still
/// fetchable by id) while remaining held, which permanently parked the
/// position under `held_market_unmatched` and disabled its stop-loss
/// monitoring. The monitor must fall back to the market_id recorded when the
/// position was entered and refresh it directly by id.
#[tokio::test]
async fn monitor_recovers_market_via_history_when_public_search_misses() {
    let temp_dir = TempDir::new().expect("tempdir should create");
    let prompt_dir = temp_dir.path().join("prompts");
    let audit_dir = temp_dir.path().join("audit");
    let trading_records_dir = temp_dir.path().join("trading-records");
    fs::create_dir_all(&prompt_dir).expect("prompt dir should create");
    write_test_prompts(&prompt_dir);

    let gamma_server = MockServer::start().await;
    // public-search returns nothing, simulating the market having dropped out
    // of the search index while remaining directly fetchable by id.
    Mock::given(method("GET"))
        .and(path("/public-search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "events": [] })))
        .mount(&gamma_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/markets/2772090"))
        .respond_with(ResponseTemplate::new(200).set_body_json(market(
            "2772090",
            "Spread: FK Dynamo Kyiv (-1.5)",
            0.34,
        )))
        .mount(&gamma_server)
        .await;

    let data_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/positions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {
                "proxyWallet": "0xabc",
                "conditionId": "0x2772090",
                "asset": "no-token",
                "outcome": "No",
                "size": 1.5151,
                "avgPrice": 0.66,
                "initialValue": 1.0,
                "curPrice": 0.63,
                "currentValue": 0.95,
                "cashPnl": -0.045,
                "realizedPnl": 0.0,
                "title": "Spread: FK Dynamo Kyiv (-1.5)"
            }
        ])))
        .mount(&data_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/activity"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&data_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/value"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"value": 0.95})))
        .mount(&data_server)
        .await;

    let mut config = SystemConfig::default();
    config.prompts.directory = prompt_dir;
    config.audit.directory = audit_dir;
    config.polymarket.gamma_base_url = gamma_server.uri();
    config.polymarket.market_limit = 10;
    config.risk.min_liquidity = 0.0;
    config.account.user_address = Some("0xabc".to_string());
    config.account.data_api_base_url = data_server.uri();
    config.account.trading_records_directory = trading_records_dir.clone();

    // Seed the trading-record history with the original entry decision for
    // this position, the way `run()` would have recorded it at entry time.
    let store = FileTradingRecordStore::new(trading_records_dir);
    store
        .append_trading_record(&AiTradingRecord {
            run_id: uuid::Uuid::new_v4(),
            created_at: chrono::Utc::now(),
            account: AccountIdentity {
                user_address: Some("0xabc".to_string()),
                funder_address: None,
            },
            execution_mode: ExecutionMode::LiveTrade,
            status: RunStatus::Completed,
            user_question: "Spread: FK Dynamo Kyiv (-1.5)".to_string(),
            selected_market_id: Some("2772090".to_string()),
            selected_condition_id: Some("0x2772090".to_string()),
            selected_market_question: Some("Spread: FK Dynamo Kyiv (-1.5)".to_string()),
            selected_market_source_tag_ids: Vec::new(),
            decision: TradeDecision {
                action: TradeAction::BuyNo,
                probability: 0.27,
                market_probability: Some(0.66),
                edge: Some(0.09),
                confidence: 0.61,
                reasoning: "test entry".to_string(),
                supporting_evidence: Vec::new(),
                opposing_evidence: Vec::new(),
            },
            risk_result: RiskResult::allowed("risk_checks_passed", "ok", Default::default()),
            portfolio_snapshot: PortfolioSnapshot::default(),
            order_request: None,
            order_response: None,
            audit_path: "audit-entry.json".to_string(),
            decision_trace: None,
        })
        .await
        .expect("seed record should append");

    let agent = TradingAgent::from_config(config).expect("agent should build");

    let report = agent
        .run_monitor_cycle()
        .await
        .expect("monitor cycle should complete");

    assert_eq!(report.reports.len(), 1);
    let position_report = &report.reports[0];
    assert_eq!(position_report.market_state, MonitorMarketState::Active);
    assert!(!position_report.cleanup_required);
    assert_ne!(
        position_report.risk_result.reason_code,
        "held_market_unmatched"
    );
}

impl E2eFixture {
    async fn new(search_shape: SearchShape, market_shape: MarketShape) -> Self {
        Self::new_internal(
            search_shape,
            market_shape,
            false,
            false,
            PositionsShape::Default,
        )
        .await
    }

    async fn new_with_account_sync(search_shape: SearchShape, market_shape: MarketShape) -> Self {
        Self::new_internal(
            search_shape,
            market_shape,
            true,
            false,
            PositionsShape::Default,
        )
        .await
    }

    async fn new_with_escalation(search_shape: SearchShape, market_shape: MarketShape) -> Self {
        Self::new_internal(
            search_shape,
            market_shape,
            false,
            true,
            PositionsShape::Default,
        )
        .await
    }

    async fn new_with_redeemable_position(
        search_shape: SearchShape,
        market_shape: MarketShape,
    ) -> Self {
        Self::new_internal(
            search_shape,
            market_shape,
            true,
            false,
            PositionsShape::RedeemableSingle,
        )
        .await
    }

    async fn new_internal(
        search_shape: SearchShape,
        market_shape: MarketShape,
        account_sync: bool,
        escalation: bool,
        positions_shape: PositionsShape,
    ) -> Self {
        let temp_dir = TempDir::new().expect("tempdir should create");
        let prompt_dir = temp_dir.path().join("prompts");
        let audit_dir = temp_dir.path().join("audit");
        let trading_records_dir = temp_dir.path().join("trading-records");
        fs::create_dir_all(&prompt_dir).expect("prompt dir should create");
        write_test_prompts(&prompt_dir);

        let search_server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/research"))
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
            .respond_with(
                ResponseTemplate::new(200).set_body_json(account_positions_body(positions_shape)),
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
        config.search_api.result_limit_per_query = 10;
        config.search_api.bypass_proxy = true;
        if escalation {
            config.llm.escalation = Some(LlmBackendConfig {
                provider: "heuristic".to_string(),
                model: "heuristic-v1".to_string(),
                reasoning_effort: None,
                api_key_env: None,
                base_url: None,
                web_search: false,
                fallback: Vec::new(),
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
enum PositionsShape {
    Default,
    RedeemableSingle,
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
    let (documents, status, failed) = match shape {
        SearchShape::AllOk => (search_documents(), "complete", 0),
        // One document's crawl failed — this backend surfaces failures at
        // the per-document level (a URL that didn't crawl), not as a named
        // scraper-source status the way the previous Search API did.
        SearchShape::OneFailedSource => {
            let mut documents = search_documents();
            documents.push(json!({
                "status": "failed",
                "title": null,
                "summary": null,
                "url": "https://example.com/openai-gpt6/failed",
                "search_rank": 9,
                "error": "mock failure"
            }));
            (documents, "complete_with_failures", 1)
        }
    };

    json!({
        "query": "OpenAI GPT-6",
        "execution_mode": "blocking",
        "status": status,
        "cached": 0,
        "crawled": documents.len() - failed,
        "pending": 0,
        "failed": failed,
        "documents": documents
    })
}

fn search_documents() -> Vec<Value> {
    (0..9)
        .map(|index| {
            json!({
                "status": "crawled",
                "title": format!("OpenAI GPT-6 evidence item {index}"),
                "url": format!("https://example.com/openai-gpt6/{index}"),
                "summary": "Official reporting says OpenAI has not confirmed GPT-6 timing. The release remains unclear.",
                "published_at": "2026-07-01T00:00:00Z",
                "search_rank": index + 1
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

fn account_positions_body(shape: PositionsShape) -> Value {
    match shape {
        PositionsShape::Default => json!([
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
        ]),
        PositionsShape::RedeemableSingle => json!([
            {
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
            }
        ]),
    }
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
