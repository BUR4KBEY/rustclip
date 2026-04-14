use crate::models::InfoResponse;
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct CacheEntry {
  response: InfoResponse,
  created_at: Instant,
  size: usize,
}

pub struct InfoCache {
  entries: Mutex<HashMap<String, CacheEntry>>,
  order: Mutex<VecDeque<String>>,
  current_size: Mutex<usize>,
  ttl: Duration,
  limit: usize,
}

impl InfoCache {
  pub fn new(ttl: Duration, limit: usize) -> Self {
    Self {
      entries: Mutex::new(HashMap::new()),
      order: Mutex::new(VecDeque::new()),
      current_size: Mutex::new(0),
      ttl,
      limit,
    }
  }

  pub fn get(&self, url: &str) -> Option<InfoResponse> {
    let entries = self.entries.lock().unwrap();
    // If it's in the cache, we serve it. Passive cleanup handles stale data.
    entries.get(url).map(|e| e.response.clone())
  }

  pub fn set(&self, url: String, response: InfoResponse) {
    let size = response.title.len()
      + response.uploader.len()
      + response.thumbnail.len()
      + (response.formats.len() * 50);

    let mut entries = self.entries.lock().unwrap();
    let mut order = self.order.lock().unwrap();
    let mut total_size = self.current_size.lock().unwrap();

    if let Some(old) = entries.remove(&url) {
      *total_size -= old.size;
      order.retain(|x| x != &url);
    }

    while (*total_size + size > self.limit) && !order.is_empty() {
      if let Some(old_url) = order.pop_front() {
        if let Some(old_entry) = entries.remove(&old_url) {
          *total_size -= old_entry.size;
        }
      }
    }

    if *total_size + size <= self.limit {
      *total_size += size;
      order.push_back(url.clone());
      entries.insert(
        url,
        CacheEntry {
          response,
          created_at: Instant::now(),
          size,
        },
      );
    }
  }

  pub fn cleanup(&self) {
    let mut entries = self.entries.lock().unwrap();
    let mut order = self.order.lock().unwrap();
    let mut total_size = self.current_size.lock().unwrap();

    let mut to_remove = Vec::new();
    for (url, entry) in entries.iter() {
      if entry.created_at.elapsed() > self.ttl {
        to_remove.push(url.clone());
      }
    }

    for url in to_remove {
      if let Some(removed) = entries.remove(&url) {
        *total_size -= removed.size;
        order.retain(|x| x != &url);
        tracing::debug!("Background purged stale cache entry for {}", url);
      }
    }
  }
}
