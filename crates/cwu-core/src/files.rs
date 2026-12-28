use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FileError {
    #[error("目录不存在或无法访问: {0}")]
    Io(#[from] std::io::Error),
    #[error("获取文件列表超时")]
    Timeout,
    #[error("任务异常: {0}")]
    Join(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CloudFileEntry {
    pub name: String,
    pub path: String,
    pub is_directory: bool,
    pub size: u64,
    pub mtime: f64,
}

fn system_time_to_ms(t: SystemTime) -> f64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64() * 1000.0)
        .unwrap_or(0.0)
}

pub fn test_directory(path: &Path) -> Result<(), FileError> {
    std::fs::read_dir(path)?;
    Ok(())
}

pub async fn list_directory(path: &Path) -> Result<Vec<CloudFileEntry>, FileError> {
    let owned = path.to_path_buf();
    let fut = tokio::task::spawn_blocking(move || -> Result<Vec<CloudFileEntry>, std::io::Error> {
        let rd = std::fs::read_dir(&owned)?;
        let mut entries = Vec::new();
        for item in rd {
            let entry = match item {
                Ok(e) => e,
                Err(_) => continue,
            };
            let full_path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let (is_dir, size, mtime) = match entry.metadata() {
                Ok(meta) => (
                    meta.is_dir(),
                    meta.len(),
                    meta.modified()
                        .map(system_time_to_ms)
                        .unwrap_or_else(|_| system_time_to_ms(SystemTime::now())),
                ),
                Err(_) => (
                    entry.file_type().map(|t| t.is_dir()).unwrap_or(false),
                    0,
                    system_time_to_ms(SystemTime::now()),
                ),
            };
            entries.push(CloudFileEntry {
                name,
                path: full_path.to_string_lossy().to_string(),
                is_directory: is_dir,
                size,
                mtime,
            });
        }
        entries.sort_by(|a, b| match (a.is_directory, b.is_directory) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        });
        Ok(entries)
    });

    match tokio::time::timeout(Duration::from_secs(10), fut).await {
        Ok(Ok(Ok(list))) => Ok(list),
        Ok(Ok(Err(e))) => Err(FileError::Io(e)),
        Ok(Err(e)) => Err(FileError::Join(e.to_string())),
        Err(_) => Err(FileError::Timeout),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn lists_dirs_first_and_sorted() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("z_folder")).unwrap();
        std::fs::create_dir(dir.path().join("a_folder")).unwrap();
        std::fs::write(dir.path().join("b_file.txt"), b"hello").unwrap();
        std::fs::write(dir.path().join("a_file.txt"), b"hi").unwrap();

        assert!(test_directory(dir.path()).is_ok());
        let list = list_directory(dir.path()).await.unwrap();
        let names: Vec<_> = list.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["a_folder", "z_folder", "a_file.txt", "b_file.txt"]);
        assert!(list[0].is_directory);
        assert!(!list[2].is_directory);
        assert_eq!(list[3].size, 5);
    }
}
