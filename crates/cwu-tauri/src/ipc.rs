use crate::state::AppState;
use cwu_core::api::{DownloadOutcome, DownloadProgress};
use cwu_core::config::FolderSetting;
use cwu_core::{
    decrypt_update_info, default_subject_tools, display_version, fetch_live_anydoor_shortcuts,
    fetch_live_countdown, is_newer_version, list_directory, test_directory, verify_sha3_512,
    APP_VERSION, DEFAULT_UPDATE_PUBLIC_KEY_PEM,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;
use tauri::webview::{NewWindowResponse, WebviewBuilder};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Rect, WebviewUrl};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

#[derive(Clone, Serialize)]
struct IpcEventPayload {
    channel: String,
    args: Vec<Value>,
}

pub fn emit_ipc(app: &AppHandle, channel: &str, args: Vec<Value>) {
    let payload = IpcEventPayload {
        channel: channel.to_string(),
        args,
    };
    let _ = app.emit("cwu:ipc", payload);
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        #[cfg(not(target_os = "macos"))]
        let _ = win.set_skip_taskbar(false);
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        #[cfg(not(target_os = "macos"))]
        let _ = win.set_skip_taskbar(true);
        let _ = win.hide();
    }
}

pub fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            hide_main_window(app);
        } else {
            show_main_window(app);
        }
    }
}

pub fn bootstrap_script(
    proxy_base_url: &str,
    login_base_url: &str,
    anydoor_proxy_url: &str,
    anydoor_base_url: &str,
) -> String {
    let platform = if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    };
    let native_glass = cwu_platform::supports_native_glass();
    let app_version = display_version();
    format!(
        "window.__CWU_BOOTSTRAP__ = {{ apiUrl: {}, loginBaseURL: {}, anydoorProxyUrl: {}, anydoorBaseUrl: {}, platform: {}, nativeGlass: {}, appVersion: {} }};",
        serde_json::to_string(proxy_base_url).unwrap_or_else(|_| "\"\"".into()),
        serde_json::to_string(login_base_url).unwrap_or_else(|_| "\"\"".into()),
        serde_json::to_string(anydoor_proxy_url).unwrap_or_else(|_| "\"\"".into()),
        serde_json::to_string(anydoor_base_url).unwrap_or_else(|_| "\"\"".into()),
        serde_json::to_string(platform).unwrap_or_else(|_| "\"unknown\"".into()),
        native_glass,
        serde_json::to_string(app_version).unwrap_or_else(|_| "\"\"".into()),
    )
}

fn push_unread_count(app: &AppHandle, state: &AppState) {
    let count = state
        .notices
        .lock()
        .map(|g| g.unread_count())
        .unwrap_or(0);
    emit_ipc(app, "message.unreadCount.update", vec![json!(count)]);
}

pub async fn sync_articles(app: &AppHandle, state: &Arc<AppState>, send_ui_update: bool) {
    if !state.cookie_valid.load(Ordering::SeqCst) {
        return;
    }
    if state
        .article_fetching
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    let (cookie, api, notify) = {
        let cfg = state.config.lock().unwrap();
        let api = state.api.lock().unwrap().clone();
        (cfg.get().cookie.clone(), api, cfg.get().notify_when_update)
    };

    if cookie.is_empty() {
        state.article_fetching.store(false, Ordering::SeqCst);
        return;
    }

    let fetched = api.fetch_articles(&cookie).await;
    if let Ok(articles) = fetched {
        let (changed, all_desc, latest_unread) = {
            let mut notices = state.notices.lock().unwrap();
            let changed = notices.upsert_articles(&articles).unwrap_or(false);
            (changed, notices.list_desc(), notices.latest_unread())
        };
        if changed {
            if send_ui_update {
                emit_ipc(app, "message.notice.update", vec![json!(all_desc)]);
            }
            push_unread_count(app, state);
            if notify {
                let body = latest_unread
                    .map(|n| n.title)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "请打开春戊客户端查看公告".to_string());
                let _ = app
                    .notification()
                    .builder()
                    .title("新公告")
                    .body(body)
                    .show();
            }
        }
    }

    state.article_fetching.store(false, Ordering::SeqCst);
}

pub async fn update_daily_wallpaper(app: &AppHandle, state: &Arc<AppState>) {
    if state
        .wallpaper_busy
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    let api = state.api.lock().unwrap().clone();
    let res = async {
        let bytes = api
            .fetch_daily_wallpaper()
            .await
            .map_err(|e| e.to_string())?;
        let pic_dir = app
            .path()
            .picture_dir()
            .or_else(|_| app.path().app_data_dir())
            .map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&pic_dir).map_err(|e| e.to_string())?;
        let dest = pic_dir.join("daily.jpg");
        std::fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
        cwu_platform::set_desktop_wallpaper(&dest).map_err(|e| e.to_string())?;
        Ok::<(), String>(())
    }
    .await;

    if let Err(e) = res {
        tracing::warn!("daily wallpaper update skipped/failed: {e}");
    }
    state.wallpaper_busy.store(false, Ordering::SeqCst);
}

