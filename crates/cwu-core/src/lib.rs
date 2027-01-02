pub mod anydoor;
pub mod anydoor_proxy;
pub mod api;
pub mod campus;
pub mod config;
pub mod files;
pub mod notice;
pub mod proxy;
pub mod updater;
pub mod ws;

/// Base semver version (kept in sync with Cargo.toml).
pub const APP_VERSION: &str = "3.0.0-beta.5";

/// Returns the version string to display in UI (CI sets `CWU_DISPLAY_VERSION` from the git tag).
pub fn display_version() -> &'static str {
    match option_env!("CWU_DISPLAY_VERSION") {
        Some(v) if !v.is_empty() => v,
        _ => APP_VERSION,
    }
}
pub const DEFAULT_ENDPOINT: &str = "10.181.201.165:1908/";
pub const DEFAULT_API_URL: &str = "http://10.181.201.165:1908/";
pub const DEFAULT_LOGIN_BASE_URL: &str = "http://10.181.200.3";
pub const DEFAULT_ANYDOOR_BASE_URL: &str = "http://10.181.201.182:3008";
pub const DEFAULT_AUTO_LOGOUT_TIME: &str = "14d";

pub use anydoor::{
    default_anydoor_shortcuts, default_countdown, default_subject_tools,
    fetch_live_anydoor_shortcuts, fetch_live_countdown, map_anydoor_icon, resolve_anydoor_url,
    AnydoorNavReply, AnydoorShortcut, CountdownInfo, SubjectTool,
};
pub use anydoor_proxy::start_anydoor_proxy;
pub use api::{ApiClient, ArticleItem, SessionInfo, UpdateManifest};
pub use campus::{CampusClient, CaptchaResponse, LoginOutcome, MailAttachment, MailItem};
pub use config::{AppConfig, ConfigStore, FolderSetting};
pub use files::{list_directory, test_directory, CloudFileEntry};
pub use notice::{NoticeDb, NoticeItem, NoticeStore};
pub use proxy::{start_api_proxy, ApiProxyHandle};
pub use updater::{
    decrypt_update_info, is_newer_version, rsa_public_decrypt_pkcs1, verify_sha256,
    verify_sha3_512, UpdateInfo, UpdateVersion, DEFAULT_UPDATE_PUBLIC_KEY_PEM,
};
pub use ws::{
    decode_frame, encode_frame, NeffosClient, NeffosConfig, NeffosFrame, WsEvent,
};
