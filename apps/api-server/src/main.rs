use anyhow::{Context, Result};
use api_server::build_router_with_auth;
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
    let api_key = load_api_key(config.application.api_key_env.as_deref())?;
    init_tracing(config.observability.debug_mode);
    tracing::info!(
        config_path = %cli.config.display(),
        debug_mode = config.observability.debug_mode,
        api_auth_enabled = api_key.is_some(),
        "api-server config loaded"
    );
    let bind_address = config.application.bind_address.clone();
    let agent = Arc::new(TradingAgent::from_config(config)?);
    if agent.monitor_enabled() {
        tokio::spawn(Arc::clone(&agent).run_monitor_loop());
    }
    if agent.scanner_enabled() {
        tokio::spawn(Arc::clone(&agent).run_scanner_loop());
    }
    let app = build_router_with_auth(agent, api_key);

    let address: SocketAddr = bind_address.parse()?;
    let listener = TcpListener::bind(address).await?;
    tracing::info!("api-server listening on http://{}", address);
    axum::serve(listener, app).await?;

    Ok(())
}

fn load_api_key(api_key_env: Option<&str>) -> Result<Option<String>> {
    let Some(api_key_env) = api_key_env.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    let value = std::env::var(api_key_env)
        .with_context(|| format!("API authentication is enabled but {api_key_env} is not set"))?;
    let value = value.trim().to_string();
    if value.is_empty() {
        anyhow::bail!("API authentication is enabled but {api_key_env} is empty");
    }

    Ok(Some(value))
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
