mod cache;
mod config;
mod handlers;
mod job_store;
mod models;
mod ytdlp;

use axum::{
  Router,
  routing::{get, post},
};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::fs;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub struct AppState {
  pub job_store: job_store::SharedJobStore,
  pub info_cache: Arc<cache::InfoCache>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  // Initialize logging
  tracing_subscriber::registry()
    .with(
      tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "rustclip=debug,tower_http=debug".into()),
    )
    .with(tracing_subscriber::fmt::layer())
    .init();

  // Ensure downloads directory exists
  fs::create_dir_all("downloads").await?;

  let state = Arc::new(AppState {
    job_store: Arc::new(job_store::JobStore::new()),
    info_cache: Arc::new(cache::InfoCache::new()),
  });

  // Spawn background cleanup task
  let state_clone = state.clone();
  tokio::spawn(async move {
    let mut interval = tokio::time::interval(config::PRUNE_INTERVAL);
    loop {
      interval.tick().await;
      state_clone.job_store.cleanup(config::JOB_TTL).await;
      state_clone.info_cache.cleanup(config::CACHE_TTL);
    }
  });

  // Build our application with routes
  let app = Router::new()
    .route("/", get(handlers::get_index))
    .route("/api/info", post(handlers::get_info))
    .route("/api/download", post(handlers::start_download))
    .route("/api/status/:id", get(handlers::get_status))
    .route("/api/file/:id", get(handlers::get_file))
    .nest_service("/static", ServeDir::new("static"))
    .with_state(state);

  // Run it
  let port = std::env::var("PORT")
    .ok()
    .and_then(|p| p.parse().ok())
    .unwrap_or(8899);
  let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

  let addr: SocketAddr = format!("{}:{}", host, port).parse()?;

  tracing::info!("Listening on {}", addr);
  let listener = tokio::net::TcpListener::bind(&addr).await?;
  axum::serve(listener, app).await?;

  Ok(())
}
