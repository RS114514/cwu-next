use chrono::{Datelike, Local};
use futures_util::StreamExt;
use percent_encoding::percent_decode_str;
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_TYPE, COOKIE, USER_AGENT};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use thiserror::Error;
use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;

const LEGACY_API_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/80.0.3987.149 Safari/537.36";

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("status not 200: {0}")]
    BadStatus(u16),
    #[error("response exceeds max size limit ({0} bytes)")]
    TooLarge(usize),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("empty wallpaper manifest")]
    EmptyWallpaper,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    #[serde(rename = "IsValid", default)]
    pub is_valid: bool,
    #[serde(rename = "IsPriv", default)]
    pub is_priv: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArticleItem {
    pub id: serde_json::Value,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub time: serde_json::Value,
    #[serde(default)]
    pub digest: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RandomToolInfo {
    pub url: String,
    pub version: String,
    #[serde(rename = "sha-256", default)]
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    #[serde(default)]
    pub info: String,
    #[serde(default)]
    pub url: String,
    #[serde(rename = "isHotUpdate", default)]
    pub is_hot_update: serde_json::Value,
    #[serde(rename = "Random", default)]
    pub random: Option<RandomToolInfo>,
}

impl UpdateManifest {
    pub fn is_hot(&self) -> bool {
        match &self.is_hot_update {
            serde_json::Value::Number(n) => n.as_i64() == Some(1),
            serde_json::Value::Bool(b) => *b,
            serde_json::Value::String(s) => s == "1" || s.eq_ignore_ascii_case("true"),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct WallpaperGroup {
    images: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadOutcome {
    Completed(PathBuf),
    Cancelled,
    WrongCode,
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub total: u64,
    pub received: u64,
}

#[derive(Clone)]
pub struct ApiClient {
    base_url: String,
    http: Client,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let mut s = base_url.into().trim().to_string();
        if !s.ends_with('/') {
            s.push('/');
        }
        let http = Client::builder()
            .no_proxy()
            .build()
            .expect("failed to build API HTTP client");
        Self { base_url: s, http }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn set_base_url(&mut self, base_url: impl Into<String>) {
        let mut s = base_url.into().trim().to_string();
        if !s.ends_with('/') {
            s.push('/');
        }
        self.base_url = s;
    }

    fn resolve_url(&self, path_or_url: &str) -> String {
        if path_or_url.contains("http://") || path_or_url.contains("https://") {
            path_or_url.to_string()
        } else {
            format!("{}{}", self.base_url, path_or_url.trim_start_matches('/'))
        }
    }

    async fn get_bytes_with_retry(
        &self,
        path_or_url: &str,
        timeout: Duration,
        retries: usize,
        max_size: Option<usize>,
    ) -> Result<Vec<u8>, ApiError> {
        let url = self.resolve_url(path_or_url);
        let mut last_err = None;
        for attempt in 0..=retries {
            let result = async {
                let resp = self
                    .http
                    .get(&url)
                    .header(USER_AGENT, LEGACY_API_UA)
                    .timeout(timeout)
                    .send()
                    .await?;
                let status = resp.status();
                if status.as_u16() != 200 {
                    return Err(ApiError::BadStatus(status.as_u16()));
                }
                if let (Some(limit), Some(cl)) = (max_size, resp.content_length()) {
                    if cl as usize > limit {
                        return Err(ApiError::TooLarge(limit));
                    }
                }
                let mut stream = resp.bytes_stream();
                let mut buf = Vec::new();
                while let Some(chunk) = stream.next().await {
                    let c = chunk?;
                    if let Some(limit) = max_size {
                        if buf.len() + c.len() > limit {
                            return Err(ApiError::TooLarge(limit));
                        }
                    }
                    buf.extend_from_slice(&c);
                }
                Ok(buf)
            }
            .await;

            match result {
                Ok(bytes) => return Ok(bytes),
                Err(e) => {
                    last_err = Some(e);
                    if attempt < retries {
                        let delay_ms = 1000u64.saturating_mul(1 << attempt).min(2000);
                        tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                    }
                }
            }
        }
        Err(last_err.unwrap())
    }

    pub async fn get_json<T: for<'de> Deserialize<'de>>(
        &self,
        path_or_url: &str,
        timeout: Duration,
        retries: usize,
    ) -> Result<T, ApiError> {
        let bytes = self
            .get_bytes_with_retry(path_or_url, timeout, retries, Some(15 * 1024 * 1024))
            .await?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    pub async fn download_bytes(
        &self,
        path_or_url: &str,
        timeout: Duration,
        max_size: usize,
    ) -> Result<Vec<u8>, ApiError> {
        self.get_bytes_with_retry(path_or_url, timeout, 1, Some(max_size))
            .await
    }

    pub async fn check_session(&self, cookie: &str) -> Result<SessionInfo, ApiError> {
        self.get_json(
            &format!("api/stat/session/{cookie}"),
            Duration::from_secs(10),
            1,
        )
        .await
    }

    pub async fn fetch_articles(&self, cookie: &str) -> Result<Vec<ArticleItem>, ApiError> {
        self.get_json(
            &format!("api/article?session={cookie}"),
            Duration::from_secs(10),
            1,
        )
        .await
    }

    pub async fn fetch_update_manifest(
        &self,
        custom_url: Option<&str>,
        version: Option<&str>,
    ) -> Result<UpdateManifest, ApiError> {
        let target = if let Some(u) = custom_url.filter(|s| !s.trim().is_empty()) {
            u.to_string()
        } else if let Some(v) = version {
            format!("api/update?v={}", urlencoding::encode(v))
        } else {
            "api/update".to_string()
        };
        self.get_json(&target, Duration::from_secs(10), 0).await
    }

    pub async fn fetch_daily_wallpaper(&self) -> Result<Vec<u8>, ApiError> {
        let groups: Vec<WallpaperGroup> = self
            .get_json(
                "static/wallpaper/wallpaper.json",
                Duration::from_secs(100),
                1,
            )
            .await?;
        let first = groups.first().ok_or(ApiError::EmptyWallpaper)?;
        if first.images.is_empty() {
            return Err(ApiError::EmptyWallpaper);
        }
        // Match JS getDay(): Sunday=0 -> 7 -> index 6; Monday=1 -> index 0
        let weekday_idx = Local::now().weekday().num_days_from_monday() as usize;
        let idx = if weekday_idx < first.images.len() {
            weekday_idx
        } else {
            weekday_idx % first.images.len()
        };
        let img_url = encode_uri_preserving_structure(&first.images[idx]);
        self.download_bytes(&img_url, Duration::from_secs(100), 100 * 1024 * 1024)
            .await
    }

    pub async fn download_file<F>(
        &self,
        url: &str,
        dest_dir: &Path,
        fallback_name: &str,
        cookie: Option<&str>,
        check_wrongcode_for: Option<&str>,
        cancel: CancellationToken,
        mut on_progress: F,
    ) -> Result<DownloadOutcome, ApiError>
    where
        F: FnMut(DownloadProgress) + Send,
    {
        let mut req = self.http.get(url).header(USER_AGENT, LEGACY_API_UA);
        if let Some(c) = cookie.filter(|s| !s.is_empty()) {
            req = req.header(COOKIE, format!("sessionid={c}"));
        }
        let resp = tokio::select! {
            _ = cancel.cancelled() => return Ok(DownloadOutcome::Cancelled),
            r = req.send() => r?,
        };
        if !resp.status().is_success() {
            return Err(ApiError::BadStatus(resp.status().as_u16()));
        }

        let mime = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_lowercase();

        let cd_name = resp
            .headers()
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .and_then(parse_content_disposition_filename);

        let filename = cd_name
            .or_else(|| filename_from_url(url))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback_name.to_string());
        let filename = sanitize_filename(&filename);

        if let Some(code) = check_wrongcode_for {
            if mime == "text/plain" && filename == format!("{code}.txt") {
                return Ok(DownloadOutcome::WrongCode);
            }
        }

        tokio::fs::create_dir_all(dest_dir).await?;
        let target_path = dest_dir.join(&filename);
        let total = resp.content_length().unwrap_or(0);
        let mut file = tokio::fs::File::create(&target_path).await?;
        let mut stream = resp.bytes_stream();
        let mut received: u64 = 0;

        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    drop(file);
                    let _ = tokio::fs::remove_file(&target_path).await;
                    return Ok(DownloadOutcome::Cancelled);
                }
                next = stream.next() => {
                    match next {
                        Some(Ok(chunk)) => {
                            file.write_all(&chunk).await?;
                            received += chunk.len() as u64;
                            on_progress(DownloadProgress { total, received });
                        }
                        Some(Err(e)) => {
                            drop(file);
                            let _ = tokio::fs::remove_file(&target_path).await;
                            return Err(ApiError::Http(e));
                        }
                        None => break,
                    }
                }
            }
        }
        file.flush().await?;
        Ok(DownloadOutcome::Completed(target_path))
    }
}

fn encode_uri_preserving_structure(s: &str) -> String {
    // Equivalent to JS encodeURI()
    const SET: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
        .add(b' ')
        .add(b'"')
        .add(b'<')
        .add(b'>')
        .add(b'`')
        .add(b'\\')
        .add(b'^')
        .add(b'{')
        .add(b'|')
        .add(b'}');
    percent_encoding::utf8_percent_encode(s, SET).to_string()
}

pub fn parse_content_disposition_filename(header: &str) -> Option<String> {
    for part in header.split(';') {
        let p = part.trim();
        if let Some(rest) = p
            .strip_prefix("filename*=")
            .or_else(|| p.strip_prefix("FILENAME*="))
        {
            let val = rest.trim().trim_matches('"');
            let encoded = val
                .split_once("''")
                .map(|(_, e)| e)
                .unwrap_or(val);
            if let Ok(decoded) = percent_decode_str(encoded).decode_utf8() {
                if !decoded.trim().is_empty() {
                    return Some(decoded.trim().to_string());
                }
            }
        }
    }
    for part in header.split(';') {
        let p = part.trim();
        if let Some(rest) = p
            .strip_prefix("filename=")
            .or_else(|| p.strip_prefix("FILENAME="))
        {
            let val = rest.trim().trim_matches('"');
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn filename_from_url(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    let seg = parsed.path_segments()?.next_back()?;
    let decoded = percent_decode_str(seg).decode_utf8().ok()?;
    let trimmed = decoded.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn sanitize_filename(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("download.bin");
    base.chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum::routing::get;
    use axum::Router;

    #[test]
    fn parses_content_disposition_variants() {
        assert_eq!(
            parse_content_disposition_filename(r#"attachment; filename="test.pdf""#),
            Some("test.pdf".to_string())
        );
        assert_eq!(
            parse_content_disposition_filename(
                r#"attachment; filename="fallback.zip"; filename*=UTF-8''%E8%AF%BE%E4%BB%B6.zip"#
            ),
            Some("课件.zip".to_string())
        );
    }

    #[tokio::test]
    async fn download_handles_wrongcode_and_completion() {
        let app = Router::new()
            .route(
                "/api/fileaccess/BAD1",
                get(|| async {
                    (
                        StatusCode::OK,
                        [
                            (CONTENT_TYPE, "text/plain; charset=utf-8"),
                            (CONTENT_DISPOSITION, r#"attachment; filename="BAD1.txt""#),
                        ],
                        "invalid code",
                    )
                        .into_response()
                }),
            )
            .route(
                "/api/fileaccess/GOOD1",
                get(|| async {
                    (
                        StatusCode::OK,
                        [
                            (CONTENT_TYPE, "application/octet-stream"),
                            (
                                CONTENT_DISPOSITION,
                                r#"attachment; filename*=UTF-8''notes.txt"#,
                            ),
                        ],
                        "file-content-123",
                    )
                        .into_response()
                }),
            );

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let srv = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let api = ApiClient::new(format!("http://{addr}/"));
        let dir = tempfile::tempdir().unwrap();

        let bad = api
            .download_file(
                &format!("http://{addr}/api/fileaccess/BAD1"),
                dir.path(),
                "BAD1",
                None,
                Some("BAD1"),
                CancellationToken::new(),
                |_| {},
            )
            .await
            .unwrap();
        assert_eq!(bad, DownloadOutcome::WrongCode);

        let mut last_recv = 0;
        let good = api
            .download_file(
                &format!("http://{addr}/api/fileaccess/GOOD1"),
                dir.path(),
                "GOOD1",
                None,
                Some("GOOD1"),
                CancellationToken::new(),
                |p| last_recv = p.received,
            )
            .await
            .unwrap();
        match good {
            DownloadOutcome::Completed(p) => {
                assert_eq!(p.file_name().unwrap().to_str().unwrap(), "notes.txt");
                assert_eq!(std::fs::read_to_string(p).unwrap(), "file-content-123");
                assert_eq!(last_recv, 16);
            }
            other => panic!("unexpected outcome: {other:?}"),
        }

        srv.abort();
    }
}
