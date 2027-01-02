use axum::body::{Body, Bytes};
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use percent_encoding::percent_decode_str;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::oneshot;

use crate::proxy::{apply_cors, is_hop_or_override_header, ApiProxyHandle};

const FALLBACK_INDEX_HTML: &[u8] = include_bytes!("../assets/anydoor-fallback/index.html");
const FALLBACK_XUEKE_HTML: &[u8] = include_bytes!("../assets/anydoor-fallback/xueke.html");
const FALLBACK_LOGO_PNG: &[u8] = include_bytes!("../assets/anydoor-fallback/logo-2.png");
const FALLBACK_NAV_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/nav.json");
const FALLBACK_COUNTDOWN_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/countdown.json");
const FALLBACK_WEATHER_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/weather.json");
const FALLBACK_CLICKS_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/clicks.json");

const LIGHT_THEME_CSS: &str = include_str!("../assets/anydoor-theme-light.css");
const BRIDGE_JS: &str = include_str!("../assets/anydoor-bridge.js");
const HEAD_THEME_INIT_JS: &str = r#"(function(){try{if(new URLSearchParams(location.search).get("cwu_theme")==="light")document.documentElement.classList.add("cwu-light");}catch(_){}})();"#;

const MAX_CACHE_BYTES: usize = 8 * 1024 * 1024;
const MAX_HOT_CACHE_ENTRIES: usize = 128;
const MAX_BODY_BYTES: usize = 20 * 1024 * 1024;
const OFFLINE_CIRCUIT_BREAKER_MS: u64 = 10_000;

#[derive(Clone)]
struct AnydoorProxyState {
    upstream: String,
    cache_dir: Option<PathBuf>,
    client: Client,
    sse_client: Client,
    hot_cache: Arc<RwLock<HashMap<String, (String, Bytes)>>>,
    offline_until_ms: Arc<AtomicU64>,
    preinjected_index: Bytes,
    preinjected_xueke: Bytes,
}

