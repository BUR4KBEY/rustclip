use crate::AppState;
use crate::models::*;
use crate::ytdlp;
use axum::body::Body;
use axum::response::Html;
use axum::{
  Json,
  extract::{Path, State},
  http::{StatusCode, header},
  response::{IntoResponse, Response},
};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs::File;
use tokio_util::io::ReaderStream;

pub async fn get_index() -> impl IntoResponse {
  match tokio::fs::read_to_string("templates/index.html").await {
    Ok(html) => {
      let version = env!("CARGO_PKG_VERSION");
      let html = html.replace("{{VERSION}}", version);
      Html(html).into_response()
    }
    Err(_) => (StatusCode::NOT_FOUND, "Index not found").into_response(),
  }
}

type ApiError = (StatusCode, Json<serde_json::Value>);

fn bad_request(msg: &str) -> ApiError {
  (
    StatusCode::BAD_REQUEST,
    Json(serde_json::json!({ "error": msg })),
  )
}

pub async fn get_info(
  State(state): State<Arc<AppState>>,
  Json(payload): Json<InfoRequest>,
) -> Result<Json<InfoResponse>, ApiError> {
  if !ytdlp::is_http_url(&payload.url) {
    return Err(bad_request("Only http(s) URLs are supported"));
  }
  tracing::info!("Fetching info for URL: {}", payload.url);

  // Check Cache
  if let Some(cached) = state.info_cache.get(&payload.url) {
    tracing::debug!("Cache hit for URL: {}", payload.url);
    return Ok(Json(cached));
  }

  tracing::debug!("Cache miss for URL: {}", payload.url);
  match ytdlp::get_info(&payload.url).await {
    Ok(info) => {
      state.info_cache.set(payload.url.clone(), info.clone());
      Ok(Json(info))
    }
    Err(e) => {
      tracing::error!("Failed to fetch info for {}: {}", payload.url, e);
      Err(bad_request(&e.to_string()))
    }
  }
}

pub async fn start_download(
  State(state): State<Arc<AppState>>,
  Json(payload): Json<DownloadRequest>,
) -> Result<Json<DownloadResponse>, ApiError> {
  if !ytdlp::is_http_url(&payload.url) {
    return Err(bad_request("Only http(s) URLs are supported"));
  }

  // Check for existing job with same parameters
  if let Some(existing_id) =
    state
      .job_store
      .find_match(&payload.url, payload.format, payload.format_id.as_deref())
  {
    tracing::info!(
      "Reusing existing job {} for URL: {}",
      existing_id,
      payload.url
    );
    return Ok(Json(DownloadResponse {
      job_id: existing_id,
    }));
  }

  let job = Job::new(
    payload.url.clone(),
    payload.title.clone(),
    payload.format,
    payload.format_id.clone(),
  );
  let job_id = job.id.clone();
  state.job_store.insert(job);

  tracing::info!(
    "Started job {} for URL: {} ({:?})",
    job_id,
    payload.url,
    payload.format
  );

  let state_clone = state.clone();
  let id_clone = job_id.clone();

  tokio::spawn(async move {
    let result = ytdlp::run_download(
      &id_clone,
      &payload.url,
      payload.format,
      payload.format_id,
      "downloads",
    )
    .await;

    state_clone.job_store.update(&id_clone, |job| {
      match result {
        Ok(path) => {
          job.status = JobStatus::Done;
          job.file_path = Some(path.clone());

          let path_buf = PathBuf::from(path);
          let ext = path_buf.extension().and_then(|e| e.to_str()).unwrap_or("");
          let title = job.title.clone();

          // Sanitize title like in python; control chars would make the Content-Disposition header invalid
          let safe_title: String = title
            .chars()
            .filter(|c| !c.is_control() && !r#"\/:*?"<>|"#.contains(*c))
            .take(20)
            .collect();
          let safe_title = safe_title.trim();

          let filename = if !safe_title.is_empty() {
            format!("{}.{}", safe_title, ext)
          } else {
            path_buf
              .file_name()
              .and_then(|n| n.to_str())
              .map(|s| s.to_string())
              .unwrap_or_else(|| "download".to_string())
          };

          tracing::info!("Job {} finished: {}", id_clone, filename);
          job.filename = Some(filename);
        }
        Err(e) => {
          tracing::error!("Job {} failed: {}", id_clone, e);
          job.status = JobStatus::Error;
          job.error = Some(e.to_string());
        }
      }
    });
  });

  Ok(Json(DownloadResponse { job_id }))
}

pub async fn get_status(
  State(state): State<Arc<AppState>>,
  Path(job_id): Path<String>,
) -> Result<Json<StatusResponse>, StatusCode> {
  if let Some(job) = state.job_store.get(&job_id) {
    Ok(Json(StatusResponse {
      status: job.status,
      filename: job.filename,
      error: job.error,
    }))
  } else {
    Err(StatusCode::NOT_FOUND)
  }
}

pub async fn get_file(
  State(state): State<Arc<AppState>>,
  Path(job_id): Path<String>,
) -> Result<Response, ApiError> {
  let job = state.job_store.get(&job_id).ok_or_else(|| {
    tracing::warn!("Download attempt for non-existent job: {}", job_id);
    (
      StatusCode::NOT_FOUND,
      Json(serde_json::json!({ "error": "Job not found" })),
    )
  })?;

  if job.status != JobStatus::Done {
    return Err(bad_request("File not ready"));
  }

  let file_path = job.file_path.ok_or((
    StatusCode::INTERNAL_SERVER_ERROR,
    Json(serde_json::json!({ "error": "File path missing" })),
  ))?;

  let filename = job.filename.unwrap_or_else(|| "download".to_string());

  tracing::info!("Serving file for job {}: {}", job_id, filename);

  let file = File::open(&file_path).await.map_err(|e| {
    tracing::error!(
      "Failed to open file {} for job {}: {}",
      file_path,
      job_id,
      e
    );
    (
      StatusCode::INTERNAL_SERVER_ERROR,
      Json(serde_json::json!({ "error": format!("Could not open file: {}", e) })),
    )
  })?;

  let body = Body::from_stream(ReaderStream::new(file));

  Ok(
    (
      [(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}\"", filename),
      )],
      body,
    )
      .into_response(),
  )
}
