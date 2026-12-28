use cwu_core::{ApiClient, CampusClient, ConfigStore, NoticeStore, RandomToolInfo};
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
    pub proxy_base_url: String,
    pub login_base_url: String,
    pub data_dir: PathBuf,
    pub socket_connected: AtomicBool,
    pub cookie_valid: AtomicBool,
    pub article_fetching: AtomicBool,
    pub wallpaper_busy: AtomicBool,
    pub update_busy: AtomicBool,
    pub is_quiting: AtomicBool,
    pub last_mail_saved_path: Mutex<Option<PathBuf>>,
    pub mail_cancel: Mutex<Option<CancellationToken>>,
    pub extract_cancel: Mutex<Option<CancellationToken>>,
    pub random_install_info: Mutex<Option<RandomToolInfo>>,
    pub update_confirm_tx: Mutex<Option<oneshot::Sender<bool>>>,
    pub update_msg_tx: Mutex<HashMap<String, oneshot::Sender<()>>>,
}
