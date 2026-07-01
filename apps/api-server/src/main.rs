use anyhow::Result;
use app_orchestrator::{load_config, RunRequest, TradingAgent};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use clap::Parser;
use serde::Serialize;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[derive(Debug, Parser)]
struct Cli {
    #[arg(
        long,
        env = "AI_POLYMARKET_CONFIG",
        default_value = "configs/local.example.toml"
    )]
    config: PathBuf,
}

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

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cli = Cli::parse();
    let config = load_config(&cli.config).await?;
    let bind_address = config.application.bind_address.clone();
    let agent = Arc::new(TradingAgent::from_config(config)?);
    let state = AppState { agent };
    let app = Router::new()
        .route("/health", get(health))
        .route("/runs", post(create_run))
        .with_state(state);

    let address: SocketAddr = bind_address.parse()?;
    let listener = TcpListener::bind(address).await?;
    tracing::info!("api-server listening on http://{}", address);
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn create_run(
    State(state): State<AppState>,
    Json(request): Json<RunRequest>,
) -> Result<Json<shared_types::WorkflowResponse>, ApiError> {
    let response = state.agent.run(request).await?;

    Ok(Json(response))
}

struct ApiError(anyhow::Error);

impl<E> From<E> for ApiError
where
    E: Into<anyhow::Error>,
{
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::INTERNAL_SERVER_ERROR;
        let error = self
            .0
            .chain()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(": ");
        let body = Json(ErrorResponse { error });

        (status, body).into_response()
    }
}
