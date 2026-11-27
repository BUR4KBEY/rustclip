use serde::{Deserialize, Serialize};
use uuid::Uuid;

use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
  Pending,
  Downloading,
  Done,
  Error,
}

#[derive(Debug, Clone)]
pub struct Job {
  pub id: String,
  pub status: JobStatus,
  pub url: String,
  pub format: Format,
  pub format_id: Option<String>,
  pub file_path: Option<String>,
  pub filename: Option<String>,
  pub error: Option<String>,
  pub title: String,
  pub created_at: Instant,
}

impl Job {
  pub fn new(url: String, title: String, format: Format, format_id: Option<String>) -> Self {
    Self {
      id: Uuid::new_v4().to_string()[..10].to_string(),
      status: JobStatus::Downloading,
      url,
      format,
      format_id,
      file_path: None,
      filename: None,
      error: None,
      title,
      created_at: Instant::now(),
    }
  }
}
#[derive(Debug, Deserialize)]
pub struct InfoRequest {
  pub url: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct InfoResponse {
  pub title: String,
  pub thumbnail: String,
  pub duration: Option<f64>,
  pub uploader: String,
  pub formats: Vec<FormatOption>,
}

#[derive(Debug, Serialize, Clone)]
pub struct FormatOption {
  pub id: String,
  pub label: String,
  pub height: i32,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Format {
  Video,
  Audio,
}

#[derive(Debug, Deserialize)]
pub struct DownloadRequest {
  pub url: String,
  pub format: Format,
  pub format_id: Option<String>,
  pub title: String,
}

#[derive(Debug, Serialize)]
pub struct DownloadResponse {
  pub job_id: String,
}

#[derive(Debug, Serialize)]
pub struct StatusResponse {
  pub status: JobStatus,
  pub filename: Option<String>,
  pub error: Option<String>,
}

// Internal yt-dlp JSON parsing
#[derive(Debug, Deserialize)]
pub struct YtDlpInfo {
  pub title: Option<String>,
  pub thumbnail: Option<String>,
  pub duration: Option<f64>,
  pub uploader: Option<String>,
  pub formats: Option<Vec<YtDlpFormat>>,
}

#[derive(Debug, Deserialize)]
pub struct YtDlpFormat {
  pub format_id: String,
  pub height: Option<i32>,
  pub vcodec: Option<String>,
  pub tbr: Option<f64>,
}
