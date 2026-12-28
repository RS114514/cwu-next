use base64::Engine;
use regex::Regex;
use reqwest::header::{
    HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, CACHE_CONTROL, CONTENT_TYPE, COOKIE, ORIGIN,
    PRAGMA, REFERER, SET_COOKIE, USER_AGENT,
};
use reqwest::redirect::Policy;
use reqwest::Client;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;

use crate::DEFAULT_AUTO_LOGOUT_TIME;

const CAMPUS_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/146.0.0.0 Safari/537.36 Edg/146.0.0.0";

#[derive(Debug, Error)]
pub enum CampusError {
    #[error("网络请求失败: {0}")]
    Http(#[from] reqwest::Error),
    #[error("尚未登录，请通过校园网账号登录")]
    NotLoggedIn,
    #[error("登录已过期，请重新登录")]
    SessionExpired,
    #[error("网络错误")]
    Network,
    #[error("{0}")]
    Message(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptchaResponse {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginOutcome {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub need_refresh_captcha: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookies: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MailItem {
    pub time: String,
    pub sender: String,
    pub link: String,
    pub heading: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MailAttachment {
    pub link: String,
    pub heading: String,
}

#[derive(Clone)]
pub struct CampusClient {
    base_url: String,
    http: Client,
    mail_http: Client,
    cookies: Arc<Mutex<HashMap<String, String>>>,
    csrf_token: Arc<Mutex<String>>,
}

impl CampusClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        let http = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .timeout(Duration::from_secs(10))
            .build()
            .expect("failed to build campus HTTP client");
        let mail_http = Client::builder()
            .no_proxy()
            .redirect(Policy::limited(5))
            .timeout(Duration::from_secs(6))
            .build()
            .expect("failed to build campus mail HTTP client");
        Self {
            base_url,
            http,
            mail_http,
            cookies: Arc::new(Mutex::new(HashMap::new())),
            csrf_token: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub fn set_base_url(&mut self, base_url: impl Into<String>) {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
    }

    pub fn reset_state(&self) {
        if let Ok(mut c) = self.cookies.lock() {
            c.clear();
        }
        if let Ok(mut t) = self.csrf_token.lock() {
            t.clear();
        }
    }

    fn save_set_cookies(&self, headers: &HeaderMap) {
        let mut jar = match self.cookies.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        for hv in headers.get_all(SET_COOKIE).iter() {
            if let Ok(s) = hv.to_str() {
                if let Some(first) = s.split(';').next() {
                    if let Some((k, v)) = first.split_once('=') {
                        let k = k.trim();
                        let v = v.trim();
                        if !k.is_empty() && !v.is_empty() {
                            jar.insert(k.to_string(), v.to_string());
                        }
                    }
                }
            }
        }
    }

    fn cookie_header(&self) -> Option<String> {
        let jar = self.cookies.lock().ok()?;
        if jar.is_empty() {
            return None;
        }
        let s = jar
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ");
        Some(s)
    }

    fn current_cookies(&self) -> HashMap<String, String> {
        self.cookies
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    fn common_headers(&self, accept: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(USER_AGENT, HeaderValue::from_static(CAMPUS_UA));
        if let Ok(v) = HeaderValue::from_str(accept) {
            h.insert(ACCEPT, v);
        }
        h.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("zh-CN,zh;q=0.9"));
        h.insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
        h.insert(PRAGMA, HeaderValue::from_static("no-cache"));
        if let Some(cookie) = self.cookie_header() {
            if let Ok(v) = HeaderValue::from_str(&cookie) {
                h.insert(COOKIE, v);
            }
        }
        h
    }

    fn store_csrf_from_html(&self, html: &str) {
        if let Some(tok) = parse_csrf_token(html) {
            if let Ok(mut g) = self.csrf_token.lock() {
                *g = tok;
            }
        }
    }

    fn has_csrf_and_cookie(&self) -> bool {
        let has_cookie = self
            .cookies
            .lock()
            .map(|g| g.contains_key("csrftoken"))
            .unwrap_or(false);
        let has_tok = self
            .csrf_token
            .lock()
            .map(|g| !g.is_empty())
            .unwrap_or(false);
        has_cookie && has_tok
    }

    fn get_csrf_tokens(&self) -> (Option<String>, Option<String>) {
        let cookie_tok = self
            .cookies
            .lock()
            .ok()
            .and_then(|g| g.get("csrftoken").cloned());
        let form_tok = self
            .csrf_token
            .lock()
            .ok()
            .and_then(|g| if g.is_empty() { None } else { Some(g.clone()) });
        (cookie_tok, form_tok)
    }

    pub async fn fetch_captcha(&self) -> CaptchaResponse {
        let res = async {
            let login_url = format!("{}/account/login4Stu/", self.base_url);
            let resp = self
                .http
                .get(&login_url)
                .headers(self.common_headers(
                    "text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,image/apng,*/*;q=0.8",
                ))
                .send()
                .await?;
            self.save_set_cookies(resp.headers());
            let body = resp.text().await?;
            self.store_csrf_from_html(&body);

            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let cap_url = format!("{}/account/create_code_img2/?t={ts}", self.base_url);
            let img_resp = self
                .http
                .get(&cap_url)
                .headers(self.common_headers("image/webp,image/apng,image/*,*/*;q=0.8"))
                .send()
                .await?;
            self.save_set_cookies(img_resp.headers());
            let bytes = img_resp.bytes().await?;
            let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
            Ok::<_, reqwest::Error>(format!("data:image/png;base64,{b64}"))
        }
        .await;

        match res {
            Ok(image) => CaptchaResponse {
                success: true,
                image: Some(image),
                error: None,
            },
            Err(err) => {
                self.reset_state();
                CaptchaResponse {
                    success: false,
                    image: None,
                    error: Some(err.to_string()),
                }
            }
        }
    }

    pub async fn login(
        &self,
        username: &str,
        password: &str,
        check_code: &str,
        auto_logout_time: Option<&str>,
    ) -> LoginOutcome {
        let active_logout_time = auto_logout_time
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(DEFAULT_AUTO_LOGOUT_TIME);

        if !self.has_csrf_and_cookie() {
            let login_url = format!("{}/account/login4Stu/", self.base_url);
            if let Ok(resp) = self
                .http
                .get(&login_url)
                .headers(self.common_headers(
                    "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
                ))
                .send()
                .await
            {
                self.save_set_cookies(resp.headers());
                if let Ok(html) = resp.text().await {
                    let (_, existing_form) = self.get_csrf_tokens();
                    if existing_form.is_none() {
                        self.store_csrf_from_html(&html);
                    }
                }
            }
        }

        let (csrf_cookie, csrf_form) = self.get_csrf_tokens();
        let mut params = vec![
            format!("username={}", urlencoding::encode(username)),
            format!("password={}", urlencoding::encode(password)),
            format!("checkCode={}", urlencoding::encode(check_code)),
            format!(
                "autoLogoutTime={}",
                urlencoding::encode(active_logout_time)
            ),
        ];
        if let Some(tok) = &csrf_form {
            params.push(format!("csrfmiddlewaretoken={}", urlencoding::encode(tok)));
        }
        let body_str = params.join("&");

        let login_url = format!("{}/account/login4Stu/", self.base_url);
        let mut headers = self.common_headers(
            "text/html,application/xhtml+xml,application/xml;q=0.9,image/webp,image/apng,*/*;q=0.8",
        );
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        if let Ok(v) = HeaderValue::from_str(&login_url) {
            headers.insert(REFERER, v);
        }
        if let Ok(v) = HeaderValue::from_str(&self.base_url) {
            headers.insert(ORIGIN, v);
        }
        headers.insert("Upgrade-Insecure-Requests", HeaderValue::from_static("1"));
        if let Some(tok) = &csrf_cookie {
            if let Ok(v) = HeaderValue::from_str(tok) {
                headers.insert("X-CSRFToken", v);
            }
        }

        let resp = match self
            .http
            .post(&login_url)
            .headers(headers)
            .body(body_str)
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                self.reset_state();
                return LoginOutcome {
                    success: false,
                    message: None,
                    error: Some(format!("网络请求失败: {e}")),
                    need_refresh_captcha: true,
                    session_id: None,
                    cookies: None,
                };
            }
        };

        let status = resp.status().as_u16();
        let redirect_url = resp
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        self.save_set_cookies(resp.headers());

        let resp_body = if status == 301 || status == 302 {
            String::new()
        } else {
            resp.text().await.unwrap_or_default()
        };

        let err_msg = extract_login_error(&resp_body);
        let cookies = self.current_cookies();
        let has_session = cookies.contains_key("sessionid");

        let root_slash = format!("{}/", self.base_url);
        let redirect_ok = status == 302
            && (redirect_url.contains("/home")
                || redirect_url.contains("/account/home")
                || redirect_url == "/"
                || redirect_url == root_slash);
        let body_ok = status == 200
            && has_session
            && !resp_body.contains("<title>登入")
            && !resp_body.contains("id_username");

        if err_msg.is_none() && (redirect_ok || body_ok) {
            let session_id = cookies.get("sessionid").cloned();
            LoginOutcome {
                success: true,
                message: Some("登录成功".to_string()),
                error: None,
                need_refresh_captcha: false,
                session_id,
                cookies: Some(cookies),
            }
        } else {
            let error = err_msg.unwrap_or_else(|| "登录失败，请检查账号、密码或验证码".to_string());
            self.reset_state();
            LoginOutcome {
                success: false,
                message: None,
                error: Some(error),
                need_refresh_captcha: true,
                session_id: None,
                cookies: None,
            }
        }
    }

    pub async fn fetch_mail_list(&self, session_id: &str) -> Result<Vec<MailItem>, CampusError> {
        if session_id.trim().is_empty() {
            return Err(CampusError::NotLoggedIn);
        }
        let url = format!("{}/sitemessage/message-Receive-list/", self.base_url);
        let html = self
            .mail_http
            .get(&url)
            .header(COOKIE, format!("sessionid={session_id}"))
            .send()
            .await
            .map_err(|_| CampusError::Network)?
            .text()
            .await
            .map_err(|_| CampusError::Network)?;

        if !html.contains("收件") {
            return Err(CampusError::SessionExpired);
        }
        Ok(parse_mail_list_html(&html))
    }

    pub async fn fetch_mail_detail(
        &self,
        session_id: &str,
        path: &str,
    ) -> Result<Vec<MailAttachment>, CampusError> {
        if session_id.trim().is_empty() {
            return Err(CampusError::NotLoggedIn);
        }
        let url = if path.starts_with("http://") || path.starts_with("https://") {
            path.to_string()
        } else {
            format!("{}{path}", self.base_url)
        };
        let html = self
            .mail_http
            .get(&url)
            .header(COOKIE, format!("sessionid={session_id}"))
            .send()
            .await
            .map_err(|_| CampusError::Network)?
            .text()
            .await
            .map_err(|_| CampusError::Network)?;

        if !html.contains("收件") {
            return Err(CampusError::SessionExpired);
        }
        Ok(parse_mail_detail_html(&html))
    }
}

pub fn parse_csrf_token(html: &str) -> Option<String> {
    if html.is_empty() {
        return None;
    }
    let re1 = Regex::new(r#"(?i)name=["']csrfmiddlewaretoken["']\s+value=["']([^"']+)["']"#).ok()?;
    if let Some(cap) = re1.captures(html) {
        return cap.get(1).map(|m| m.as_str().to_string());
    }
    let re2 = Regex::new(r#"(?i)value=["']([^"']+)["']\s+name=["']csrfmiddlewaretoken["']"#).ok()?;
    re2.captures(html)
        .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
}

fn extract_login_error(body: &str) -> Option<String> {
    if body.is_empty() {
        return None;
    }
    const KEYWORDS: &[&str] = &[
        "验证码错误",
        "账户名或密码错误",
        "用户名或密码错误",
        "密码错误",
        "账户不存在",
        "用户不存在",
        "密码不正确",
        "无法在校外登录",
    ];
    for kw in KEYWORDS {
        if body.contains(kw) {
            return Some((*kw).to_string());
        }
    }
    if let Ok(re) = Regex::new(
        r#"(?i)class=["'][^"']*(?:error|alert|danger|warning)[^"']*["'][^>]*>([^<]+)<"#,
    ) {
        if let Some(cap) = re.captures(body) {
            let txt = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("");
            if !txt.is_empty() {
                return Some(txt.to_string());
            }
        }
    }
    if let Ok(re) = Regex::new(
        r#"(验证码[^<"']{0,20}|用户名[^<"']{0,20}|密码[^<"']{0,20}|错误[^<"']{0,20}|失败[^<"']{0,20})"#,
    ) {
        if let Some(cap) = re.captures(body) {
            if let Some(m) = cap.get(1) {
                let cleaned = m.as_str().trim();
                if !cleaned.is_empty() {
                    return Some(cleaned.to_string());
                }
            }
        }
    }
    None
}

fn strip_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

pub fn parse_mail_list_html(html: &str) -> Vec<MailItem> {
    let doc = Html::parse_document(html);
    let row_sel = Selector::parse("body > div.container > div:nth-child(2) > table > tbody > tr")
        .unwrap();
    let time_sel = Selector::parse("td:nth-child(5)").unwrap();
    let sender_sel = Selector::parse("td:nth-child(4) > a").unwrap();
    let link_sel = Selector::parse("td:nth-child(3) > a").unwrap();

    let mut out = Vec::new();
    for row in doc.select(&row_sel) {
        if row.value().attr("id").is_none() {
            break;
        }
        let link_el = match row.select(&link_sel).next() {
            Some(el) => el,
            None => continue,
        };
        let link = link_el.value().attr("href").unwrap_or("").trim().to_string();
        let heading = link_el.text().collect::<String>().trim().to_string();
        let time = row
            .select(&time_sel)
            .next()
            .map(|el| strip_ws(&el.text().collect::<String>()))
            .unwrap_or_default();
        let sender = row
            .select(&sender_sel)
            .next()
            .map(|el| strip_ws(&el.text().collect::<String>()))
            .unwrap_or_default();
        out.push(MailItem {
            time,
            sender,
            link,
            heading,
        });
    }
    out
}

pub fn parse_mail_detail_html(html: &str) -> Vec<MailAttachment> {
    let doc = Html::parse_document(html);
    let sel =
        Selector::parse("body > div.container > div.row.mb-5.w-90.justify-content-center > div a")
            .unwrap();
    let mut out = Vec::new();
    for a in doc.select(&sel) {
        let href = match a.value().attr("href") {
            Some(h) if !h.trim().is_empty() => h.trim().to_string(),
            _ => break,
        };
        let title = a.value().attr("title").unwrap_or("").trim().to_string();
        out.push(MailAttachment {
            link: href,
            heading: title,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::{HeaderMap as AxHeaders, StatusCode};
    use axum::response::{IntoResponse, Response};
    use axum::routing::get;
    use axum::Router;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Clone)]
    struct MockState {
        mode: Arc<Mutex<String>>,
        last_body: Arc<Mutex<String>>,
        last_csrf_hdr: Arc<Mutex<String>>,
        last_cookie_hdr: Arc<Mutex<String>>,
        login_get_hits: Arc<AtomicUsize>,
    }

    async fn mock_login_get(State(st): State<MockState>) -> Response {
        st.login_get_hits.fetch_add(1, Ordering::SeqCst);
        let body = r#"<title>登入</title><form><input type="hidden" name="csrfmiddlewaretoken" value="form_tok_456"><input id="id_username"></form>"#;
        (
            StatusCode::OK,
            [(SET_COOKIE, "csrftoken=cookie_tok_123; Path=/")],
            body,
        )
            .into_response()
    }

    async fn mock_captcha(headers: AxHeaders) -> Response {
        let cookie = headers
            .get(COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        assert!(cookie.contains("csrftoken=cookie_tok_123"));
        (
            StatusCode::OK,
            [(CONTENT_TYPE, "image/png")],
            vec![0x89u8, 0x50, 0x4e, 0x47],
        )
            .into_response()
    }

    async fn mock_login_post(
        State(st): State<MockState>,
        headers: AxHeaders,
        body: Bytes,
    ) -> Response {
        let raw = String::from_utf8_lossy(&body).to_string();
        *st.last_body.lock().unwrap() = raw.clone();
        *st.last_csrf_hdr.lock().unwrap() = headers
            .get("x-csrftoken")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        *st.last_cookie_hdr.lock().unwrap() = headers
            .get(COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();

        if !raw.contains("autoLogoutTime=14d") || !raw.contains("csrfmiddlewaretoken=form_tok_456")
        {
            return (StatusCode::OK, r#"<div class="error">缺少参数</div>"#).into_response();
        }
        let mode = st.mode.lock().unwrap().clone();
        match mode.as_str() {
            "redirect_home" => (
                StatusCode::FOUND,
                [
                    ("location", "/home/index/"),
                    ("set-cookie", "sessionid=SESS_HOME; Path=/"),
                ],
                "",
            )
                .into_response(),
            "redirect_root" => (
                StatusCode::FOUND,
                [
                    ("location", "/"),
                    ("set-cookie", "sessionid=SESS_ROOT; Path=/"),
                ],
                "",
            )
                .into_response(),
            "ok_200" => (
                StatusCode::OK,
                [("set-cookie", "sessionid=SESS_200; Path=/")],
                "<title>首页</title><div>ok</div>",
            )
                .into_response(),
            _ => (
                StatusCode::OK,
                r#"<title>登入</title><div class="alert">验证码错误</div><input id="id_username">"#,
            )
                .into_response(),
        }
    }

    async fn mock_mail_list(headers: AxHeaders) -> Response {
        let cookie = headers
            .get(COOKIE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !cookie.contains("SESS_HOME") {
            return (StatusCode::OK, "<title>登入</title>").into_response();
        }
        let html = r#"<!doctype html><html><body><div class="container">
          <div>收件箱</div>
          <div><table><tbody>
            <tr id="m1"><td>1</td><td>2</td><td><a href="/sitemessage/detail/1/">  数学课件  </a></td><td><a href="/u/1"> 张 老师 </a></td><td> 2026年 12月28日 </td></tr>
            <tr><td>无id停止</td></tr>
          </tbody></table></div>
        </div></body></html>"#;
        (StatusCode::OK, html).into_response()
    }

    async fn mock_mail_detail() -> Response {
        let html = r#"<!doctype html><html><body><div class="container">
          <div>收件详情</div>
          <div class="row mb-5 w-90 justify-content-center"><div>
            <a href="/media/ch1.pptx" title="第一章.pptx">下载</a>
          </div></div>
        </div></body></html>"#;
        (StatusCode::OK, html).into_response()
    }

    #[tokio::test]
    async fn campus_login_and_mail_flow() {
        let st = MockState {
            mode: Arc::new(Mutex::new("redirect_home".to_string())),
            last_body: Arc::new(Mutex::new(String::new())),
            last_csrf_hdr: Arc::new(Mutex::new(String::new())),
            last_cookie_hdr: Arc::new(Mutex::new(String::new())),
            login_get_hits: Arc::new(AtomicUsize::new(0)),
        };

        let app = Router::new()
            .route("/account/login4Stu/", get(mock_login_get).post(mock_login_post))
            .route("/account/create_code_img2/", get(mock_captcha))
            .route("/sitemessage/message-Receive-list/", get(mock_mail_list))
            .route("/sitemessage/detail/1/", get(mock_mail_detail))
            .with_state(st.clone());

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

        let client = CampusClient::new(format!("http://{addr}"));

        // 1. Fetch captcha + CSRF
        let cap = client.fetch_captcha().await;
        assert!(cap.success);
        assert!(cap.image.unwrap().starts_with("data:image/png;base64,"));

        // 2. Login 302 /home/index/
        let res = client.login("2025001", "pw&1", "ab12", None).await;
        assert!(res.success);
        assert_eq!(res.session_id.as_deref(), Some("SESS_HOME"));
        assert_eq!(st.last_csrf_hdr.lock().unwrap().as_str(), "cookie_tok_123");
        assert!(st.last_body.lock().unwrap().contains("autoLogoutTime=14d"));
        assert!(st.last_body.lock().unwrap().contains("password=pw%261"));

        // 3. Mail list & detail
        let mails = client.fetch_mail_list("SESS_HOME").await.unwrap();
        assert_eq!(mails.len(), 1);
        assert_eq!(mails[0].heading, "数学课件");
        assert_eq!(mails[0].sender, "张老师");
        assert_eq!(mails[0].time, "2026年12月28日");

        let atts = client
            .fetch_mail_detail("SESS_HOME", &mails[0].link)
            .await
            .unwrap();
        assert_eq!(atts.len(), 1);
        assert_eq!(atts[0].link, "/media/ch1.pptx");
        assert_eq!(atts[0].heading, "第一章.pptx");

        // 4. Expired cookie detection
        let err = client.fetch_mail_list("EXPIRED").await.unwrap_err();
        assert!(matches!(err, CampusError::SessionExpired));

        // 5. Wrong captcha resets state
        *st.mode.lock().unwrap() = "wrong".to_string();
        let bad = client.login("2025001", "pw", "0000", None).await;
        assert!(!bad.success);
        assert_eq!(bad.error.as_deref(), Some("验证码错误"));
        assert!(bad.need_refresh_captcha);

        // 6. Auto-handshake after reset + 302 /
        let hits_before = st.login_get_hits.load(Ordering::SeqCst);
        *st.mode.lock().unwrap() = "redirect_root".to_string();
        let r_root = client.login("2025001", "pw", "cd34", None).await;
        assert!(r_root.success);
        assert_eq!(r_root.session_id.as_deref(), Some("SESS_ROOT"));
        assert!(st.login_get_hits.load(Ordering::SeqCst) > hits_before);

        // 7. 200 OK with valid sessionid
        *st.mode.lock().unwrap() = "ok_200".to_string();
        let r_200 = client.login("2025001", "pw", "ef56", None).await;
        assert!(r_200.success);
        assert_eq!(r_200.session_id.as_deref(), Some("SESS_200"));

        server.abort();
    }
}
