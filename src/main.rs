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
use config::Config;
use std::sync::Arc;
use tokio::fs;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub struct AppState {
  pub job_store: job_store::JobStore,
  pub info_cache: cache::InfoCache,
  pub config: Config,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  // Initialize logging
  tracing_subscriber::registry()
    .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
    .with(tracing_subscriber::fmt::layer())
    .init();

  // Load config from environment
  let config = Config::from_env();
  let version = env!("CARGO_PKG_VERSION");

  // Ensure downloads directory exists
  fs::create_dir_all("downloads").await?;

  tracing::info!("Starting RustClip v{}", version);

  // Initialize state
  let state = Arc::new(AppState {
    job_store: job_store::JobStore::new(),
    info_cache: cache::InfoCache::new(config.cache_ttl, config.cache_size_limit),
    config: config.clone(),
  });

  // Spawn background cleanup task
  let state_clone = state.clone();
  tokio::spawn(async move {
    let mut interval = tokio::time::interval(state_clone.config.prune_interval);
    loop {
      interval.tick().await;
      let job_count = state_clone
        .job_store
        .cleanup(state_clone.config.job_ttl)
        .await;
      let cache_count = state_clone.info_cache.cleanup();

      if job_count > 0 || cache_count > 0 {
        tracing::info!(
          "Background cleanup: pruned {} jobs/files and {} cache entries",
          job_count,
          cache_count
        );
      }
    }
  });

  // Build our application with routes
  let app = Router::new()
    .route("/", get(handlers::get_index))
    .route("/api/info", post(handlers::get_info))
    .route("/api/download", post(handlers::start_download))
    .route("/api/status/{id}", get(handlers::get_status))
    .route("/api/file/{id}", get(handlers::get_file))
    .nest_service("/static", ServeDir::new("static"))
    .with_state(state);

  // Run it; binding the (host, port) pair also accepts IPv6 hosts like "::" and hostnames
  let listener = tokio::net::TcpListener::bind((config.host.as_str(), config.port)).await?;
  tracing::info!("Listening on {}", listener.local_addr()?);
  axum::serve(listener, app)
    .with_graceful_shutdown(shutdown_signal())
    .await?;

  Ok(())
}

// As PID 1 in a container the process gets no default SIGTERM handler, so `docker stop` would hang until SIGKILL.
async fn shutdown_signal() {
  let ctrl_c = async {
    let _ = tokio::signal::ctrl_c().await;
  };
  #[cfg(unix)]
  let terminate = async {
    if let Ok(mut sig) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
      sig.recv().await;
    }
  };
  #[cfg(not(unix))]
  let terminate = std::future::pending::<()>();

  tokio::select! {
    _ = ctrl_c => {},
    _ = terminate => {},
  }
  tracing::info!("Shutting down");
}
