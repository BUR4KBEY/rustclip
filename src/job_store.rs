use crate::models::{Format, Job, JobStatus};
use dashmap::DashMap;
use std::time::{Duration, Instant};
use tokio::fs;

pub struct JobStore {
  jobs: DashMap<String, Job>,
}

impl JobStore {
  pub fn new() -> Self {
    Self {
      jobs: DashMap::new(),
    }
  }

  pub fn insert(&self, job: Job) {
    self.jobs.insert(job.id.clone(), job);
  }

  pub fn get(&self, id: &str) -> Option<Job> {
    self.jobs.get(id).map(|j| j.clone())
  }

  pub fn update<F>(&self, id: &str, f: F)
  where
    F: FnOnce(&mut Job),
  {
    if let Some(mut job) = self.jobs.get_mut(id) {
      f(&mut job);
    }
  }

  pub fn find_match(&self, url: &str, format: Format, format_id: Option<&str>) -> Option<String> {
    for mut entry in self.jobs.iter_mut() {
      let job = entry.value_mut();
      if job.url == url
        && job.format == format
        && job.format_id.as_deref() == format_id
        && job.status != JobStatus::Error
      {
        // Refresh the timestamp so it doesn't get pruned while someone is using it
        job.created_at = Instant::now();
        return Some(job.id.clone());
      }
    }
    None
  }

  pub async fn cleanup(&self, ttl: Duration) -> usize {
    let mut expired_files = Vec::new();
    let mut count = 0;

    // Check and remove under the same shard lock, so find_match can't hand out a job being pruned.
    self.jobs.retain(|_, job| {
      let keep = job.status == JobStatus::Downloading || job.created_at.elapsed() <= ttl;
      if !keep {
        count += 1;
        expired_files.extend(job.file_path.take());
      }
      keep
    });

    for path in expired_files {
      let _ = fs::remove_file(path).await;
    }
    count
  }
}
