use crate::models::{Format, FormatOption, InfoResponse, YtDlpInfo};
use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

/// Only plain web URLs go to yt-dlp; anything else (`file:`, option-like strings) is rejected.
pub fn is_http_url(url: &str) -> bool {
  ["http://", "https://"].iter().any(|p| {
    url
      .get(..p.len())
      .is_some_and(|s| s.eq_ignore_ascii_case(p))
  })
}

pub async fn get_info(url: &str) -> Result<InfoResponse> {
  let mut cmd = Command::new("yt-dlp");
  cmd
    .args(["--no-playlist", "--quiet", "-j", "--", url])
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .kill_on_drop(true);

  let child = cmd.spawn()?;

  let output = match timeout(Duration::from_secs(60), child.wait_with_output()).await {
    Ok(Ok(o)) => o,
    Ok(Err(e)) => return Err(anyhow!("Failed to run yt-dlp: {}", e)),
    Err(_) => {
      return Err(anyhow!("yt-dlp timed out after 60 seconds"));
    }
  };

  if !output.status.success() {
    let err = String::from_utf8_lossy(&output.stderr);
    let last_line = err.lines().last().unwrap_or("Unknown error");
    return Err(anyhow!("{}", last_line));
  }

  let info: YtDlpInfo = serde_json::from_slice(&output.stdout)?;

  // Process formats like in python
  let mut best_by_height: HashMap<i32, crate::models::YtDlpFormat> = HashMap::new();
  if let Some(formats) = info.formats {
    for f in formats {
      if let Some(height) = f.height {
        if f.vcodec.as_deref().unwrap_or("none") != "none" {
          let current_best = best_by_height.get(&height);
          if current_best.is_none()
            || f.tbr.unwrap_or(0.0) > current_best.unwrap().tbr.unwrap_or(0.0)
          {
            best_by_height.insert(height, f);
          }
        }
      }
    }
  }

  let mut formats: Vec<FormatOption> = best_by_height
    .into_iter()
    .map(|(height, f)| FormatOption {
      id: f.format_id,
      label: format!("{}p", height),
      height,
    })
    .collect();

  formats.sort_by(|a, b| b.height.cmp(&a.height));

  Ok(InfoResponse {
    title: info.title.unwrap_or_default(),
    thumbnail: info.thumbnail.unwrap_or_default(),
    duration: info.duration,
    uploader: info.uploader.unwrap_or_default(),
    formats,
  })
}

pub async fn run_download(
  job_id: &str,
  url: &str,
  format_choice: Format,
  format_id: Option<String>,
  download_dir: &str,
) -> Result<String> {
  let out_template = format!("{}/{}.%(ext)s", download_dir, job_id);

  let mut cmd_args = vec![
    "--no-playlist".to_string(),
    "--no-progress".to_string(),
    "-o".to_string(),
    out_template,
  ];

  if format_choice == Format::Audio {
    cmd_args.push("-x".to_string());
    cmd_args.push("--audio-format".to_string());
    cmd_args.push("mp3".to_string());
  } else {
    if let Some(fid) = format_id {
      cmd_args.push("-f".to_string());
      cmd_args.push(format!("{}+bestaudio/best", fid));
    } else {
      cmd_args.push("-f".to_string());
      cmd_args.push("bestvideo+bestaudio/best".to_string());
    }
    cmd_args.push("--merge-output-format".to_string());
    cmd_args.push("mp4".to_string());
  }
  cmd_args.push("--".to_string());
  cmd_args.push(url.to_string());

  let run = async {
    let mut cmd = Command::new("yt-dlp");
    cmd
      .args(&cmd_args)
      .stdout(Stdio::null())
      .stderr(Stdio::piped())
      .kill_on_drop(true);

    let child = cmd.spawn()?;

    let output = match timeout(Duration::from_secs(300), child.wait_with_output()).await {
      Ok(Ok(o)) => o,
      Ok(Err(e)) => return Err(anyhow!("Failed to run yt-dlp: {}", e)),
      Err(_) => {
        return Err(anyhow!("Download timed out after 5 minutes"));
      }
    };

    if !output.status.success() {
      let err = String::from_utf8_lossy(&output.stderr);
      let last_line = err.lines().last().unwrap_or("Unknown error");
      return Err(anyhow!("{}", last_line));
    }
    Ok(())
  }
  .await;

  // Find the resulting file (or the partial files a failed run left behind)
  let pattern = format!("{}/{}.*", download_dir, job_id);
  let files: Vec<PathBuf> = glob::glob(&pattern)?.filter_map(Result::ok).collect();

  if let Err(e) = run {
    for file in files {
      let _ = tokio::fs::remove_file(file).await;
    }
    return Err(e);
  }

  if files.is_empty() {
    return Err(anyhow!("Download completed but no file was found"));
  }

  let wanted_ext = match format_choice {
    Format::Audio => "mp3",
    Format::Video => "mp4",
  };
  let chosen = files
    .iter()
    .find(|p| p.extension().and_then(|e| e.to_str()) == Some(wanted_ext))
    .unwrap_or(&files[0])
    .clone();

  // Clean up other files with same job_id
  for file in files {
    if file != chosen {
      let _ = tokio::fs::remove_file(file).await;
    }
  }

  Ok(chosen.to_str().unwrap_or_default().to_string())
}

#[cfg(test)]
mod tests {
  use super::is_http_url;

  #[test]
  fn accepts_only_http_urls() {
    assert!(is_http_url("https://www.youtube.com/watch?v=x"));
    assert!(is_http_url("HTTP://example.com"));
    assert!(!is_http_url("--exec=touch /tmp/pwned"));
    assert!(!is_http_url("file:///etc/passwd"));
    assert!(!is_http_url("httpx://example.com"));
    assert!(!is_http_url("ht"));
    assert!(!is_http_url("ğttps://example.com"));
  }
}
