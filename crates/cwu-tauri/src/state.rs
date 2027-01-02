use cwu_core::{ApiClient, CampusClient, ConfigStore, NoticeStore};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

pub struct AppState {
    pub config: Mutex<ConfigStore>,
    pub notices: Mutex<NoticeStore>,
    pub campus: Mutex<CampusClient>,
    pub api: Mutex<ApiClient>,
    pub data_dir: PathBuf,
    pub socket_connected: AtomicBool,
    pub cookie_valid: AtomicBool,
    pub article_fetching: AtomicBool,
    pub wallpaper_busy: AtomicBool,
    pub update_busy: AtomicBool,
    pub is_quiting: AtomicBool,
    pub last_mail_saved_path: Mutex<Option<PathBuf>>,
    pub embedded_browser_url: Mutex<Option<String>>,
    pub embedded_browser_preloading: AtomicBool,
    pub dark_mode: AtomicBool,
    pub mail_cancel: Mutex<Option<CancellationToken>>,
    pub extract_cancel: Mutex<Option<CancellationToken>>,
    pub update_confirm_tx: Mutex<Option<oneshot::Sender<bool>>>,
    pub update_msg_tx: Mutex<HashMap<String, oneshot::Sender<()>>>,
}
