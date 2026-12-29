use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use percent_encoding::percent_decode_str;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::oneshot;

use crate::proxy::{apply_cors, is_hop_or_override_header, ApiProxyHandle};

const FALLBACK_INDEX_HTML: &[u8] = include_bytes!("../assets/anydoor-fallback/index.html");
const FALLBACK_XUEKE_HTML: &[u8] = include_bytes!("../assets/anydoor-fallback/xueke.html");
const FALLBACK_LOGO_PNG: &[u8] = include_bytes!("../assets/anydoor-fallback/logo-2.png");
const FALLBACK_NAV_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/nav.json");
const FALLBACK_COUNTDOWN_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/countdown.json");
const FALLBACK_WEATHER_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/weather.json");
const FALLBACK_CLICKS_JSON: &[u8] = include_bytes!("../assets/anydoor-fallback/clicks.json");

const MAX_CACHE_BYTES: usize = 2 * 1024 * 1024;
const MAX_BODY_BYTES: usize = 20 * 1024 * 1024;

#[derive(Clone)]
struct AnydoorProxyState {
    upstream: String,
    cache_dir: Option<PathBuf>,
    client: Client,
    sse_client: Client,
}

#[derive(Serialize, Deserialize)]
struct CachedMeta {
    content_type: String,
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

fn cache_paths(cache_dir: &Path, normalized_path: &str) -> (PathBuf, PathBuf) {
    let key = format!("{:016x}", fnv1a_64(normalized_path));
    (
        cache_dir.join(format!("{key}.bin")),
        cache_dir.join(format!("{key}.meta.json")),
    )
}

fn write_cache(cache_dir: &Path, normalized_path: &str, content_type: &str, bytes: &[u8]) {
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

fn read_cache(cache_dir: &Path, normalized_path: &str) -> Option<(String, Vec<u8>)> {
    let (data_path, meta_path) = cache_paths(cache_dir, normalized_path);
    let data = std::fs::read(&data_path).ok()?;
    let meta_bytes = std::fs::read(&meta_path).ok()?;
    let meta: CachedMeta = serde_json::from_slice(&meta_bytes).ok()?;
    Some((meta.content_type, data))
}

pub(crate) fn build_bridge_script(upstream_origin: &str, is_fallback: bool) -> String {
    let origin_json = serde_json::to_string(upstream_origin.trim_end_matches('/'))
        .unwrap_or_else(|_| "\"http://10.181.201.182:3008\"".to_string());
    let fallback_flag = if is_fallback { "true" } else { "false" };
    format!(
        r##"<script id="__cwu_anydoor_bridge__">(function(){{
  var UPSTREAM = {origin_json};
  var IS_FALLBACK = {fallback_flag};
  function safeDecode(p){{ try {{ return decodeURIComponent(p || ""); }} catch(_) {{ return p || ""; }} }}
  function resolveTarget(raw){{
    if (!raw) return "";
    var t = String(raw).trim();
    if (!t || t[0] === "#" || /^javascript:/i.test(t) || /^mailto:/i.test(t)) return "";
    try {{
      var u = new URL(t, UPSTREAM + window.location.pathname);
      if (u.origin === window.location.origin) {{
        return UPSTREAM + u.pathname + u.search + u.hash;
      }}
      return u.href;
    }} catch(_) {{
      return t;
    }}
  }}
  function dispatchLink(url, title, external){{
    if (!url || !window.parent || window.parent === window) return false;
    var curDec = safeDecode(window.location.pathname);
    var inXueke = /\/xueke\.html$/i.test(curDec);
    if (!external) {{
      try {{
        var parsed = new URL(url);
        var upOrigin = new URL(UPSTREAM).origin;
        var tgtDec = safeDecode(parsed.pathname);
        if (parsed.origin === upOrigin) {{
          if (!inXueke && /\/xueke\.html$/i.test(tgtDec)) {{
            window.parent.postMessage({{ type: "cwu:navigate-route", path: "/tools", query: {{ tab: "subject" }} }}, "*");
            return true;
          }}
          if (inXueke && (tgtDec === "/" || /^\/index\.html$/i.test(tgtDec))) {{
            window.parent.postMessage({{ type: "cwu:navigate-route", path: "/" }}, "*");
            return true;
          }}
        }}
      }} catch(_) {{}}
    }}
    if (external) {{
      window.parent.postMessage({{ type: "cwu:external-open", url: url }}, "*");
    }} else {{
      window.parent.postMessage({{ type: "cwu:webview-open", url: url, title: title || "" }}, "*");
    }}
    return true;
  }}
  function onAnchorEvent(e, isAux){{
    if (isAux && e.button !== 1) return;
    if (!e.target || !e.target.closest) return;
    var a = e.target.closest("a[href]");
    if (!a) return;
    if (document.body && document.body.classList.contains("admin") && a.closest(".nav-item")) return;
    var rawHref = a.getAttribute("href");
    var resolved = resolveTarget(rawHref);
    if (!resolved) return;
    var label = (a.getAttribute("title") || a.textContent || "").trim().replace(/\s+/g, " ").slice(0, 48);
    var ext = !!(isAux || e.ctrlKey || e.metaKey || e.shiftKey);
    if (dispatchLink(resolved, label, ext)) {{
      e.preventDefault();
      e.stopPropagation();
    }}
  }}
  document.addEventListener("click", function(e){{ onAnchorEvent(e, false); }}, true);
  document.addEventListener("auxclick", function(e){{ onAnchorEvent(e, true); }}, true);
  try {{
    var origOpen = window.open;
    window.open = function(url, target, features){{
      var resolved = resolveTarget(url);
      if (resolved && dispatchLink(resolved, "", false)) return null;
      return origOpen ? origOpen.call(window, url, target, features) : null;
    }};
  }} catch(_) {{}}
  try {{
    if (window.parent && window.parent !== window) {{
      window.parent.postMessage({{ type: "cwu:anydoor-ready", live: !IS_FALLBACK }}, "*");
    }}
  }} catch(_) {{}}
  if (IS_FALLBACK) {{
    function mountBadge(){{
      if (document.getElementById("__cwu_offline_badge__")) return;
      var root = document.body || document.documentElement;
      if (!root) return;
      var host = document.createElement("div");
      host.id = "__cwu_offline_badge__";
      host.style.cssText = "position:fixed;left:12px;top:12px;z-index:2147483646;";
      var sh = host.attachShadow ? host.attachShadow({{ mode: "open" }}) : host;
      var st = document.createElement("style");
      st.textContent = ".b{{appearance:none;border:1px solid rgba(233,180,85,0.45);background:rgba(24,26,32,0.82);color:#e9b455;border-radius:999px;padding:4px 10px;font-size:11.5px;cursor:pointer;backdrop-filter:blur(8px);-webkit-backdrop-filter:blur(8px);font-family:'PingFang SC','Microsoft YaHei',sans-serif;opacity:0.86;transition:opacity .15s}}.b:hover{{opacity:1}}";
      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "b";
      btn.textContent = "离线快照 · 点击刷新";
      btn.addEventListener("click", function(){{ location.reload(); }});
      sh.appendChild(st);
      sh.appendChild(btn);
      root.appendChild(host);
    }}
    if (document.body) mountBadge();
    else document.addEventListener("DOMContentLoaded", mountBadge, {{ once: true }});
  }}
}})();</script>"##
    )
}

