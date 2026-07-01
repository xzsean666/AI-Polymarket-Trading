use anyhow::Result;
use api_server::build_router;
use app_orchestrator::{load_config, TradingAgent};
use clap::Parser;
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
    let app = build_router(agent);

    let address: SocketAddr = bind_address.parse()?;
    let listener = TcpListener::bind(address).await?;
    tracing::info!("api-server listening on http://{}", address);
    axum::serve(listener, app).await?;

    Ok(())
}