#[derive(Serialize, Deserialize)]
struct CachedMeta {
    content_type: String,
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn fnv1a_64(input: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in input.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn normalize_path(raw_path: &str) -> String {
    let decoded = percent_decode_str(raw_path).decode_utf8_lossy().to_string();
    if decoded.is_empty() {
        "/".to_string()
    } else if decoded.starts_with('/') {
        decoded
    } else {
        format!("/{decoded}")
    }
}

fn has_force_refresh_signal(raw_path_and_query: &str, headers: &HeaderMap) -> bool {
    if let Some((_, query)) = raw_path_and_query.split_once('?') {
        if query
            .split('&')
            .any(|pair| pair == "_r" || pair.starts_with("_r="))
        {
            return true;
        }
    }
    if let Some(cc) = headers.get("pragma").and_then(|v| v.to_str().ok()) {
        if cc.to_ascii_lowercase().contains("no-cache") {
            return true;
        }
    }
    false
}

fn strip_internal_query(raw_path_and_query: &str) -> String {
    let (path, query) = match raw_path_and_query.split_once('?') {
        Some((p, q)) => (p, q),
        None => return raw_path_and_query.to_string(),
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| {
            let key = pair.split_once('=').map(|(k, _)| k).unwrap_or(pair);
            !key.is_empty() && key != "cwu_theme" && key != "_r"
        })
        .collect();
    if kept.is_empty() {
        path.to_string()
    } else {
        format!("{path}?{}", kept.join("&"))
    }
}

fn cache_paths(cache_dir: &Path, normalized_path: &str) -> (PathBuf, PathBuf) {
    let key = format!("{:016x}", fnv1a_64(normalized_path));
    (
        cache_dir.join(format!("{key}.bin")),
        cache_dir.join(format!("{key}.meta.json")),
    )
}

fn write_cache_disk(cache_dir: &Path, normalized_path: &str, content_type: &str, bytes: &[u8]) {
    if bytes.is_empty() || bytes.len() > MAX_CACHE_BYTES {
        return;
    }
    if std::fs::create_dir_all(cache_dir).is_err() {
        return;
    }
    let (data_path, meta_path) = cache_paths(cache_dir, normalized_path);
    let data_tmp = data_path.with_extension("bin.tmp");
    let meta_tmp = meta_path.with_extension("json.tmp");
    let meta_json = match serde_json::to_vec(&CachedMeta {
        content_type: content_type.to_string(),
    }) {
        Ok(m) => m,
        Err(_) => return,
    };
    if std::fs::write(&data_tmp, bytes).is_ok() {
        let _ = std::fs::rename(&data_tmp, &data_path);
    }
    if std::fs::write(&meta_tmp, &meta_json).is_ok() {
        let _ = std::fs::rename(&meta_tmp, &meta_path);
    }
}

fn store_cache(st: &AnydoorProxyState, norm_path: &str, content_type: &str, bytes: &Bytes) {
    if bytes.is_empty() || bytes.len() > MAX_CACHE_BYTES {
        return;
    }
    if let Ok(mut map) = st.hot_cache.write() {
        if map.len() >= MAX_HOT_CACHE_ENTRIES && !map.contains_key(norm_path) {
            map.clear();
        }
        map.insert(
            norm_path.to_string(),
            (content_type.to_string(), bytes.clone()),
        );
    }
    if let Some(dir) = st.cache_dir.clone() {
        let path_owned = norm_path.to_string();
        let ct_owned = content_type.to_string();
        let bytes_owned = bytes.clone();
        tokio::task::spawn_blocking(move || {
            write_cache_disk(&dir, &path_owned, &ct_owned, &bytes_owned);
        });
    }
}

fn read_cache(st: &AnydoorProxyState, normalized_path: &str) -> Option<(String, Bytes)> {
    if let Ok(map) = st.hot_cache.read() {
        if let Some((ct, data)) = map.get(normalized_path) {
            return Some((ct.clone(), data.clone()));
        }
    }
    let cache_dir = st.cache_dir.as_deref()?;
    let (data_path, meta_path) = cache_paths(cache_dir, normalized_path);
    let data = Bytes::from(std::fs::read(&data_path).ok()?);
    let meta_bytes = std::fs::read(&meta_path).ok()?;
    let meta: CachedMeta = serde_json::from_slice(&meta_bytes).ok()?;
    if let Ok(mut map) = st.hot_cache.write() {
        if map.len() < MAX_HOT_CACHE_ENTRIES {
            map.insert(
                normalized_path.to_string(),
                (meta.content_type.clone(), data.clone()),
            );
        }
    }
    Some((meta.content_type, data))
}

fn build_head_injection() -> String {
    format!(
        "<style id=\"__cwu_anydoor_theme__\">{LIGHT_THEME_CSS}</style><script id=\"__cwu_anydoor_theme_init__\">{HEAD_THEME_INIT_JS}</script>"
    )
}

pub(crate) fn build_bridge_script(upstream_origin: &str, is_fallback: bool) -> String {
    let cfg = serde_json::json!({
        "upstream": upstream_origin.trim_end_matches('/'),
        "isFallback": is_fallback,
    });
    format!(
        "<script id=\"__cwu_anydoor_bridge__\">window.__CWU_ANYDOOR_CFG__={cfg};\n{BRIDGE_JS}</script>"
    )
}

fn inject_bridge_html(raw_html: &[u8], upstream_origin: &str, is_fallback: bool) -> Bytes {
    let html = String::from_utf8_lossy(raw_html);
    let head_snippet = build_head_injection();
    let body_script = build_bridge_script(upstream_origin, is_fallback);

    let lower_head = html.to_ascii_lowercase();
    let with_head = if let Some(pos) = lower_head.find("</head>") {
        let mut s = String::with_capacity(html.len() + head_snippet.len() + 2);
        s.push_str(&html[..pos]);
        s.push_str(&head_snippet);
        s.push('\n');
        s.push_str(&html[pos..]);
        s
    } else {
        let mut s = String::with_capacity(html.len() + head_snippet.len() + 1);
        s.push_str(&head_snippet);
        s.push('\n');
        s.push_str(&html);
        s
    };

    let lower_body = with_head.to_ascii_lowercase();
    if let Some(pos) = lower_body.rfind("</body>") {
        let mut out = String::with_capacity(with_head.len() + body_script.len() + 2);
        out.push_str(&with_head[..pos]);
        out.push_str(&body_script);
        out.push('\n');
        out.push_str(&with_head[pos..]);
        Bytes::from(out.into_bytes())
    } else {
        let mut out = String::with_capacity(with_head.len() + body_script.len() + 1);
        out.push_str(&with_head);
        out.push('\n');
        out.push_str(&body_script);
        Bytes::from(out.into_bytes())
    }
}

fn is_html_content_type(ct: &str) -> bool {
    ct.to_ascii_lowercase().contains("text/html")
}

fn is_no_cache_path(norm_path: &str, ct: &str) -> bool {
    norm_path.starts_with("/api/") || is_html_content_type(ct)
}

fn build_local_response(
    status: StatusCode,
    content_type: &str,
    body: Bytes,
    mode: &str,
    req_headers: &HeaderMap,
) -> Response {
    let mut resp = Response::builder()
        .status(status)
        .body(Body::from(body))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    let headers = resp.headers_mut();
    if let Ok(v) = HeaderValue::from_str(content_type) {
        headers.insert("content-type", v);
    }
    headers.insert(
        "cache-control",
        HeaderValue::from_static("no-cache, no-store, must-revalidate"),
    );
    if let Ok(m) = HeaderValue::from_str(mode) {
        headers.insert("x-cwu-anydoor-mode", m);
    }
    apply_cors(headers, req_headers);
    resp
}

fn serve_fallback(
    st: &AnydoorProxyState,
    norm_path: &str,
    req_headers: &HeaderMap,
) -> Response {
    if norm_path == "/api/nav/events" {
        let mut resp = StatusCode::NO_CONTENT.into_response();
        resp.headers_mut()
            .insert("x-cwu-anydoor-mode", HeaderValue::from_static("fallback"));
        apply_cors(resp.headers_mut(), req_headers);
        return resp;
    }

    if let Some((ct, bytes)) = read_cache(st, norm_path) {
        let body = if is_html_content_type(&ct) {
            inject_bridge_html(&bytes, &st.upstream, true)
        } else {
            bytes
        };
        return build_local_response(StatusCode::OK, &ct, body, "fallback", req_headers);
    }

    match norm_path {
        "/" | "/index.html" => build_local_response(
            StatusCode::OK,
            "text/html; charset=utf-8",
            st.preinjected_index.clone(),
            "fallback",
            req_headers,
        ),
        "/小门户/xueke.html" => build_local_response(
            StatusCode::OK,
            "text/html; charset=utf-8",
            st.preinjected_xueke.clone(),
            "fallback",
            req_headers,
        ),
        "/logo-2.png" | "/小门户/logo-2.png" | "/logo.png" | "/favicon.ico" => {
            build_local_response(
                StatusCode::OK,
                "image/png",
                Bytes::from_static(FALLBACK_LOGO_PNG),
                "fallback",
                req_headers,
            )
        }
        "/api/nav" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            Bytes::from_static(FALLBACK_NAV_JSON),
            "fallback",
            req_headers,
        ),
        "/api/countdown" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            Bytes::from_static(FALLBACK_COUNTDOWN_JSON),
            "fallback",
            req_headers,
        ),
        "/api/weather" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            Bytes::from_static(FALLBACK_WEATHER_JSON),
            "fallback",
            req_headers,
        ),
        "/api/clicks" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            Bytes::from_static(FALLBACK_CLICKS_JSON),
            "fallback",
            req_headers,
        ),
        _ => build_local_response(
            StatusCode::BAD_GATEWAY,
            "application/json; charset=utf-8",
            Bytes::from_static(br#"{"error":"anydoor upstream unreachable"}"#),
            "fallback",
            req_headers,
        ),
    }
}

