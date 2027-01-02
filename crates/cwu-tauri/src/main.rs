#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ipc;
mod state;

use cwu_core::{
    start_anydoor_proxy, start_api_proxy, ApiClient, CampusClient, ConfigStore, NeffosClient,
    NeffosConfig, NoticeStore, WsEvent,
};
use ipc::{
    bootstrap_script, emit_ipc, hide_main_window, run_update_check, show_main_window,
    sync_articles, toggle_main_window, update_daily_wallpaper,
};
use serde_json::json;
use state::AppState;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, RunEvent, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tokio_util::sync::CancellationToken;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let is_auto_launch = std::env::args().any(|a| a == "--autoLaunch");

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to create tokio runtime");

    let data_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("cwu");
    let config_store = ConfigStore::load_or_default(&data_dir).expect("failed to load preference");
    let notice_store = NoticeStore::load_or_default(&data_dir).expect("failed to load notices");

    let api_url = config_store.get().effective_api_url();
    let ws_url = config_store.get().effective_ws_url();
    let login_base_url = config_store.get().effective_login_base_url();
    let anydoor_base_url = config_store.get().effective_anydoor_base_url();
    let auto_wallpaper = config_store.get().auto_change_wallpaper;

    let cache_dir = data_dir.join("anydoor_cache");
    let (proxy, anydoor_proxy) = rt
        .block_on(async {
            tokio::try_join!(
                start_api_proxy(&api_url),
                start_anydoor_proxy(&anydoor_base_url, Some(cache_dir)),
            )
        })
        .expect("failed to start local reverse proxies");
    let proxy_base_url = proxy.base_url.clone();
    let anydoor_proxy_url = anydoor_proxy.base_url.clone();
    tracing::info!("local API proxy listening at {proxy_base_url} -> {api_url}");
    tracing::info!("local AnyDoor proxy listening at {anydoor_proxy_url} -> {anydoor_base_url}");

    let app_state = Arc::new(AppState {
        config: Mutex::new(config_store),
        notices: Mutex::new(notice_store),
        campus: Mutex::new(CampusClient::new(&login_base_url)),
        api: Mutex::new(ApiClient::new(&api_url)),
        data_dir,
        socket_connected: AtomicBool::new(false),
        cookie_valid: AtomicBool::new(false),
        article_fetching: AtomicBool::new(false),
        wallpaper_busy: AtomicBool::new(false),
        update_busy: AtomicBool::new(false),
        is_quiting: AtomicBool::new(false),
        last_mail_saved_path: Mutex::new(None),
        embedded_browser_url: Mutex::new(None),
        embedded_browser_preloading: AtomicBool::new(false),
        dark_mode: AtomicBool::new(false),
        mail_cancel: Mutex::new(None),
        extract_cancel: Mutex::new(None),
        update_confirm_tx: Mutex::new(None),
        update_msg_tx: Mutex::new(HashMap::new()),
    });

    let rt_handle = rt.handle().clone();
    let state_for_setup = app_state.clone();
    let state_for_events = app_state.clone();
    let ws_cancel = CancellationToken::new();
    let ws_cancel_setup = ws_cancel.clone();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![ipc::ipc_send])
        .on_window_event(move |window, event| {
            if window.label() == "main" {
                match event {
                    WindowEvent::CloseRequested { api, .. } => {
                        if !state_for_events.is_quiting.load(Ordering::SeqCst) {
                            api.prevent_close();
                            hide_main_window(window.app_handle());
                        }
                    }
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                        ipc::sync_embedded_browser_bounds(window.app_handle());
                    }
                    _ => {}
                }
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();

            // Comfortable default window size; freely resizable on all platforms
            let (win_w, win_h) = match app.primary_monitor().ok().flatten() {
                Some(m) => {
                    let wa = m.work_area().size;
                    let scale = m.scale_factor();
                    let wa_w = (wa.width as f64 / scale).floor();
                    let wa_h = (wa.height as f64 / scale).floor();
                    (
                        (wa_w * 0.86).floor().clamp(960.0, 1280.0),
                        (wa_h * 0.86).floor().clamp(640.0, 820.0),
                    )
                }
                None => (1160.0, 740.0),
            };

            let init_js = bootstrap_script(
                &proxy_base_url,
                &login_base_url,
                &anydoor_proxy_url,
                &anydoor_base_url,
            );
            let mut builder = WebviewWindowBuilder::new(
                app,
                "main",
                WebviewUrl::App(PathBuf::from("index.html")),
            )
            .title("春戊客户端")
            .inner_size(win_w, win_h)
            .min_inner_size(820.0, 540.0)
            .resizable(true)
            .center()
            .visible(false)
            .initialization_script(&init_js);

            #[cfg(target_os = "macos")]
            {
                // Note: Tauri v2 `unstable` feature (needed for child WebViews) ignores
                // `traffic_light_position` (#14072), keeping macOS traffic lights at their
                // native center_y ≈ 13.5px; our CSS `--cwu-bar-h: 30px` aligns to that center.
                builder = builder
                    .decorations(true)
                    .title_bar_style(tauri::TitleBarStyle::Overlay)
                    .hidden_title(true)
                    .shadow(true);
            }
            #[cfg(target_os = "windows")]
            {
                if cwu_platform::supports_native_glass() {
                    use tauri::window::{Effect, EffectsBuilder};
                    builder = builder
                        .transparent(true)
                        .no_redirection_bitmap(true)
                        .decorations(false)
                        .shadow(true)
                        .effects(EffectsBuilder::new().effect(Effect::Mica).build());
                } else {
                    builder = builder.decorations(false).shadow(true);
                }
            }
            #[cfg(not(any(target_os = "macos", target_os = "windows")))]
            {
                builder = builder.decorations(false);
            }

            let main_win = builder.build()?;
            if !is_auto_launch {
                #[cfg(not(target_os = "macos"))]
                let _ = main_win.set_skip_taskbar(false);
                let _ = main_win.show();
                let _ = main_win.set_focus();
            }

            // Build system tray matching legacy v2.13.1 menu
            let show_item = MenuItem::with_id(app, "show", "显示", true, None::<&str>)?;
            let hide_item = MenuItem::with_id(app, "hide", "隐藏", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &hide_item, &sep, &quit_item])?;

            let st_tray = state_for_setup.clone();
            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("春戊客户端")
                .on_menu_event(move |app, ev| match ev.id.as_ref() {
                    "show" => show_main_window(app),
                    "hide" => hide_main_window(app),
                    "quit" => {
                        st_tray.is_quiting.store(true, Ordering::SeqCst);
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, ev| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = ev
                    {
                        toggle_main_window(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _tray = tray_builder.build(app)?;

            // Background task 1: Startup session validation + cookie.set / cookie.require
            {
                let app_bg = handle.clone();
                let st_bg = state_for_setup.clone();
                let rt_req = rt_handle.clone();
                rt_handle.spawn(async move {
                    let (cookie, api) = {
                        let cfg = st_bg.config.lock().unwrap();
                        let api = st_bg.api.lock().unwrap().clone();
                        (cfg.get().cookie.clone(), api)
                    };

                    let valid = if cookie.is_empty() {
                        false
                    } else {
                        match api.check_session(&cookie).await {
                            Ok(info) => info.is_valid,
                            Err(_) => true, // match v2.13.1 network-unreachable grace
                        }
                    };

                    if valid {
                        st_bg.cookie_valid.store(true, Ordering::SeqCst);
                    } else {
                        let app_req = app_bg.clone();
                        rt_req.spawn(async move {
                            tokio::time::sleep(Duration::from_secs(4)).await;
                            emit_ipc(&app_req, "cookie.require", vec![]);
                        });
                    }

                    tokio::time::sleep(Duration::from_secs(2)).await;
                    emit_ipc(&app_bg, "cookie.set", vec![json!(cookie)]);
                    if valid {
                        sync_articles(&app_bg, &st_bg, false).await;
                    }
                });
            }

            // Background task 2: Neffos WebSocket push (namespace: dalaba)
            {
                let app_ws = handle.clone();
                let st_ws = state_for_setup.clone();
                let ws_cfg = NeffosConfig::for_dalaba(ws_url);
                let rt_ws = rt_handle.clone();
                rt_handle.spawn(async move {
                    NeffosClient::run(ws_cfg, ws_cancel_setup, move |ev| match ev {
                        WsEvent::Connected => {
                            st_ws.socket_connected.store(true, Ordering::SeqCst);
                            let cookie = if st_ws.cookie_valid.load(Ordering::SeqCst) {
                                1
                            } else {
                                0
                            };
                            emit_ipc(
                                &app_ws,
                                "message.noticeSocket.ask.reply",
                                vec![json!({ "socket": 1, "cookie": cookie })],
                            );
                            let a = app_ws.clone();
                            let s = st_ws.clone();
                            rt_ws.spawn(async move {
                                sync_articles(&a, &s, true).await;
                            });
                        }
                        WsEvent::Disconnected => {
                            st_ws.socket_connected.store(false, Ordering::SeqCst);
                            let cookie = if st_ws.cookie_valid.load(Ordering::SeqCst) {
                                1
                            } else {
                                0
                            };
                            emit_ipc(
                                &app_ws,
                                "message.noticeSocket.ask.reply",
                                vec![json!({ "socket": 0, "cookie": cookie })],
                            );
                        }
                        WsEvent::Update => {
                            let a = app_ws.clone();
                            let s = st_ws.clone();
                            rt_ws.spawn(async move {
                                sync_articles(&a, &s, true).await;
                            });
                        }
                    })
                    .await;
                });
            }

            // Background task 3: Auto-update check (2s after launch, then hourly)
            {
                let app_u = handle.clone();
                let st_u = state_for_setup.clone();
                rt_handle.spawn(async move {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    run_update_check(&app_u, &st_u, false).await;
                    let mut interval = tokio::time::interval(Duration::from_secs(3600));
                    interval.tick().await;
                    loop {
                        interval.tick().await;
                        run_update_check(&app_u, &st_u, false).await;
                    }
                });
            }

            // Background task 4: Daily wallpaper
            if auto_wallpaper {
                let app_w = handle.clone();
                let st_w = state_for_setup.clone();
                rt_handle.spawn(async move {
                    update_daily_wallpaper(&app_w, &st_w).await;
                });
            }

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building cwu-tauri application");

    let mut proxy_opt = Some(proxy);
    let mut anydoor_proxy_opt = Some(anydoor_proxy);
    app.run(move |_app_handle, event| match event {
        #[cfg(target_os = "macos")]
        RunEvent::Reopen {
            has_visible_windows,
            ..
        } => {
            if !has_visible_windows {
                show_main_window(_app_handle);
            }
        }
        RunEvent::Exit => {
            ws_cancel.cancel();
            if let Some(p) = proxy_opt.take() {
                p.shutdown();
            }
            if let Some(ap) = anydoor_proxy_opt.take() {
                ap.shutdown();
            }
        }
        _ => {}
    });

    drop(rt);
}
