use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use reqwest::Client;
use std::time::Duration;
use tokio::sync::oneshot;

#[derive(Clone)]
struct ProxyState {
    upstream: String,
    client: Client,
}

pub struct ApiProxyHandle {
    pub port: u16,
    pub base_url: String,
    shutdown_tx: Option<oneshot::Sender<()>>,
}

impl ApiProxyHandle {
    pub(crate) fn new(port: u16, base_url: String, shutdown_tx: oneshot::Sender<()>) -> Self {
        Self {
            port,
            base_url,
            shutdown_tx: Some(shutdown_tx),
        }
    }

    pub fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

impl Drop for ApiProxyHandle {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

pub(crate) fn apply_cors(resp_headers: &mut HeaderMap, req_headers: &HeaderMap) {
    let origin = req_headers
        .get("origin")
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.is_empty());

    if let Some(orig) = origin {
        if let Ok(v) = HeaderValue::from_str(orig) {
            resp_headers.insert("access-control-allow-origin", v);
            resp_headers.insert(
                "access-control-allow-credentials",
                HeaderValue::from_static("true"),
            );
            resp_headers.insert("vary", HeaderValue::from_static("Origin"));
        }
    } else {
        resp_headers.insert("access-control-allow-origin", HeaderValue::from_static("*"));
    }

    resp_headers.insert(
        "access-control-allow-methods",
        HeaderValue::from_static("GET, POST, PUT, PATCH, DELETE, OPTIONS, HEAD"),
    );

    if let Some(req_hdrs) = req_headers
        .get("access-control-request-headers")
        .and_then(|v| v.to_str().ok())
    {
        if let Ok(v) = HeaderValue::from_str(req_hdrs) {
            resp_headers.insert("access-control-allow-headers", v);
            return;
        }
    }
    resp_headers.insert(
        "access-control-allow-headers",
        HeaderValue::from_static(
            "Content-Type, Authorization, Cache-Control, Pragma, X-Requested-With, X-CSRFToken",
        ),
    );
}

pub(crate) fn is_hop_or_override_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "host"
            | "origin"
            | "referer"
            | "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
            | "content-length"
            | "accept-encoding"
    )
}

async fn handle_proxy(State(st): State<ProxyState>, req: Request) -> Response {
    let req_headers = req.headers().clone();

    if req.method() == Method::OPTIONS {
        let mut resp = StatusCode::NO_CONTENT.into_response();
        apply_cors(resp.headers_mut(), &req_headers);
        return resp;
    }

    let method = req.method().clone();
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

    let body_bytes = match axum::body::to_bytes(req.into_body(), 200 * 1024 * 1024).await {
        Ok(b) => b,
        Err(e) => {
            let mut resp = (StatusCode::BAD_REQUEST, format!("invalid request body: {e}"))
                .into_response();
            apply_cors(resp.headers_mut(), &req_headers);
            return resp;
        }
    };

    let mut upstream_req = st.client.request(method, &target);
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
        Err(e) => {
            let mut resp = (
                StatusCode::BAD_GATEWAY,
                serde_json::json!({ "error": format!("upstream unreachable: {e}") }).to_string(),
            )
                .into_response();
            resp.headers_mut()
                .insert("content-type", HeaderValue::from_static("application/json"));
            apply_cors(resp.headers_mut(), &req_headers);
            return resp;
        }
    };

    let status = upstream_resp.status();
    let mut out_headers = HeaderMap::new();
    for (k, v) in upstream_resp.headers() {
        if !matches!(
            k.as_str().to_ascii_lowercase().as_str(),
            "access-control-allow-origin"
                | "access-control-allow-credentials"
                | "access-control-allow-methods"
                | "access-control-allow-headers"
                | "transfer-encoding"
                | "content-encoding"
                | "connection"
                | "content-length"
        ) {
            if let Ok(name) = HeaderName::from_bytes(k.as_str().as_bytes()) {
                out_headers.append(name, v.clone());
            }
        }
    }
    apply_cors(&mut out_headers, &req_headers);

    let stream = upstream_resp.bytes_stream();
    let mut resp = Response::builder()
        .status(status)
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
    *resp.headers_mut() = out_headers;
    resp
}

pub async fn start_api_proxy(upstream_api_url: impl Into<String>) -> std::io::Result<ApiProxyHandle> {
    let upstream = upstream_api_url.into();
    let client = Client::builder()
        .no_proxy()
        .tcp_nodelay(true)
        .pool_max_idle_per_host(16)
        .connect_timeout(Duration::from_millis(1200))
        .timeout(Duration::from_secs(30))
        .build()
        .expect("failed to build proxy HTTP client");

    let state = ProxyState { upstream, client };
    let app = axum::Router::new()
        .fallback(handle_proxy)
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

    Ok(ApiProxyHandle {
        port,
        base_url: format!("http://127.0.0.1:{port}/"),
        shutdown_tx: Some(tx),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::{get, post};

    #[tokio::test]
    async fn proxies_requests_and_echoes_cors_origin() {
        let upstream = axum::Router::new()
            .route(
                "/api/stat/session/abc",
                get(|| async { r#"{"IsValid":true,"IsPriv":false}"# }),
            )
            .route(
                "/api/echo",
                post(|body: String| async move { format!("echo:{body}") }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let up_task = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

        let proxy = start_api_proxy(format!("http://{addr}/")).await.unwrap();
        let client = Client::builder().no_proxy().build().unwrap();

        // OPTIONS preflight
        let opt = client
            .request(Method::OPTIONS, format!("{}api/stat/session/abc", proxy.base_url))
            .header("Origin", "tauri://localhost")
            .header("Access-Control-Request-Headers", "Cache-Control")
            .send()
            .await
            .unwrap();
        assert_eq!(opt.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            opt.headers()
                .get("access-control-allow-origin")
                .unwrap()
                .to_str()
                .unwrap(),
            "tauri://localhost"
        );
        assert_eq!(
            opt.headers()
                .get("access-control-allow-credentials")
                .unwrap()
                .to_str()
                .unwrap(),
            "true"
        );

        // GET forwarded with Origin echoed
        let res = client
            .get(format!("{}api/stat/session/abc", proxy.base_url))
            .header("Origin", "http://tauri.localhost")
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            res.headers()
                .get("access-control-allow-origin")
                .unwrap()
                .to_str()
                .unwrap(),
            "http://tauri.localhost"
        );
        let text = res.text().await.unwrap();
        assert!(text.contains(r#""IsValid":true"#));

        // POST forwarded
        let post_res = client
            .post(format!("{}api/echo", proxy.base_url))
            .body("hello-cwu")
            .send()
            .await
            .unwrap();
        assert_eq!(post_res.text().await.unwrap(), "echo:hello-cwu");

        proxy.shutdown();
        up_task.abort();
    }
}
