use std::{path::PathBuf, sync::Arc};

use parking_lot::RwLock;

use crate::jmcomica::{config::Config, download_manager::DownloadManager, jm_client::JmClient};

#[derive(Clone)]
pub struct Context {
    pub config: Arc<RwLock<Config>>,
    pub jm_client: Arc<JmClient>,
    pub resource_dir: PathBuf,
    pub download_manager: Arc<DownloadManager>,
    pub app_data_dir: PathBuf,
}

impl Context {
    pub fn get_config(&self) -> Arc<RwLock<Config>> {
        self.config.clone()
    }

    pub fn get_jm_client(&self) -> Arc<JmClient> {
        self.jm_client.clone()
    }

    pub fn get_download_manager(&self) -> &DownloadManager {
        self.download_manager.as_ref()
    }

    pub fn get_app_data_dir(&self) -> Result<PathBuf, anyhow::Error> {
        Ok(self.app_data_dir.clone())
    }
}