async fn wait_update_msg_ack(app: &AppHandle, state: &AppState, kind: &str, msg: Value) {
    let (tx, rx) = oneshot::channel();
    {
        let mut map = state.update_msg_tx.lock().unwrap();
        map.insert(kind.to_string(), tx);
    }
    emit_ipc(app, &format!("update.message.{kind}"), vec![msg]);
    let _ = tokio::time::timeout(Duration::from_secs(10), rx).await;
}

pub async fn run_update_check(app: &AppHandle, state: &Arc<AppState>, manual: bool) {
    if state
        .update_busy
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    let result = run_update_check_inner(app, state, manual).await;
    if let Err(msg) = result {
        if manual {
            emit_ipc(app, "preference.update.error", vec![json!(msg)]);
        }
    }
    state.update_busy.store(false, Ordering::SeqCst);
}

async fn run_update_check_inner(
    app: &AppHandle,
    state: &Arc<AppState>,
    manual: bool,
) -> Result<(), String> {
    let (api, custom_url, pub_key_pem) = {
        let cfg = state.config.lock().unwrap();
        let api = state.api.lock().unwrap().clone();
        let custom_url = cfg.get().update_url.clone();
        let pem = cfg
            .get()
            .update_public_key_pem
            .clone()
            .unwrap_or_else(|| DEFAULT_UPDATE_PUBLIC_KEY_PEM.to_string());
        (api, custom_url, pem)
    };

    let manifest = match api
        .fetch_update_manifest(custom_url.as_deref(), Some(APP_VERSION))
        .await
    {
        Ok(m) => m,
        Err(e) => {
            tracing::warn!("update manifest fetch failed: {e}");
            if manual {
                emit_ipc(app, "preference.update.getinfoError", vec![]);
            }
            return Ok(());
        }
    };

    let info = match decrypt_update_info(&manifest.info, &pub_key_pem) {
        Ok(i) => i,
        Err(e) => {
            tracing::warn!("update info decrypt failed: {e}");
            return Ok(());
        }
    };

    if !is_newer_version(&info.version.number, APP_VERSION) {
        if manual {
            emit_ipc(app, "preference.update.noNewVersion", vec![]);
        }
        return Ok(());
    }

    let (tx, rx) = oneshot::channel();
    *state.update_confirm_tx.lock().unwrap() = Some(tx);
    emit_ipc(app, "update.available", vec![json!(info)]);
    let accepted = rx.await.unwrap_or(false);
    if !accepted {
        return Ok(());
    }

    emit_ipc(app, "update.download.start", vec![]);
    wait_update_msg_ack(app, state, "updateInfo", json!(info)).await;
    wait_update_msg_ack(app, state, "info", json!("正在下载更新...")).await;

    let bytes = match api
        .download_bytes(&manifest.url, Duration::from_secs(100), 150 * 1024 * 1024)
        .await
    {
        Ok(b) => {
            emit_ipc(app, "update.download.complete", vec![]);
            wait_update_msg_ack(app, state, "info", json!("安装包下载完成")).await;
            b
        }
        Err(e) => {
            tracing::error!("update download failed: {e}");
            emit_ipc(app, "update.error", vec![json!("更新下载失败")]);
            wait_update_msg_ack(app, state, "error", json!("更新下载失败")).await;
            return Ok(());
        }
    };

    emit_ipc(app, "update.checking", vec![]);
    wait_update_msg_ack(
        app,
        state,
        "info",
        json!("正在校验更新...(应用可能失去响应,请耐心等待)"),
    )
    .await;

    if !info.sha3.is_empty() && !verify_sha3_512(&bytes, &info.sha3) {
        emit_ipc(app, "update.error", vec![json!("更新没有通过校验")]);
        wait_update_msg_ack(app, state, "error", json!("更新没有通过校验")).await;
        return Ok(());
    }

    emit_ipc(app, "update.checked", vec![]);
    wait_update_msg_ack(app, state, "info", json!("更新通过校验")).await;
    wait_update_msg_ack(app, state, "info", json!("做最后的准备...")).await;

    let cache_dir = state.data_dir.join("hotUpdateCache");
    std::fs::create_dir_all(&cache_dir).map_err(|_| "更新安装失败".to_string())?;
    let is_hot = manifest.is_hot();
    let payload_path = if is_hot {
        cache_dir.join("cwu-tauri.exe")
    } else {
        cache_dir.join("app.exe")
    };
    if let Err(e) = std::fs::write(&payload_path, &bytes) {
        tracing::error!("write update payload failed: {e}");
        wait_update_msg_ack(app, state, "error", json!("更新安装失败")).await;
        return Ok(());
    }

    let (rtx, rrx) = oneshot::channel();
    state
        .update_msg_tx
        .lock()
        .unwrap()
        .insert("readyToRestart".to_string(), rtx);
    emit_ipc(app, "update.readyToRestart", vec![]);
    if rrx.await.is_err() {
        return Ok(());
    }

    let launch_res = if is_hot {
        cwu_platform::apply_hot_update_and_prepare_restart(&payload_path)
    } else {
        cwu_platform::launch_installer(&payload_path)
    };
    if let Err(e) = launch_res {
        tracing::error!("failed to launch update: {e}");
        emit_ipc(app, "update.error", vec![json!("更新安装失败")]);
        wait_update_msg_ack(app, state, "error", json!("更新安装失败")).await;
        return Ok(());
    }

    state.is_quiting.store(true, Ordering::SeqCst);
    app.exit(0);
    Ok(())
}

