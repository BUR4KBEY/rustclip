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

  let job_store = Arc::new(job_store::JobStore::new());

  // Spawn background cleanup task
  let store_clone = job_store.clone();
  tokio::spawn(async move {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
    let ttl = std::time::Duration::from_secs(600); // 10 minutes
    loop {
      interval.tick().await;
      store_clone.cleanup(ttl).await;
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
    .with_state(job_store);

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
