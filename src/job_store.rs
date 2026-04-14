use crate::models::{Job, JobStatus};
use dashmap::DashMap;
use std::sync::Arc;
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

  pub fn find_match(&self, url: &str, format: &str, format_id: Option<&str>) -> Option<String> {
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

  pub async fn cleanup(&self, ttl: Duration) {
    let mut to_remove = Vec::new();

    for entry in self.jobs.iter() {
      let job = entry.value();
      // Don't prune while it's still downloading
      if job.status != JobStatus::Downloading && job.created_at.elapsed() > ttl {
        to_remove.push(job.id.clone());
      }
    }

    for id in to_remove {
      if let Some((_, job)) = self.jobs.remove(&id) {
        if let Some(path) = job.file_path {
          let _ = fs::remove_file(path).await;
        }
        tracing::debug!("Pruned job {} and its files", id);
      }
    }
  }
}

pub type SharedJobStore = Arc<JobStore>;