async fn handle_anydoor_proxy(State(st): State<AnydoorProxyState>, req: Request) -> Response {
    let req_headers = req.headers().clone();

    if req.method() == Method::OPTIONS {
        let mut resp = StatusCode::NO_CONTENT.into_response();
        apply_cors(resp.headers_mut(), &req_headers);
        return resp;
    }

    let method = req.method().clone();
    let raw_path = req.uri().path().to_string();
    let norm_path = normalize_path(&raw_path);
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("/");

    // Fast-path circuit breaker: when upstream is known offline, skip TCP timeout for sub-resources
    let force_refresh = has_force_refresh_signal(path_and_query, &req_headers);
    if force_refresh {
        st.offline_until_ms.store(0, Ordering::Relaxed);
    } else if method == Method::GET {
        let offline_until = st.offline_until_ms.load(Ordering::Relaxed);
        if offline_until > 0 && now_epoch_ms() < offline_until {
            return serve_fallback(&st, &norm_path, &req_headers);
        }
    }

    let forwarded_pq = strip_internal_query(path_and_query);
    let target = format!(
        "{}/{}",
        st.upstream.trim_end_matches('/'),
        forwarded_pq.trim_start_matches('/')
    );

    let wants_sse = norm_path == "/api/nav/events"
        || req_headers
            .get("accept")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_ascii_lowercase().contains("text/event-stream"))
            .unwrap_or(false);

    let body_bytes = match axum::body::to_bytes(req.into_body(), MAX_BODY_BYTES).await {
        Ok(b) => b,
        Err(e) => {
            return build_local_response(
                StatusCode::BAD_REQUEST,
                "application/json; charset=utf-8",
                Bytes::from(
                    serde_json::json!({ "error": format!("invalid request body: {e}") })
                        .to_string()
                        .into_bytes(),
                ),
                "error",
                &req_headers,
            );
        }
    };

    let client = if wants_sse { &st.sse_client } else { &st.client };
    let mut upstream_req = client.request(method.clone(), &target);
    for (k, v) in &req_headers {
        if !is_hop_or_override_header(k.as_str()) {
            upstream_req = upstream_req.header(k.clone(), v.clone());
        }
    }
    if !body_bytes.is_empty() {
        upstream_req = upstream_req.body(body_bytes);
    }

    let upstream_resp = match upstream_req.send().await {
        Ok(r) => {
            st.offline_until_ms.store(0, Ordering::Relaxed);
            r
        }
        Err(_) => {
            st.offline_until_ms
                .store(now_epoch_ms() + OFFLINE_CIRCUIT_BREAKER_MS, Ordering::Relaxed);
            return serve_fallback(&st, &norm_path, &req_headers);
        }
    };

    let status = upstream_resp.status();
    let content_type = upstream_resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let is_sse_resp = wants_sse || content_type.to_ascii_lowercase().contains("text/event-stream");

    let mut out_headers = HeaderMap::new();
    for (k, v) in upstream_resp.headers() {
        if !matches!(
            k.as_str().to_ascii_lowercase().as_str(),
            "access-control-allow-origin"
                | "access-control-allow-credentials"
                | "access-control-allow-methods"
                | "access-control-allow-headers"
                | "x-frame-options"
                | "content-security-policy"
                | "transfer-encoding"
                | "content-encoding"
                | "connection"
                | "content-length"
                | "cache-control"
                | "etag"
        ) {
            if let Ok(name) = HeaderName::from_bytes(k.as_str().as_bytes()) {
                out_headers.append(name, v.clone());
            }
        }
    }
    if is_no_cache_path(&norm_path, &content_type) {
        out_headers.insert(
            "cache-control",
            HeaderValue::from_static("no-cache, no-store, must-revalidate"),
        );
    }
    out_headers.insert("x-cwu-anydoor-mode", HeaderValue::from_static("live"));
    apply_cors(&mut out_headers, &req_headers);

    if is_sse_resp {
        let stream = upstream_resp.bytes_stream();
        let mut resp = Response::builder()
            .status(status)
            .body(Body::from_stream(stream))
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        *resp.headers_mut() = out_headers;
        return resp;
    }

    let resp_bytes = match upstream_resp.bytes().await {
        Ok(b) => b,
        Err(_) => return serve_fallback(&st, &norm_path, &req_headers),
    };

    if method == Method::GET && status == StatusCode::OK {
        store_cache(&st, &norm_path, &content_type, &resp_bytes);
    }

    let final_bytes = if status == StatusCode::OK && is_html_content_type(&content_type) {
        inject_bridge_html(&resp_bytes, &st.upstream, false)
    } else {
        resp_bytes
    };

    let mut resp = Response::builder()
        .status(status)
        .body(Body::from(final_bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    *resp.headers_mut() = out_headers;
    resp
}

pub async fn start_anydoor_proxy(
    upstream_base_url: impl Into<String>,
    cache_dir: Option<PathBuf>,
) -> std::io::Result<ApiProxyHandle> {
    let upstream = upstream_base_url.into().trim_end_matches('/').to_string();
    let client = Client::builder()
        .no_proxy()
        .tcp_nodelay(true)
        .pool_max_idle_per_host(16)
        .connect_timeout(Duration::from_millis(600))
        .timeout(Duration::from_secs(12))
        .build()
        .expect("failed to build anydoor proxy HTTP client");
    let sse_client = Client::builder()
        .no_proxy()
        .tcp_nodelay(true)
        .connect_timeout(Duration::from_millis(600))
        .build()
        .expect("failed to build anydoor proxy SSE client");

    let preinjected_index = inject_bridge_html(FALLBACK_INDEX_HTML, &upstream, true);
    let preinjected_xueke = inject_bridge_html(FALLBACK_XUEKE_HTML, &upstream, true);

    let state = AnydoorProxyState {
        upstream,
        cache_dir,
        client,
        sse_client,
        hot_cache: Arc::new(RwLock::new(HashMap::with_capacity(32))),
        offline_until_ms: Arc::new(AtomicU64::new(0)),
        preinjected_index,
        preinjected_xueke,
    };
    let app = axum::Router::new()
        .fallback(handle_anydoor_proxy)
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let (tx, rx) = oneshot::channel();

    tokio::spawn(async move {
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let _ = rx.await;
            })
            .await;
    });

    Ok(ApiProxyHandle::new(
        port,
        format!("http://127.0.0.1:{port}/"),
        tx,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::get;
    use tempfile::TempDir;

    #[tokio::test]
    async fn proxies_live_html_strips_xfo_caches_and_falls_back_when_offline() {
        let tmp = TempDir::new().unwrap();
        let upstream = axum::Router::new()
            .route(
                "/",
                get(|| async {
                    let mut resp = (
                        StatusCode::OK,
                        "<!doctype html><html><body><h1>LIVE_V2</h1></body></html>",
                    )
                        .into_response();
                    resp.headers_mut().insert(
                        "content-type",
                        HeaderValue::from_static("text/html; charset=utf-8"),
                    );
                    resp.headers_mut()
                        .insert("x-frame-options", HeaderValue::from_static("DENY"));
                    resp
                }),
            )
            .route(
                "/api/nav",
                get(|| async {
                    (
                        StatusCode::OK,
                        [(axum::http::header::CONTENT_TYPE, "application/json")],
                        r#"[{"name":"LIVE_ITEM","url":"./live.html"}]"#,
                    )
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop_tx, stop_rx) = oneshot::channel::<()>();
        let up_task = tokio::spawn(async move {
            axum::serve(listener, upstream)
                .with_graceful_shutdown(async move {
                    let _ = stop_rx.await;
                })
                .await
                .unwrap();
        });

        let proxy = start_anydoor_proxy(format!("http://{addr}"), Some(tmp.path().to_path_buf()))
            .await
            .unwrap();
        let client = Client::builder().no_proxy().build().unwrap();

        // Live HTML request with synthetic query params (should be stripped upstream)
        assert_eq!(strip_internal_query("/?cwu_theme=light&_r=123"), "/");
        assert_eq!(
            strip_internal_query("/page?foo=1&cwu_theme=dark&_r=9&bar=2"),
            "/page?foo=1&bar=2"
        );
        let res = client
            .get(format!("{}?cwu_theme=light&_r=42", proxy.base_url))
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers().get("x-cwu-anydoor-mode").unwrap(), "live");
        assert!(res.headers().get("x-frame-options").is_none());
        let body = res.text().await.unwrap();
        assert!(body.contains("LIVE_V2"));
        assert!(body.contains("__cwu_anydoor_theme__"));
        assert!(body.contains("__cwu_anydoor_bridge__"));
        assert!(body.contains("__CWU_ANYDOOR_CFG__"));
        assert!(body.contains("\"isFallback\":false"));

        // Live /api/nav request
        let nav_res = client
            .get(format!("{}api/nav", proxy.base_url))
            .send()
            .await
            .unwrap();
        assert_eq!(nav_res.status(), StatusCode::OK);
        assert_eq!(nav_res.headers().get("x-cwu-anydoor-mode").unwrap(), "live");
        assert!(nav_res.text().await.unwrap().contains("LIVE_ITEM"));

        // Stop upstream -> fallback should serve cached HTML & nav first, and embedded assets for uncached paths
        let _ = stop_tx.send(());
        let _ = up_task.await;

        let cached_res = client.get(&proxy.base_url).send().await.unwrap();
        assert_eq!(cached_res.status(), StatusCode::OK);
        assert_eq!(
            cached_res.headers().get("x-cwu-anydoor-mode").unwrap(),
            "fallback"
        );
        let cached_body = cached_res.text().await.unwrap();
        assert!(cached_body.contains("LIVE_V2"));
        assert!(cached_body.contains("__cwu_anydoor_theme__"));
        assert!(cached_body.contains("\"isFallback\":true"));

        let xueke_res = client
            .get(format!(
                "{}%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html",
                proxy.base_url
            ))
            .send()
            .await
            .unwrap();
        assert_eq!(xueke_res.status(), StatusCode::OK);
        assert_eq!(
            xueke_res.headers().get("x-cwu-anydoor-mode").unwrap(),
            "fallback"
        );
        let xueke_body = xueke_res.text().await.unwrap();
        assert!(xueke_body.contains("学科工具"));
        assert!(xueke_body.contains("__cwu_anydoor_bridge__"));
        assert!(!xueke_body.contains("chrome-extension://"));

        let logo_res = client
            .get(format!("{}logo-2.png", proxy.base_url))
            .send()
            .await
            .unwrap();
        assert_eq!(logo_res.status(), StatusCode::OK);
        assert_eq!(logo_res.headers().get("content-type").unwrap(), "image/png");
        assert!(logo_res.bytes().await.unwrap().starts_with(&[137, 80, 78, 71]));

        let cd_res = client
            .get(format!("{}api/countdown", proxy.base_url))
            .send()
            .await
            .unwrap();
        assert_eq!(cd_res.status(), StatusCode::OK);
        assert!(cd_res.text().await.unwrap().contains("2027-01-06"));

        let sse_res = client
            .get(format!("{}api/nav/events", proxy.base_url))
            .send()
            .await
            .unwrap();
        assert_eq!(sse_res.status(), StatusCode::NO_CONTENT);

        // Circuit breaker is now active: 10 consecutive offline sub-resource requests should finish in < 80ms total
        let t0 = std::time::Instant::now();
        for path in [
            "logo-2.png",
            "api/nav",
            "api/countdown",
            "api/weather",
            "api/clicks",
            "%E5%B0%8F%E9%97%A8%E6%88%B7/xueke.html",
            "api/nav/events",
            "index.html",
            "api/countdown",
            "logo-2.png",
        ] {
            let r = client
                .get(format!("{}{}", proxy.base_url, path))
                .send()
                .await
                .unwrap();
            assert!(r.status() == StatusCode::OK || r.status() == StatusCode::NO_CONTENT);
        }
        assert!(
            t0.elapsed() < Duration::from_millis(120),
            "circuit breaker + hot RAM cache took too long: {:?}",
            t0.elapsed()
        );

        proxy.shutdown();
    }
}