fn inject_bridge_html(raw_html: &[u8], upstream_origin: &str, is_fallback: bool) -> Vec<u8> {
    let html = String::from_utf8_lossy(raw_html);
    let script = build_bridge_script(upstream_origin, is_fallback);
    let lower = html.to_ascii_lowercase();
    if let Some(pos) = lower.rfind("</body>") {
        let mut out = String::with_capacity(html.len() + script.len() + 2);
        out.push_str(&html[..pos]);
        out.push_str(&script);
        out.push('\n');
        out.push_str(&html[pos..]);
        out.into_bytes()
    } else {
        let mut out = String::with_capacity(html.len() + script.len() + 1);
        out.push_str(&html);
        out.push('\n');
        out.push_str(&script);
        out.into_bytes()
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
    body: Vec<u8>,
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

    if let Some(cache_dir) = st.cache_dir.as_deref() {
        if let Some((ct, bytes)) = read_cache(cache_dir, norm_path) {
            let body = if is_html_content_type(&ct) {
                inject_bridge_html(&bytes, &st.upstream, true)
            } else {
                bytes
            };
            return build_local_response(StatusCode::OK, &ct, body, "fallback", req_headers);
        }
    }

    match norm_path {
        "/" | "/index.html" => build_local_response(
            StatusCode::OK,
            "text/html; charset=utf-8",
            inject_bridge_html(FALLBACK_INDEX_HTML, &st.upstream, true),
            "fallback",
            req_headers,
        ),
        "/小门户/xueke.html" => build_local_response(
            StatusCode::OK,
            "text/html; charset=utf-8",
            inject_bridge_html(FALLBACK_XUEKE_HTML, &st.upstream, true),
            "fallback",
            req_headers,
        ),
        "/logo-2.png" | "/小门户/logo-2.png" | "/logo.png" | "/favicon.ico" => {
            build_local_response(
                StatusCode::OK,
                "image/png",
                FALLBACK_LOGO_PNG.to_vec(),
                "fallback",
                req_headers,
            )
        }
        "/api/nav" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            FALLBACK_NAV_JSON.to_vec(),
            "fallback",
            req_headers,
        ),
        "/api/countdown" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            FALLBACK_COUNTDOWN_JSON.to_vec(),
            "fallback",
            req_headers,
        ),
        "/api/weather" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            FALLBACK_WEATHER_JSON.to_vec(),
            "fallback",
            req_headers,
        ),
        "/api/clicks" => build_local_response(
            StatusCode::OK,
            "application/json; charset=utf-8",
            FALLBACK_CLICKS_JSON.to_vec(),
            "fallback",
            req_headers,
        ),
        _ => build_local_response(
            StatusCode::BAD_GATEWAY,
            "application/json; charset=utf-8",
            serde_json::json!({ "error": "anydoor upstream unreachable" })
                .to_string()
                .into_bytes(),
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
    let target = format!(
        "{}/{}",
        st.upstream.trim_end_matches('/'),
        path_and_query.trim_start_matches('/')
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
                serde_json::json!({ "error": format!("invalid request body: {e}") })
                    .to_string()
                    .into_bytes(),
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
        Ok(r) => r,
        Err(_) => return serve_fallback(&st, &norm_path, &req_headers),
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
        if let Some(cache_dir) = st.cache_dir.as_deref() {
            write_cache(cache_dir, &norm_path, &content_type, &resp_bytes);
        }
    }

    let final_bytes = if status == StatusCode::OK && is_html_content_type(&content_type) {
        inject_bridge_html(&resp_bytes, &st.upstream, false)
    } else {
        resp_bytes.to_vec()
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
        .connect_timeout(Duration::from_millis(2500))
        .timeout(Duration::from_secs(15))
        .build()
        .expect("failed to build anydoor proxy HTTP client");
    let sse_client = Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_millis(2500))
        .build()
        .expect("failed to build anydoor proxy SSE client");

    let state = AnydoorProxyState {
        upstream,
        cache_dir,
        client,
        sse_client,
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

        // Live HTML request
        let res = client.get(&proxy.base_url).send().await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers().get("x-cwu-anydoor-mode").unwrap(), "live");
        assert!(res.headers().get("x-frame-options").is_none());
        let body = res.text().await.unwrap();
        assert!(body.contains("LIVE_V2"));
        assert!(body.contains("__cwu_anydoor_bridge__"));
        assert!(body.contains("IS_FALLBACK = false"));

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
        assert!(cached_body.contains("IS_FALLBACK = true"));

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

        proxy.shutdown();
    }
}