async fn resolve_save_dir(app: &AppHandle, state: &AppState) -> Option<PathBuf> {
    let mode = state.config.lock().unwrap().get().auto_save_path.clone();
    match mode.as_str() {
        "query" => {
            let app_clone = app.clone();
            tokio::task::spawn_blocking(move || {
                app_clone
                    .dialog()
                    .file()
                    .blocking_pick_folder()
                    .and_then(|fp| fp.into_path().ok())
            })
            .await
            .ok()
            .flatten()
        }
        "downloads" => app.path().download_dir().ok(),
        _ => app.path().desktop_dir().ok(),
    }
}

pub const EMBEDDED_BROWSER_LABEL: &str = "embedded-browser";

fn embedded_bar_height() -> f64 {
    if cfg!(target_os = "macos") {
        30.0
    } else {
        32.0
    }
}

fn embedded_browser_rect_with_mode(app: &AppHandle, offscreen: bool) -> Option<Rect> {
    let win = app.get_window("main")?;
    let scale = win.scale_factor().unwrap_or(1.0);
    let inner = win.inner_size().ok()?;
    let bar_h = embedded_bar_height();
    let full_h = (inner.height as f64 / scale).max(1.0);
    let w = (inner.width as f64 / scale).max(1.0);
    let h = (full_h - bar_h).max(1.0);
    let y = if offscreen { full_h + 64.0 } else { bar_h };
    Some(Rect {
        position: LogicalPosition::new(0.0, y).into(),
        size: LogicalSize::new(w, h).into(),
    })
}

pub fn sync_embedded_browser_bounds(app: &AppHandle) {
    let preloading = app
        .try_state::<Arc<AppState>>()
        .map(|s| s.embedded_browser_preloading.load(Ordering::SeqCst))
        .unwrap_or(false);
    let is_open = app
        .try_state::<Arc<AppState>>()
        .and_then(|s| s.embedded_browser_url.lock().ok().map(|g| g.is_some()))
        .unwrap_or(false);
    if !is_open {
        return;
    }
    if let (Some(wv), Some(rect)) = (
        app.get_webview(EMBEDDED_BROWSER_LABEL),
        embedded_browser_rect_with_mode(app, preloading),
    ) {
        let _ = wv.set_bounds(rect);
    }
}

fn emit_browser_state(app: &AppHandle, open: bool, url: &str, title: &str) {
    emit_ipc(
        app,
        "browser.state",
        vec![json!({ "open": open, "url": url, "title": title })],
    );
}

fn close_embedded_browser(app: &AppHandle, state: &AppState) {
    state
        .embedded_browser_preloading
        .store(false, Ordering::SeqCst);
    if let Ok(mut guard) = state.embedded_browser_url.lock() {
        *guard = None;
    }
    // Park & reuse warm child WebView instead of destroying it (100x faster next launch, 0 media leak)
    if let Some(wv) = app.get_webview(EMBEDDED_BROWSER_LABEL) {
        let _ = wv.hide();
        if let Some(off_rect) = embedded_browser_rect_with_mode(app, true) {
            let _ = wv.set_bounds(off_rect);
        }
        if let Ok(blank) = tauri::Url::parse("about:blank") {
            let _ = wv.navigate(blank);
        }
    }
    emit_browser_state(app, false, "", "");
}

