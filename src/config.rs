use std::time::Duration;

pub const PRUNE_INTERVAL: Duration = Duration::from_secs(60);
pub const JOB_TTL: Duration = Duration::from_secs(600); // 10 minutes
pub const CACHE_TTL: Duration = Duration::from_secs(600); // 10 minutes
pub const CACHE_SIZE_LIMIT: usize = 10 * 1024 * 1024; // 10 MB
