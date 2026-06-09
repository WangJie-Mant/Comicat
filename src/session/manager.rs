use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

// ── UserConfig ───────────────────────────────────────────

/// Per-user configuration stored as `data/user_configs/config_<qq_number>.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    /// QQ number — used as the filename key.
    pub qq_number: i64,

    /// JM comic username.
    pub jm_username: String,

    /// JM comic password.
    pub jm_password: String,

    /// Whether the user has successfully logged in.
    pub login_state: bool,
}

impl UserConfig {
    pub fn new(qq_number: i64) -> Self {
        Self {
            qq_number,
            jm_username: String::new(),
            jm_password: String::new(),
            login_state: false,
        }
    }
}

// ── UserManager ──────────────────────────────────────────

/// Thread-safe user session manager with in-memory cache.
///
/// - Loads configs on demand via `tokio::fs` (non-blocking I/O).
/// - Caches active users in `RwLock<HashMap>` to avoid disk reads.
/// - Saves automatically to disk.
pub struct UserManager {
    data_dir: PathBuf,
    cache: RwLock<HashMap<i64, Arc<UserConfig>>>,
}

impl UserManager {
    /// Create a new UserManager rooted at `data_dir`.
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            data_dir,
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Path to the config file for a specific QQ number.
    fn config_path(&self, qq_number: i64) -> PathBuf {
        self.data_dir
            .join(format!("config_{}.json", qq_number))
    }

    /// Load user config (cache-first, then disk).
    ///
    /// Returns a default config if no saved config exists.
    pub async fn get(&self, qq_number: i64) -> Result<Arc<UserConfig>> {
        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(config) = cache.get(&qq_number) {
                return Ok(config.clone());
            }
        }

        // Load from disk
        let path = self.config_path(qq_number);
        let config = if path.exists() {
            let content = tokio::fs::read_to_string(&path)
                .await
                .context(format!("读取用户配置文件失败: {}", path.display()))?;

            let config: UserConfig = serde_json::from_str(&content)
                .context(format!("解析用户配置文件失败: {}", path.display()))?;

            Arc::new(config)
        } else {
            Arc::new(UserConfig::new(qq_number))
        };

        // Populate cache
        {
            let mut cache = self.cache.write().await;
            cache.insert(qq_number, config.clone());
        }

        Ok(config)
    }

    /// Save user config to disk and update cache.
    pub async fn save(&self, config: UserConfig) -> Result<()> {
        // Ensure data directory exists
        tokio::fs::create_dir_all(&self.data_dir)
            .await
            .context(format!("创建数据目录失败: {}", self.data_dir.display()))?;

        let path = self.config_path(config.qq_number);

        let content = serde_json::to_string_pretty(&config)
            .context("序列化用户配置失败")?;

        tokio::fs::write(&path, &content)
            .await
            .context(format!("写入用户配置文件失败: {}", path.display()))?;

        tracing::debug!(
            qq = config.qq_number,
            "用户配置已保存: {}",
            path.display()
        );

        // Update cache
        {
            let mut cache = self.cache.write().await;
            cache.insert(config.qq_number, Arc::new(config));
        }

        Ok(())
    }

    /// Check whether a user is logged in.
    pub async fn is_logged_in(&self, qq_number: i64) -> Result<bool> {
        let config = self.get(qq_number).await?;
        Ok(config.login_state)
    }

    /// Invalidate a cached user (force re-read from disk on next get).
    pub async fn invalidate(&self, qq_number: i64) {
        let mut cache = self.cache.write().await;
        cache.remove(&qq_number);
    }
}