fn open_embedded_browser(
    app: &AppHandle,
    state: &AppState,
    raw_url: &str,
    title: Option<&str>,
    preload_offscreen: bool,
) {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return;
    }

    let url = match tauri::Url::parse(trimmed) {
        Ok(u) if u.scheme() == "http" || u.scheme() == "https" => u,
        _ => {
            let _ = cwu_platform::open_external_url(trimmed);
            return;
        }
    };

    let url_str = url.to_string();
    let initial_title = title
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("网页浏览")
        .to_string();

    // Keep neutral white canvas so legacy intranet pages without explicit body background remain legible.
    // Zero white flash on launch is ensured by off-screen preloading until PageLoadEvent::Finished + paint settle.
    let bg_color = tauri::webview::Color(255, 255, 255, 255);

    state
        .embedded_browser_preloading
        .store(preload_offscreen, Ordering::SeqCst);
    if let Ok(mut guard) = state.embedded_browser_url.lock() {
        *guard = Some(url_str.clone());
    }

    // Reuse warm child WebView in <2ms! Keep visible off-screen during preload so GPU rasterizes first frame!
    if let Some(existing) = app.get_webview(EMBEDDED_BROWSER_LABEL) {
        let _ = existing.set_background_color(Some(bg_color));
        if let Some(target_rect) = embedded_browser_rect_with_mode(app, preload_offscreen) {
            let _ = existing.set_bounds(target_rect);
        }
        let _ = existing.show();
        let _ = existing.navigate(url);
        if !preload_offscreen {
            let _ = existing.set_focus();
        }
        emit_browser_state(app, true, &url_str, &initial_title);
        return;
    }

    let (Some(main_win), Some(rect)) = (
        app.get_window("main"),
        embedded_browser_rect_with_mode(app, preload_offscreen),
    ) else {
        let _ = cwu_platform::open_external_url(&url_str);
        return;
    };

    let app_nav = app.clone();
    let app_title = app.clone();
    let app_load = app.clone();
    let url_title = url_str.clone();
    let builder = WebviewBuilder::new(EMBEDDED_BROWSER_LABEL, WebviewUrl::External(url))
        .background_color(bg_color)
        .background_throttling(tauri::utils::config::BackgroundThrottlingPolicy::Disabled)
        .focused(!preload_offscreen)
        .on_new_window(move |target_url, _features| {
            if target_url.scheme() == "http" || target_url.scheme() == "https" {
                if let Some(wv) = app_nav.get_webview(EMBEDDED_BROWSER_LABEL) {
                    let _ = wv.navigate(target_url);
                }
            } else {
                let _ = cwu_platform::open_external_url(target_url.as_str());
            }
            NewWindowResponse::Deny
        })
        .on_page_load(move |wv, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                let loaded_url = wv.url().map(|u| u.to_string()).unwrap_or_default();
                if loaded_url.is_empty() || loaded_url == "about:blank" {
                    return;
                }
                let app_emit = app_load.clone();
                std::thread::spawn(move || {
                    // Give the WebView compositor ~65ms after DOM load to commit its painted frame
                    std::thread::sleep(Duration::from_millis(65));
                    emit_ipc(
                        &app_emit,
                        "browser.loaded",
                        vec![json!({ "url": loaded_url })],
                    );
                });
            }
        })
        .on_document_title_changed(move |wv, new_title| {
            let t = new_title.trim();
            if t.is_empty() || t == "about:blank" {
                return;
            }
            let current_url = wv
                .url()
                .map(|u| u.to_string())
                .unwrap_or_else(|_| url_title.clone());
            if current_url == "about:blank" {
                return;
            }
            let is_open = app_title
                .try_state::<Arc<AppState>>()
                .and_then(|s| s.embedded_browser_url.lock().ok().map(|g| g.is_some()))
                .unwrap_or(false);
            if is_open {
                emit_browser_state(&app_title, true, &current_url, t);
            }
        });

    match main_win.add_child(builder, rect.position, rect.size) {
        Ok(_wv) => {
            emit_browser_state(app, true, &url_str, &initial_title);
        }
        Err(e) => {
            tracing::warn!("failed to attach embedded browser child webview: {e}");
            state
                .embedded_browser_preloading
                .store(false, Ordering::SeqCst);
            if let Ok(mut guard) = state.embedded_browser_url.lock() {
                *guard = None;
            }
            let _ = cwu_platform::open_external_url(&url_str);
        }
    }
}

