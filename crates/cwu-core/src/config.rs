use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

use crate::{
    DEFAULT_ANYDOOR_BASE_URL, DEFAULT_AUTO_LOGOUT_TIME, DEFAULT_ENDPOINT, DEFAULT_LOGIN_BASE_URL,
};

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FolderSetting {
    #[serde(default = "default_sort_field")]
    pub sort_field: String,
    #[serde(default = "default_sort_direction")]
    pub sort_direction: String,
    #[serde(default)]
    pub search_query: Option<String>,
    #[serde(default = "default_view_mode")]
    pub view_mode: String,
    #[serde(default)]
    pub last_updated: i64,
}

fn default_sort_field() -> String {
    "name".to_string()
}

fn default_sort_direction() -> String {
    "asc".to_string()
}

fn default_view_mode() -> String {
    "list".to_string()
}

fn default_true() -> bool {
    true
}

fn default_auto_save_path() -> String {
    "desktop".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default = "default_true")]
    pub auto_change_wallpaper: bool,
    #[serde(default)]
    pub cookie: String,
    #[serde(default = "default_auto_save_path")]
    pub auto_save_path: String,
    #[serde(default)]
    pub cloud_local_path: String,
    #[serde(default)]
    pub cloud_root_path: String,
    #[serde(default)]
    pub show_hidden_items: bool,
    #[serde(default)]
    pub show_file_extensions: bool,
    #[serde(default)]
    pub filter_lost_found: bool,
    #[serde(default = "default_true")]
    pub notify_when_update: bool,
    #[serde(default)]
    pub auto_launch: bool,
    #[serde(default)]
    pub cloud_folder_settings: HashMap<String, FolderSetting>,

    // Optional overrides for self-hosted backend / login duration
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_endpoint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anydoor_base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_logout_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_public_key_pem: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_change_wallpaper: true,
            cookie: String::new(),
            auto_save_path: "desktop".to_string(),
            cloud_local_path: String::new(),
            cloud_root_path: String::new(),
            show_hidden_items: false,
            show_file_extensions: false,
            filter_lost_found: false,
            notify_when_update: true,
            auto_launch: false,
            cloud_folder_settings: HashMap::new(),
            api_endpoint: None,
            login_base_url: None,
            anydoor_base_url: None,
            auto_logout_time: None,
            update_url: None,
            update_public_key_pem: None,
        }
    }
}

impl AppConfig {
    pub fn effective_endpoint(&self) -> String {
        let raw = self
            .api_endpoint
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(DEFAULT_ENDPOINT)
            .trim();
        let stripped = raw
            .strip_prefix("http://")
            .or_else(|| raw.strip_prefix("https://"))
            .unwrap_or(raw);
        if stripped.ends_with('/') {
            stripped.to_string()
        } else {
            format!("{stripped}/")
        }
    }

    pub fn effective_api_url(&self) -> String {
        if let Some(raw) = self.api_endpoint.as_deref().filter(|s| !s.trim().is_empty()) {
            let t = raw.trim();
            if t.starts_with("http://") || t.starts_with("https://") {
                return if t.ends_with('/') {
                    t.to_string()
                } else {
                    format!("{t}/")
                };
            }
        }
        format!("http://{}", self.effective_endpoint())
    }

    pub fn effective_ws_url(&self) -> String {
        let api = self.effective_api_url();
        let ws = if let Some(rest) = api.strip_prefix("https://") {
            format!("wss://{rest}")
        } else if let Some(rest) = api.strip_prefix("http://") {
            format!("ws://{rest}")
        } else {
            format!("ws://{api}")
        };
        format!("{ws}ws")
    }

    pub fn effective_login_base_url(&self) -> String {
        self.login_base_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(DEFAULT_LOGIN_BASE_URL)
            .trim_end_matches('/')
            .to_string()
    }

    pub fn effective_anydoor_base_url(&self) -> String {
        self.anydoor_base_url
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(DEFAULT_ANYDOOR_BASE_URL)
            .trim_end_matches('/')
            .to_string()
    }

    pub fn effective_auto_logout_time(&self) -> String {
        self.auto_logout_time
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(DEFAULT_AUTO_LOGOUT_TIME)
            .trim()
            .to_string()
    }
}

