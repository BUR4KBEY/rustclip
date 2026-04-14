use crate::models::Job;
use dashmap::DashMap;
use std::sync::Arc;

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
}

pub type SharedJobStore = Arc<JobStore>;
