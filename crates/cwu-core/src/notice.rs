use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::api::ArticleItem;
use crate::config::{atomic_write_json, ConfigError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NoticeItem {
    pub id: serde_json::Value,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub time: serde_json::Value,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub is_read: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoticeDb {
    #[serde(default = "default_db_version")]
    pub db_version: u32,
    #[serde(default = "default_last_update_time")]
    pub last_update_time: serde_json::Value,
    #[serde(default)]
    pub notice: Vec<NoticeItem>,
}

fn default_db_version() -> u32 {
    1
}

fn default_last_update_time() -> serde_json::Value {
    serde_json::json!(1)
}

impl Default for NoticeDb {
    fn default() -> Self {
        Self {
            db_version: 1,
            last_update_time: serde_json::json!(1),
            notice: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NoticeStore {
    path: PathBuf,
    db: NoticeDb,
}

fn id_eq(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    if a == b {
        return true;
    }
    a.to_string().trim_matches('"') == b.to_string().trim_matches('"')
}

fn time_sort_key(v: &serde_json::Value) -> (i64, String) {
    if let Some(n) = v.as_i64() {
        return (n, n.to_string());
    }
    if let Some(f) = v.as_f64() {
        return (f as i64, format!("{f}"));
    }
    if let Some(s) = v.as_str() {
        if let Ok(n) = s.parse::<i64>() {
            return (n, s.to_string());
        }
        return (0, s.to_string());
    }
    (0, v.to_string())
}

impl NoticeStore {
    pub fn load_or_default(data_dir: &Path) -> Result<Self, ConfigError> {
        fs::create_dir_all(data_dir)?;
        let path = data_dir.join("message.json");
        let db = if path.exists() {
            let text = fs::read_to_string(&path)?;
            serde_json::from_str::<NoticeDb>(&text).unwrap_or_default()
        } else {
            let db = NoticeDb::default();
            atomic_write_json(&path, &db)?;
            db
        };
        Ok(Self { path, db })
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        atomic_write_json(&self.path, &self.db)
    }

    /// Upsert articles from `/api/article`. Returns `true` if any notice was added or modified.
    /// Matches legacy v2.13.1 behavior: when total notices exceed 25, keep top 20 sorted by time desc.
    pub fn upsert_articles(&mut self, articles: &[ArticleItem]) -> Result<bool, ConfigError> {
        let mut updated = false;
        for art in articles {
            if let Some(existing) = self.db.notice.iter_mut().find(|n| id_eq(&n.id, &art.id)) {
                if existing.time != art.time {
                    existing.author = art.author.clone();
                    existing.title = art.title.clone();
                    existing.time = art.time.clone();
                    existing.content = art.digest.clone();
                    existing.is_read = false;
                    updated = true;
                }
            } else {
                self.db.notice.push(NoticeItem {
                    id: art.id.clone(),
                    author: art.author.clone(),
                    title: art.title.clone(),
                    time: art.time.clone(),
                    content: art.digest.clone(),
                    is_read: false,
                });
                updated = true;
            }
        }

        if updated {
            if let Some(first) = articles.first() {
                if !first.time.is_null() {
                    self.db.last_update_time = first.time.clone();
                }
            }
            if self.db.notice.len() > 25 {
                let mut sorted = self.db.notice.clone();
                sorted.sort_by(|a, b| time_sort_key(&b.time).cmp(&time_sort_key(&a.time)));
                sorted.truncate(20);
                self.db.notice = sorted;
            }
            self.save()?;
        }

        Ok(updated)
    }

    pub fn list_desc(&self) -> Vec<NoticeItem> {
        let mut items = self.db.notice.clone();
        items.sort_by(|a, b| time_sort_key(&b.time).cmp(&time_sort_key(&a.time)));
        items
    }

    pub fn mark_read(&mut self, id: &serde_json::Value) -> Result<bool, ConfigError> {
        let mut changed = false;
        for item in &mut self.db.notice {
            if id_eq(&item.id, id) && !item.is_read {
                item.is_read = true;
                changed = true;
            }
        }
        if changed {
            self.save()?;
        }
        Ok(changed)
    }

    pub fn mark_all_read(&mut self) -> Result<bool, ConfigError> {
        let mut changed = false;
        for item in &mut self.db.notice {
            if !item.is_read {
                item.is_read = true;
                changed = true;
            }
        }
        if changed {
            self.save()?;
        }
        Ok(changed)
    }

    pub fn unread_count(&self) -> usize {
        self.db.notice.iter().filter(|n| !n.is_read).count()
    }

    pub fn latest_unread(&self) -> Option<NoticeItem> {
        self.list_desc().into_iter().find(|n| !n.is_read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_article(id: i64, time: i64, title: &str) -> ArticleItem {
        ArticleItem {
            id: serde_json::json!(id),
            author: "教务处".to_string(),
            title: title.to_string(),
            time: serde_json::json!(time),
            digest: format!("摘要 {id}"),
        }
    }

    #[test]
    fn upsert_dedup_read_and_truncate_25_to_20() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = NoticeStore::load_or_default(dir.path()).unwrap();

        let batch: Vec<_> = (1..=26).map(|i| mk_article(i, 1000 + i, &format!("T{i}"))).collect();
        let changed = store.upsert_articles(&batch).unwrap();
        assert!(changed);
        // Truncated from 26 -> top 20 newest
        assert_eq!(store.list_desc().len(), 20);
        assert_eq!(store.list_desc()[0].id, serde_json::json!(26));
        assert_eq!(store.unread_count(), 20);

        // Same articles/times -> no change
        let same = vec![mk_article(26, 1026, "T26")];
        assert!(!store.upsert_articles(&same).unwrap());

        // Mark one read (supports numeric or string id matching)
        assert!(store.mark_read(&serde_json::json!("26")).unwrap());
        assert_eq!(store.unread_count(), 19);

        // Updated timestamp resets isRead to false
        let updated = vec![mk_article(26, 2000, "T26-new")];
        assert!(store.upsert_articles(&updated).unwrap());
        assert_eq!(store.unread_count(), 20);
        assert_eq!(store.list_desc()[0].title, "T26-new");

        assert!(store.mark_all_read().unwrap());
        assert_eq!(store.unread_count(), 0);
    }
}