#[derive(Debug, Clone)]
pub struct ConfigStore {
    path: PathBuf,
    config: AppConfig,
}

impl ConfigStore {
    pub fn load_or_default(data_dir: &Path) -> Result<Self, ConfigError> {
        fs::create_dir_all(data_dir)?;
        let path = data_dir.join("preference.json");
        let config = if path.exists() {
            let text = fs::read_to_string(&path)?;
            match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(val) => {
                    let target = val
                        .get("config")
                        .filter(|c| c.is_object())
                        .cloned()
                        .unwrap_or(val);
                    serde_json::from_value::<AppConfig>(target).unwrap_or_default()
                }
                Err(_) => AppConfig::default(),
            }
        } else {
            let cfg = AppConfig::default();
            atomic_write_json(&path, &cfg)?;
            cfg
        };
        Ok(Self { path, config })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn get(&self) -> &AppConfig {
        &self.config
    }

    pub fn get_mut(&mut self) -> &mut AppConfig {
        &mut self.config
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        atomic_write_json(&self.path, &self.config)
    }

    pub fn update<F>(&mut self, f: F) -> Result<(), ConfigError>
    where
        F: FnOnce(&mut AppConfig),
    {
        f(&mut self.config);
        self.save()
    }

    pub fn get_folder_setting(&self, folder_path: &str) -> Option<&FolderSetting> {
        self.config.cloud_folder_settings.get(folder_path)
    }

    pub fn set_folder_setting(
        &mut self,
        folder_path: String,
        setting: FolderSetting,
    ) -> Result<(), ConfigError> {
        self.config
            .cloud_folder_settings
            .insert(folder_path, setting);
        self.save()
    }
}

pub(crate) fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_name = format!(
        ".{}.tmp",
        path.file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("data.json")
    );
    let tmp_path = path.with_file_name(tmp_name);
    let data = serde_json::to_vec_pretty(value)?;
    fs::write(&tmp_path, data)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_matches_legacy_schema() {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::load_or_default(dir.path()).unwrap();
        let cfg = store.get();
        assert!(cfg.auto_change_wallpaper);
        assert_eq!(cfg.cookie, "");
        assert_eq!(cfg.auto_save_path, "desktop");
        assert!(cfg.notify_when_update);
        assert!(!cfg.auto_launch);
        assert!(!cfg.show_hidden_items);
        assert!(!cfg.show_file_extensions);
        assert!(!cfg.filter_lost_found);
        assert_eq!(cfg.effective_endpoint(), "10.181.201.165:1908/");
        assert_eq!(cfg.effective_ws_url(), "ws://10.181.201.165:1908/ws");
        assert_eq!(cfg.effective_login_base_url(), "http://10.181.200.3");
        assert_eq!(cfg.effective_auto_logout_time(), "14d");

        let raw = fs::read_to_string(store.path()).unwrap();
        let v: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert!(v.get("autoChangeWallpaper").is_some());
        assert!(v.get("autoSavePath").is_some());
        assert!(v.get("cloudFolderSettings").is_some());
        // Optional overrides omitted when unset
        assert!(v.get("apiEndpoint").is_none());
    }

    #[test]
    fn loads_legacy_lowdb_wrapper_and_persists_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let pref_path = dir.path().join("preference.json");
        fs::write(
            &pref_path,
            r#"{"config":{"cookie":"abc123","autoSavePath":"downloads","filterLostFound":true}}"#,
        )
        .unwrap();

        let mut store = ConfigStore::load_or_default(dir.path()).unwrap();
        assert_eq!(store.get().cookie, "abc123");
        assert_eq!(store.get().auto_save_path, "downloads");
        assert!(store.get().filter_lost_found);

        store
            .set_folder_setting(
                "C:\\Class".to_string(),
                FolderSetting {
                    sort_field: "mtime".to_string(),
                    sort_direction: "desc".to_string(),
                    search_query: None,
                    view_mode: "grid".to_string(),
                    last_updated: 123456,
                },
            )
            .unwrap();

        let reloaded = ConfigStore::load_or_default(dir.path()).unwrap();
        assert_eq!(
            reloaded.get_folder_setting("C:\\Class").unwrap().view_mode,
            "grid"
        );
    }
}
