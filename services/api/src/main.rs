pub mod ai;
pub mod audit;
pub mod auth;
pub mod config;
pub mod db;
pub mod domain;
pub mod errors;
pub mod events;
pub mod http;
pub mod knowledge;
pub mod policy;
pub mod storage;
pub mod verification;
pub mod workflow;

use config::Config;
use db::init_db;
use http::create_router;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    dotenvy::dotenv().ok();
    let config = Arc::new(Config::from_env());
    info!(
        host = %config.host,
        port = config.port,
        db_url = %config.database_url,
        "Starting OpsPilot Rust Core Backend"
    );

    // Make sure the folder for a file-based SQLite database exists.
    if let Some(path) = config.database_url.strip_prefix("sqlite://") {
        let file = path.split('?').next().unwrap_or("");
        if !file.is_empty() && !file.contains(":memory:") {
            if let Some(parent) = std::path::Path::new(file).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
    }

    let pool = match init_db(&config.database_url).await {
        Ok(pool) => pool,
        Err(e) => {
            tracing::warn!("Failed to initialize SQLite at {}: {}. Falling back to in-memory DB.", config.database_url, e);
            init_db("sqlite::memory:").await?
        }
    };
    let app = create_router(pool, config.clone());

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    info!("OpsPilot Rust Core listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
