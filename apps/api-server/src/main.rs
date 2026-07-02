use anyhow::Result;
use api_server::build_router;
use app_orchestrator::{load_config, TradingAgent};
use clap::Parser;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

const DEBUG_LOG_FILTER: &str = concat!(
    "info,",
    "api_server=debug,",
    "app_orchestrator=debug,",
    "audit_log=debug,",
    "llm_core=debug,",
    "market_finder=debug,",
    "reasoning_engine=debug,",
    "risk_engine=debug,",
    "search_client=debug,",
    "trade_engine=debug"
);

#[derive(Debug, Parser)]
struct Cli {
    #[arg(
        long,
        env = "AI_POLYMARKET_CONFIG",
        default_value = "configs/local.example.toml"
    )]
    config: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = load_config(&cli.config).await?;
    init_tracing(config.observability.debug_mode);
    tracing::info!(
        config_path = %cli.config.display(),
        debug_mode = config.observability.debug_mode,
        "api-server config loaded"
    );
    let bind_address = config.application.bind_address.clone();
    let agent = Arc::new(TradingAgent::from_config(config)?);
    let app = build_router(agent);

    let address: SocketAddr = bind_address.parse()?;
    let listener = TcpListener::bind(address).await?;
    tracing::info!("api-server listening on http://{}", address);
    axum::serve(listener, app).await?;

    Ok(())
}

fn init_tracing(debug_mode: bool) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        if debug_mode {
            EnvFilter::new(DEBUG_LOG_FILTER)
        } else {
            EnvFilter::new("info")
        }
    });

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}
