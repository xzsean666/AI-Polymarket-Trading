use app_orchestrator::{RunRequest, TradingAgent};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    agent: Arc<TradingAgent>,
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
    Router::new()
        .route("/health", get(health))
        .route("/account/snapshot", get(account_snapshot))
        .route("/account/pnl-trend", get(account_pnl_trend))
        .route("/account/position-outcomes", get(account_position_outcomes))
        .route("/accounts/log", get(accounts_log))
        .route("/trading-records", get(trading_records))
        .route("/runs", post(create_run))
        .with_state(AppState { agent })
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
) -> Result<Json<shared_types::AccountSnapshot>, ApiError> {
    let snapshot = state.agent.sync_account_snapshot().await?;
    Ok(Json(snapshot))
}

async fn account_pnl_trend(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::AccountPnlSeries>, ApiError> {
    let series = state.agent.list_pnl_trend(query.limit.min(10_000)).await?;
    Ok(Json(series))
}

async fn account_position_outcomes(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::PositionOutcomeSeries>, ApiError> {
    let series = state
        .agent
        .list_position_outcomes(query.limit.min(10_000))
        .await?;
    Ok(Json(series))
}

async fn trading_records(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::TradingRecordList>, ApiError> {
    let records = state
        .agent
        .list_trading_records(query.limit.min(10_000))
        .await?;
    Ok(Json(records))
}

async fn accounts_log(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<shared_types::AccountLog>, ApiError> {
    let log = state
        .agent
        .list_account_log(query.limit.min(10_000))
        .await?;
    Ok(Json(log))
}

async fn create_run(
    State(state): State<AppState>,
    Json(request): Json<RunRequest>,
) -> Result<Json<shared_types::WorkflowResponse>, ApiError> {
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
