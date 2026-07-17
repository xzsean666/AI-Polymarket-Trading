use app_orchestrator::{ManualCleanupRequest, ManualCloseRequest, RunRequest, TradingAgent};
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    agent: Arc<TradingAgent>,
    api_key: Option<Arc<str>>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

pub fn build_router(agent: Arc<TradingAgent>) -> Router {
    build_router_with_auth(agent, None)
}

pub fn build_router_with_auth(agent: Arc<TradingAgent>, api_key: Option<String>) -> Router {
    let api_key = api_key
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(Arc::<str>::from);

    Router::new()
        .route("/health", get(health))
        .route("/account/snapshot", get(account_snapshot))
        .route("/account/pnl-trend", get(account_pnl_trend))
        .route("/account/position-outcomes", get(account_position_outcomes))
        .route("/accounts/log", get(accounts_log))
        .route("/trading-records", get(trading_records))
        .route("/monitor/status", get(monitor_status))
        .route("/monitor/cycle", post(run_monitor_cycle))
        .route("/runs", post(create_run))
        .route("/positions/close", post(close_positions))
        .route("/positions/cleanup", post(cleanup_positions))
        .with_state(AppState { agent, api_key })
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

#[derive(Clone, Debug, Deserialize)]
struct ListQuery {
    #[serde(default = "default_limit")]
    limit: usize,
}

fn default_limit() -> usize {
    200
}

async fn account_snapshot(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<shared_types::AccountSnapshot>, ApiError> {
    authorize(&headers, &state)?;
    let snapshot = state.agent.sync_account_snapshot().await?;
    Ok(Json(snapshot))
}

async fn account_pnl_trend(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::AccountPnlSeries>, ApiError> {
    authorize(&headers, &state)?;
    let series = state.agent.list_pnl_trend(query.limit.min(10_000)).await?;
    Ok(Json(series))
}

async fn account_position_outcomes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::PositionOutcomeSeries>, ApiError> {
    authorize(&headers, &state)?;
    let series = state
        .agent
        .list_position_outcomes(query.limit.min(10_000))
        .await?;
    Ok(Json(series))
}

async fn trading_records(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::TradingRecordList>, ApiError> {
    authorize(&headers, &state)?;
    let records = state
        .agent
        .list_trading_records(query.limit.min(10_000))
        .await?;
    Ok(Json(records))
}

async fn accounts_log(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::AccountLog>, ApiError> {
    authorize(&headers, &state)?;
    let log = state
        .agent
        .list_account_log(query.limit.min(10_000))
        .await?;
    Ok(Json(log))
}

async fn monitor_status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<shared_types::MonitorStatus>, ApiError> {
    authorize(&headers, &state)?;
    Ok(Json(state.agent.monitor_status().await))
}

async fn run_monitor_cycle(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<shared_types::MonitorCycleReport>, ApiError> {
    authorize(&headers, &state)?;
    let report = state.agent.run_monitor_cycle().await?;
    Ok(Json(report))
}

async fn create_run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<RunRequest>,
) -> Result<Json<shared_types::WorkflowResponse>, ApiError> {
    authorize(&headers, &state)?;
    tracing::debug!(
        question_len = request.question.trim().len(),
        execution_mode = ?request.execution_mode,
        max_order_amount = ?request.max_order_amount,
        search_sources = ?request.search_sources,
        has_portfolio_snapshot = request.portfolio_snapshot.is_some(),
        "received create run request"
    );

    if request.question.trim().is_empty() {
        tracing::warn!("create run request rejected because question is empty");
        return Err(ApiError::bad_request("question must not be empty"));
    }

    let response = state.agent.run(request).await?;
    tracing::debug!(
        run_id = %response.run_id,
        status = ?response.status,
        risk_reason = %response.risk_result.reason_code,
        audit_path = %response.audit_path,
        "create run request completed"
    );

    Ok(Json(response))
}

async fn close_positions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ManualCloseRequest>,
) -> Result<Json<Vec<shared_types::MonitorPositionReport>>, ApiError> {
    authorize(&headers, &state)?;
    tracing::info!(
        close_all = request.close_all,
        condition_ids = ?request.condition_ids,
        exit_fraction = ?request.exit_fraction,
        execution_mode = ?request.execution_mode,
        confirm = request.confirm,
        "received manual close-positions request"
    );

    if !request.confirm {
        return Err(ApiError::bad_request(
            "confirm must be true to close positions",
        ));
    }
    if !request.close_all && request.condition_ids.is_empty() {
        return Err(ApiError::bad_request(
            "condition_ids must not be empty unless close_all is true",
        ));
    }

    let reports = state.agent.close_positions(request).await?;
    tracing::info!(
        closed_count = reports.len(),
        "manual close-positions request completed"
    );

    Ok(Json(reports))
}

async fn cleanup_positions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ManualCleanupRequest>,
) -> Result<Json<Vec<shared_types::MonitorPositionReport>>, ApiError> {
    authorize(&headers, &state)?;
    tracing::info!(
        cleanup_all = request.cleanup_all,
        condition_ids = ?request.condition_ids,
        execution_mode = ?request.execution_mode,
        confirm = request.confirm,
        "received manual cleanup request"
    );

    if !request.confirm {
        return Err(ApiError::bad_request("confirm must be true to run cleanup"));
    }
    if !request.cleanup_all && request.condition_ids.is_empty() {
        return Err(ApiError::bad_request(
            "condition_ids must not be empty unless cleanup_all is true",
        ));
    }

    let reports = state.agent.run_cleanup(request).await?;
    tracing::info!(
        cleaned_up_count = reports.len(),
        "manual cleanup request completed"
    );

    Ok(Json(reports))
}

fn authorize(headers: &HeaderMap, state: &AppState) -> Result<(), ApiError> {
    let Some(expected) = state.api_key.as_ref() else {
        return Ok(());
    };

    let bearer = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim);
    let api_key = headers
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .map(str::trim);

    if bearer == Some(expected.as_ref()) || api_key == Some(expected.as_ref()) {
        Ok(())
    } else {
        Err(ApiError::unauthorized("missing or invalid API key"))
    }
}

struct ApiError {
    status: StatusCode,
    error: anyhow::Error,
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            error: anyhow::anyhow!(message.into()),
        }
    }

    fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            error: anyhow::anyhow!(message.into()),
        }
    }
}

impl<E> From<E> for ApiError
where
    E: Into<anyhow::Error>,
{
    fn from(error: E) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            error: error.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status;
        let error = self
            .error
            .chain()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(": ");
        tracing::warn!(status = %status, error = %error, "api request failed");
        let body = Json(ErrorResponse { error });

        (status, body).into_response()
    }
}
