use std::env;
use std::str::FromStr;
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

/// Reads `key` from the environment, warning instead of silently ignoring unparsable values.
fn env_or<T: FromStr>(key: &str, default: T) -> T {
  match env::var(key) {
    Ok(v) => v.parse().unwrap_or_else(|_| {
      tracing::warn!("Ignoring invalid {}={:?}, using the default", key, v);
      default
    }),
    Err(_) => default,
  }
}

impl Config {
  pub fn from_env() -> Self {
    Self {
      host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
      port: env_or("PORT", 8899),
      // tokio::time::interval panics on a zero period
      prune_interval: Duration::from_secs(env_or("PRUNE_INTERVAL", 60).max(1)),
      job_ttl: Duration::from_secs(env_or("JOB_TTL", 600)),
      cache_ttl: Duration::from_secs(env_or("CACHE_TTL", 600)),
      cache_size_limit: env_or("CACHE_SIZE_LIMIT", 10 * 1024 * 1024),
    }
  }
}
