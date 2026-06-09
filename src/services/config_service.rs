use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Per-user configuration stored as `data/user_configs/config_<qq_number>.json`.
///
/// Note: for cached, async access use `UserManager` from `session::manager`.
/// This service provides direct file I/O for simple use cases.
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

/// Manages per-user configuration files with non-blocking `tokio::fs` I/O.
#[derive(Clone)]
pub struct ConfigService {
    data_dir: PathBuf,
}

impl ConfigService {
    /// Create a new ConfigService rooted at `data_dir`.
    pub fn new(data_dir: PathBuf) -> Self {
        Self { data_dir }
    }

    /// Path to the config file for a specific QQ number.
    fn config_path(&self, qq_number: i64) -> PathBuf {
        self.data_dir
            .join(format!("config_{}.json", qq_number))
    }

    /// Load the config for a QQ user. Returns a default config if none exists.
    ///
    /// Uses `tokio::fs` for non-blocking file I/O.
    pub async fn load_user_config(&self, qq_number: i64) -> Result<UserConfig> {
        let path = self.config_path(qq_number);

        if !path.exists() {
            return Ok(UserConfig::new(qq_number));
        }

        let content = tokio::fs::read_to_string(&path)
            .await
            .context(format!("读取用户配置文件失败: {}", path.display()))?;

        let config: UserConfig = serde_json::from_str(&content)
            .context(format!("解析用户配置文件失败: {}", path.display()))?;

        Ok(config)
    }

    /// Save the config for a QQ user.
    ///
    /// Uses `tokio::fs` for non-blocking file I/O.
    pub async fn save_user_config(&self, config: &UserConfig) -> Result<()> {
        tokio::fs::create_dir_all(&self.data_dir)
            .await
            .context(format!("创建数据目录失败: {}", self.data_dir.display()))?;

        let path = self.config_path(config.qq_number);

        let content = serde_json::to_string_pretty(config)
            .context("序列化用户配置失败")?;

        tokio::fs::write(&path, &content)
            .await
            .context(format!("写入用户配置文件失败: {}", path.display()))?;

        tracing::debug!(
            qq = config.qq_number,
            "用户配置已保存: {}",
            path.display()
        );

        Ok(())
    }

    /// Check whether a user is logged in.
    pub async fn is_logged_in(&self, qq_number: i64) -> Result<bool> {
        let config = self.load_user_config(qq_number).await?;
        Ok(config.login_state)
    }
}
