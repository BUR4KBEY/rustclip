use std::env;
use std::time::Duration;

#[derive(Clone)]
pub struct Config {
  pub host: String,
  pub port: u16,
  pub prune_interval: Duration,
  pub job_ttl: Duration,
  pub cache_ttl: Duration,
  pub cache_size_limit: usize,
}

impl Config {
  pub fn from_env() -> Self {
    Self {
      host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
      port: env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8899),
      prune_interval: Duration::from_secs(
        env::var("PRUNE_INTERVAL")
          .ok()
          .and_then(|v| v.parse().ok())
          .unwrap_or(60),
      ),
      job_ttl: Duration::from_secs(
        env::var("JOB_TTL")
          .ok()
          .and_then(|v| v.parse().ok())
          .unwrap_or(600),
      ),
      cache_ttl: Duration::from_secs(
        env::var("CACHE_TTL")
          .ok()
          .and_then(|v| v.parse().ok())
          .unwrap_or(600),
      ),
      cache_size_limit: env::var("CACHE_SIZE_LIMIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10 * 1024 * 1024),
    }
  }
}