#[tauri::command]
pub async fn ipc_send(
    app: AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    channel: String,
    args: Vec<Value>,
) -> Result<(), String> {
    let st = state.inner().clone();
    let arg0 = args.first().cloned().unwrap_or(Value::Null);

    match channel.as_str() {
        // ─── 登录与会话 ───────────────────────────────────────────
        "captcha.get" => {
            let campus = st.campus.lock().unwrap().clone();
            let res = campus.fetch_captcha().await;
            emit_ipc(&app, "captcha.get.reply", vec![json!(res)]);
        }
        "campus.login" => {
            let username = arg0.get("username").and_then(|v| v.as_str()).unwrap_or("");
            let password = arg0.get("password").and_then(|v| v.as_str()).unwrap_or("");
            let check_code = arg0.get("checkCode").and_then(|v| v.as_str()).unwrap_or("");
            let requested_logout = arg0.get("autoLogoutTime").and_then(|v| v.as_str());
            let default_logout = st
                .config
                .lock()
                .unwrap()
                .get()
                .effective_auto_logout_time();
            let logout_time = requested_logout.unwrap_or(&default_logout);
            let campus = st.campus.lock().unwrap().clone();
            let outcome = campus
                .login(username, password, check_code, Some(logout_time))
                .await;
            if outcome.success {
                if let Some(sid) = outcome.session_id.clone() {
                    if let Ok(mut cfg) = st.config.lock() {
                        let _ = cfg.update(|c| c.cookie = sid.clone());
                    }
                    st.cookie_valid.store(true, Ordering::SeqCst);
                    emit_ipc(&app, "cookie.set", vec![json!(sid)]);
                }
            }
            emit_ipc(
                &app,
                "campus.login.reply",
                vec![json!({
                    "success": outcome.success,
                    "message": outcome.message,
                    "error": outcome.error,
                    "needRefreshCaptcha": outcome.need_refresh_captcha,
                })],
            );
        }
        "cookie.get" => {
            let cookie = st.config.lock().unwrap().get().cookie.clone();
            if cookie.is_empty() {
                emit_ipc(&app, "cookie.get.reply", vec![Value::Null]);
            } else {
                emit_ipc(&app, "cookie.get.reply", vec![json!(cookie)]);
            }
        }
        "cookie.finish" => {
            st.cookie_valid.store(true, Ordering::SeqCst);
            let app_bg = app.clone();
            let st_bg = st.clone();
            tokio::spawn(async move {
                sync_articles(&app_bg, &st_bg, true).await;
            });
        }

        // ─── 通知与推送 ───────────────────────────────────────────
        "message.notice.ask" => {
            let list = st.notices.lock().unwrap().list_desc();
            emit_ipc(&app, "message.notice.ask.reply", vec![json!(list)]);
        }
        "message.noticeSocket.ask" => {
            let socket = if st.socket_connected.load(Ordering::SeqCst) {
                1
            } else {
                0
            };
            let cookie = if st.cookie_valid.load(Ordering::SeqCst) {
                1
            } else {
                0
            };
            emit_ipc(
                &app,
                "message.noticeSocket.ask.reply",
                vec![json!({ "socket": socket, "cookie": cookie })],
            );
        }
        "message.notice.read" => {
            let _ = st.notices.lock().unwrap().mark_read(&arg0);
            push_unread_count(&app, &st);
        }
        "message.notice.readAll" => {
            let list = {
                let mut notices = st.notices.lock().unwrap();
                let _ = notices.mark_all_read();
                notices.list_desc()
            };
            emit_ipc(&app, "message.notice.update", vec![json!(list)]);
            push_unread_count(&app, &st);
        }
        "message.unreadCount.ask" => {
            push_unread_count(&app, &st);
        }
        "message.notice.urlOpen" => {
            if let Some(url) = arg0.as_str() {
                let _ = cwu_platform::open_external_url(url);
            }
        }

        // ─── 课件下载与云上春晖 ───────────────────────────────────
        "course.download.mail.checkList" => {
            let (cookie, campus) = {
                let cfg = st.config.lock().unwrap();
                let c = st.campus.lock().unwrap().clone();
                (cfg.get().cookie.clone(), c)
            };
            match campus.fetch_mail_list(&cookie).await {
                Ok(data) => emit_ipc(
                    &app,
                    "course.download.mail.checkList.reply",
                    vec![json!({ "ok": true, "data": data })],
                ),
                Err(e) => emit_ipc(
                    &app,
                    "course.download.mail.checkList.reply",
                    vec![json!({ "ok": false, "error": e.to_string() })],
                ),
            }
        }
        "course.download.mail.checkDetail" => {
            let path = arg0.as_str().unwrap_or("");
            let (cookie, campus) = {
                let cfg = st.config.lock().unwrap();
                let c = st.campus.lock().unwrap().clone();
                (cfg.get().cookie.clone(), c)
            };
            match campus.fetch_mail_detail(&cookie, path).await {
                Ok(data) => emit_ipc(
                    &app,
                    "course.download.mail.checkDetail.reply",
                    vec![json!({ "ok": true, "data": data })],
                ),
                Err(e) => emit_ipc(
                    &app,
                    "course.download.mail.checkDetail.reply",
                    vec![json!({ "ok": false, "error": e.to_string() })],
                ),
            }
        }
        "course.download.mail.open" => {
            let saved = st.last_mail_saved_path.lock().unwrap().clone();
            if let Some(path) = saved {
                let _ = cwu_platform::show_item_in_folder(&path);
            }
        }
        "course.download.mail.cancel" => {
            if let Some(tok) = st.mail_cancel.lock().unwrap().take() {
                tok.cancel();
            }
        }
        "course.download.mail.start" => {
            let items = arg0.as_array().cloned().unwrap_or_default();
            let Some(save_dir) = resolve_save_dir(&app, &st).await else {
                for item in items {
                    let id = item.get("id").cloned().unwrap_or(json!(0));
                    emit_ipc(
                        &app,
                        "course.download.mail.done",
                        vec![id, json!("cancelled")],
                    );
                }
                return Ok(());
            };

            let cancel = CancellationToken::new();
            *st.mail_cancel.lock().unwrap() = Some(cancel.clone());
            let (api, cookie, login_base) = {
                let cfg = st.config.lock().unwrap();
                let api = st.api.lock().unwrap().clone();
                (
                    api,
                    cfg.get().cookie.clone(),
                    cfg.get().effective_login_base_url(),
                )
            };

            let app_bg = app.clone();
            let st_bg = st.clone();
            tokio::spawn(async move {
                for item in items {
                    let id = item.get("id").cloned().unwrap_or(json!(0));
                    let raw_url = item.get("url").and_then(|v| v.as_str()).unwrap_or("");
                    let url = if raw_url.starts_with("http://") || raw_url.starts_with("https://")
                    {
                        raw_url.to_string()
                    } else {
                        format!("{login_base}{raw_url}")
                    };
                    let app_p = app_bg.clone();
                    let id_p = id.clone();
                    let outcome = api
                        .download_file(
                            &url,
                            &save_dir,
                            "attachment.bin",
                            Some(&cookie),
                            None,
                            cancel.clone(),
                            move |DownloadProgress { total, received }| {
                                emit_ipc(
                                    &app_p,
                                    "course.download.mail.update",
                                    vec![
                                        id_p.clone(),
                                        json!("progressing"),
                                        json!({ "total": total, "receive": received }),
                                    ],
                                );
                            },
                        )
                        .await;
                    match outcome {
                        Ok(DownloadOutcome::Completed(p)) => {
                            *st_bg.last_mail_saved_path.lock().unwrap() = Some(p);
                            emit_ipc(
                                &app_bg,
                                "course.download.mail.done",
                                vec![id, json!("completed")],
                            );
                        }
                        Ok(DownloadOutcome::Cancelled) => {
                            emit_ipc(
                                &app_bg,
                                "course.download.mail.done",
                                vec![id, json!("cancelled")],
                            );
                        }
                        Ok(DownloadOutcome::WrongCode) | Err(_) => {
                            emit_ipc(
                                &app_bg,
                                "course.download.mail.done",
                                vec![id, json!("interrupted")],
                            );
                        }
                    }
                }
            });
        }
        "course.download.extract.cancel" => {
            if let Some(tok) = st.extract_cancel.lock().unwrap().take() {
                tok.cancel();
            }
        }
        "course.download.extract.start" => {
            let code = arg0
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| arg0.to_string().trim_matches('"').to_string());
            let Some(save_dir) = resolve_save_dir(&app, &st).await else {
                emit_ipc(&app, "course.download.extract.done", vec![json!("cancelled")]);
                return Ok(());
            };

            let cancel = CancellationToken::new();
            *st.extract_cancel.lock().unwrap() = Some(cancel.clone());
            let api = st.api.lock().unwrap().clone();
            let url = if code.starts_with("http://") || code.starts_with("https://") {
                code.clone()
            } else {
                format!("{}api/fileaccess/{code}", api.base_url())
            };

            let app_bg = app.clone();
            tokio::spawn(async move {
                let app_p = app_bg.clone();
                let outcome = api
                    .download_file(
                        &url,
                        &save_dir,
                        &format!("{code}.bin"),
                        None,
                        Some(&code),
                        cancel,
                        move |DownloadProgress { total, received }| {
                            emit_ipc(
                                &app_p,
                                "course.download.extract.update",
                                vec![
                                    json!("progressing"),
                                    json!({ "total": total, "receive": received }),
                                ],
                            );
                        },
                    )
                    .await;
                let status = match outcome {
                    Ok(DownloadOutcome::Completed(_)) => "completed",
                    Ok(DownloadOutcome::Cancelled) => "cancelled",
                    Ok(DownloadOutcome::WrongCode) => "wrongcode",
                    Err(_) => "interrupted",
                };
                emit_ipc(&app_bg, "course.download.extract.done", vec![json!(status)]);
            });
        }
        "cloud.files.selectDirectory" => {
            let app_clone = app.clone();
            let picked = tokio::task::spawn_blocking(move || {
                app_clone
                    .dialog()
                    .file()
                    .blocking_pick_folder()
                    .and_then(|fp| fp.into_path().ok())
            })
            .await
            .ok()
            .flatten();
            match picked {
                Some(p) => emit_ipc(
                    &app,
                    "cloud.files.selectDirectory.reply",
                    vec![json!({ "ok": true, "path": p.to_string_lossy() })],
                ),
                None => emit_ipc(
                    &app,
                    "cloud.files.selectDirectory.reply",
                    vec![json!({ "ok": false })],
                ),
            }
        }
        "cloud.files.testDirectory" => {
            let path = arg0.as_str().unwrap_or("");
            match test_directory(Path::new(path)) {
                Ok(()) => emit_ipc(
                    &app,
                    "cloud.files.testDirectory.reply",
                    vec![json!({ "ok": true })],
                ),
                Err(e) => emit_ipc(
                    &app,
                    "cloud.files.testDirectory.reply",
                    vec![json!({ "ok": false, "error": e.to_string() })],
                ),
            }
        }
        "cloud.files.list" => {
            let path = arg0.as_str().unwrap_or("");
            match list_directory(Path::new(path)).await {
                Ok(data) => emit_ipc(
                    &app,
                    "cloud.files.list.reply",
                    vec![json!({ "ok": true, "data": data })],
                ),
                Err(e) => emit_ipc(
                    &app,
                    "cloud.files.list.reply",
                    vec![json!({ "ok": false, "error": e.to_string() })],
                ),
            }
        }
        "cloud.files.openFile" => {
            let path = arg0.as_str().unwrap_or("");
            match cwu_platform::open_path(Path::new(path)) {
                Ok(()) => emit_ipc(
                    &app,
                    "cloud.files.openFile.reply",
                    vec![json!({ "ok": true })],
                ),
                Err(e) => emit_ipc(
                    &app,
                    "cloud.files.openFile.reply",
                    vec![json!({ "ok": false, "error": e.to_string() })],
                ),
            }
        }
        "cloud.files.openExplorer" => {
            if let Some(path) = arg0.as_str() {
                let _ = cwu_platform::open_path(Path::new(path));
            }
        }

        // ─── 设置与外观 ───────────────────────────────────────────
        "dark.toggle" => {
            let is_dark = arg0.as_bool().unwrap_or(false);
            st.dark_mode.store(is_dark, Ordering::SeqCst);
            tracing::debug!("dark.toggle: {is_dark}");
            #[cfg(any(target_os = "macos", target_os = "windows"))]
            if let Some(win) = app.get_webview_window("main") {
                let theme = if is_dark {
                    tauri::Theme::Dark
                } else {
                    tauri::Theme::Light
                };
                let _ = win.set_theme(Some(theme));
                #[cfg(target_os = "windows")]
                if cwu_platform::supports_native_glass() {
                    use tauri::window::{Effect, EffectsBuilder};
                    let mica = if is_dark {
                        Effect::MicaDark
                    } else {
                        Effect::MicaLight
                    };
                    let _ = win.set_effects(EffectsBuilder::new().effect(mica).build());
                }
            }
        }
        "preference.get" => {
            let cfg = st.config.lock().unwrap().get().clone();
            emit_ipc(&app, "preference.get.reply", vec![json!(cfg)]);
        }
        "preference.setAutoLaunch" => {
            let enabled = arg0.as_bool().unwrap_or(false);
            let _ = st.config.lock().unwrap().update(|c| c.auto_launch = enabled);
            let _ = cwu_platform::set_auto_launch(enabled);
        }
        "preference.setCloudLocalPath" => {
            let val = arg0.as_str().unwrap_or("").to_string();
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.cloud_local_path = val);
        }
        "preference.setCloudRootPath" => {
            let val = arg0.as_str().unwrap_or("").to_string();
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.cloud_root_path = val);
        }
        "preference.setShowHiddenItems" => {
            let enabled = arg0.as_bool().unwrap_or(false);
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.show_hidden_items = enabled);
        }
        "preference.setShowFileExtensions" => {
            let enabled = arg0.as_bool().unwrap_or(false);
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.show_file_extensions = enabled);
        }
        "preference.setFilterLostFound" => {
            let enabled = arg0.as_bool().unwrap_or(false);
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.filter_lost_found = enabled);
        }
        "preference.setNotifyWhenUpdate" => {
            let enabled = arg0.as_bool().unwrap_or(false);
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.notify_when_update = enabled);
        }
        "preference.setAutoChangeWallpaper" => {
            let enabled = arg0.as_bool().unwrap_or(false);
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.auto_change_wallpaper = enabled);
            if enabled {
                let app_bg = app.clone();
                let st_bg = st.clone();
                tokio::spawn(async move {
                    update_daily_wallpaper(&app_bg, &st_bg).await;
                });
            }
        }
        "preference.setAutoSavePath" => {
            let val = arg0.as_str().unwrap_or("desktop").to_string();
            let _ = st
                .config
                .lock()
                .unwrap()
                .update(|c| c.auto_save_path = val);
        }
        "preference.setCloudFolderSettings" => {
            if let Some(path) = arg0.get("path").and_then(|v| v.as_str()) {
                let setting = FolderSetting {
                    sort_field: arg0
                        .get("sortField")
                        .and_then(|v| v.as_str())
                        .unwrap_or("name")
                        .to_string(),
                    sort_direction: arg0
                        .get("sortDirection")
                        .and_then(|v| v.as_str())
                        .unwrap_or("asc")
                        .to_string(),
                    search_query: arg0
                        .get("searchQuery")
                        .and_then(|v| v.as_str())
                        .map(str::to_string),
                    view_mode: arg0
                        .get("viewMode")
                        .and_then(|v| v.as_str())
                        .unwrap_or("list")
                        .to_string(),
                    last_updated: chrono::Utc::now().timestamp_millis(),
                };
                let _ = st
                    .config
                    .lock()
                    .unwrap()
                    .set_folder_setting(path.to_string(), setting);
            }
        }
        "preference.getCloudFolderSettings" => {
            let reply = arg0
                .get("path")
                .and_then(|v| v.as_str())
                .and_then(|p| st.config.lock().unwrap().get_folder_setting(p).cloned())
                .map(|s| json!(s))
                .unwrap_or_else(|| json!({}));
            emit_ipc(&app, "preference.getCloudFolderSettings.reply", vec![reply]);
        }
        "preference.checkUpdate" => {
            let app_bg = app.clone();
            let st_bg = st.clone();
            tokio::spawn(async move {
                run_update_check(&app_bg, &st_bg, true).await;
            });
        }
        "preference.openDevTools" => {
            if let Some(win) = app.get_webview_window("main") {
                win.open_devtools();
            }
        }
        // ─── 窗口 ─────────────────────────────────────────────────
        "tray-menu-action" => match arg0.as_str().unwrap_or("") {
            "show" => show_main_window(&app),
            "hide" => hide_main_window(&app),
            "quit" => {
                st.is_quiting.store(true, Ordering::SeqCst);
                app.exit(0);
            }
            _ => {}
        },
        "window.minus" => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.minimize();
            }
        }
        "window.toggleMaximize" => {
            if let Some(win) = app.get_webview_window("main") {
                if win.is_maximized().unwrap_or(false) {
                    let _ = win.unmaximize();
                } else {
                    let _ = win.maximize();
                }
            }
        }
        "window.close" => {
            if st.is_quiting.load(Ordering::SeqCst) {
                app.exit(0);
            } else {
                hide_main_window(&app);
            }
        }
        "font.miss.reply" => {}

        // ─── 春晖任意门与学科工具 ─────────────────────────────────
        "anydoor.nav.get" => {
            let anydoor_base = st
                .config
                .lock()
                .unwrap()
                .get()
                .effective_anydoor_base_url();
            let app_bg = app.clone();
            tokio::spawn(async move {
                let (live, items) = fetch_live_anydoor_shortcuts(&anydoor_base).await;
                emit_ipc(
                    &app_bg,
                    "anydoor.nav.get.reply",
                    vec![json!({ "ok": true, "live": live, "items": items })],
                );
            });
        }
        "anydoor.subjects.get" => {
            let items = default_subject_tools();
            emit_ipc(
                &app,
                "anydoor.subjects.get.reply",
                vec![json!({ "ok": true, "items": items })],
            );
        }
        "anydoor.countdown.get" => {
            let anydoor_base = st
                .config
                .lock()
                .unwrap()
                .get()
                .effective_anydoor_base_url();
            let app_bg = app.clone();
            tokio::spawn(async move {
                let (live, data) = fetch_live_countdown(&anydoor_base).await;
                emit_ipc(
                    &app_bg,
                    "anydoor.countdown.get.reply",
                    vec![json!({ "ok": true, "live": live, "data": data })],
                );
            });
        }
        "webview.open" => {
            let (url, title, preload) = if let Some(s) = arg0.as_str() {
                (s, None, false)
            } else {
                (
                    arg0.get("url").and_then(|v| v.as_str()).unwrap_or(""),
                    arg0.get("title").and_then(|v| v.as_str()),
                    arg0.get("preload").and_then(|v| v.as_bool()).unwrap_or(false),
                )
            };
            open_embedded_browser(&app, &st, url, title, preload);
        }
        "browser.reveal" => {
            st.embedded_browser_preloading
                .store(false, Ordering::SeqCst);
            if let Some(wv) = app.get_webview(EMBEDDED_BROWSER_LABEL) {
                let _ = wv.show();
                sync_embedded_browser_bounds(&app);
                let _ = wv.set_focus();
            }
        }
        "browser.close" => {
            close_embedded_browser(&app, &st);
        }
        "browser.back" => {
            if let Some(wv) = app.get_webview(EMBEDDED_BROWSER_LABEL) {
                let _ = wv.eval("history.back()");
            }
        }
        "browser.reload" => {
            if let Some(wv) = app.get_webview(EMBEDDED_BROWSER_LABEL) {
                let _ = wv.reload();
            }
        }
        "browser.openExternal" => {
            let url = app
                .get_webview(EMBEDDED_BROWSER_LABEL)
                .and_then(|wv| wv.url().ok().map(|u| u.to_string()))
                .or_else(|| st.embedded_browser_url.lock().ok().and_then(|g| g.clone()));
            if let Some(u) = url {
                let _ = cwu_platform::open_external_url(&u);
            }
        }

        // ─── 更新弹窗确认 ─────────────────────────────────────────
        "update.confirm" => {
            if let Some(tx) = st.update_confirm_tx.lock().unwrap().take() {
                let _ = tx.send(true);
            }
        }
        "update.cancel" => {
            if let Some(tx) = st.update_confirm_tx.lock().unwrap().take() {
                let _ = tx.send(false);
            }
        }
        ch if ch.starts_with("update.confirm.") => {
            let key = ch.trim_start_matches("update.confirm.");
            if let Some(tx) = st.update_msg_tx.lock().unwrap().remove(key) {
                let _ = tx.send(());
            }
        }

        other => {
            tracing::debug!("unhandled IPC channel: {other} args={args:?}");
        }
    }

    Ok(())
}
