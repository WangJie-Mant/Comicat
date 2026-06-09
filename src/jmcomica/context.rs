use std::{path::PathBuf, sync::Arc};
use std::sync::OnceLock;

use parking_lot::RwLock;

use crate::jmcomica::{config::Config, download_manager::DownloadManager, jm_client::JmClient};

/// Shared application context for jmcomica.
///
/// `jm_client` and `download_manager` use `OnceLock` to allow
/// deferred initialization — this breaks the circular dependency
/// where JmClient and DownloadManager need a Context to be constructed,
/// but Context also needs them.
#[derive(Clone)]
pub struct Context {
    pub config: Arc<RwLock<Config>>,
    pub jm_client: Arc<OnceLock<Arc<JmClient>>>,
    pub resource_dir: PathBuf,
    pub download_manager: Arc<OnceLock<Arc<DownloadManager>>>,
    pub app_data_dir: PathBuf,
}

impl Context {
    /// Create a Context with explicit paths, with deferred jm_client and download_manager.
    ///
    /// After creating JmClient and DownloadManager with this context,
    /// call `init_jm_client()` and `init_download_manager()` to finalize.
    pub fn new_uninit(
        resource_dir: PathBuf,
        app_data_dir: PathBuf,
        config: Arc<RwLock<Config>>,
    ) -> Self {
        Self {
            config,
            jm_client: Arc::new(OnceLock::new()),
            resource_dir,
            download_manager: Arc::new(OnceLock::new()),
            app_data_dir,
        }
    }

    /// Set the JmClient after construction.
    pub fn init_jm_client(&self, client: Arc<JmClient>) {
        self.jm_client
            .set(client)
            .map_err(|_| "jm_client already initialized")
            .expect("jm_client already initialized");
    }

    /// Set the DownloadManager after construction.
    pub fn init_download_manager(&self, dm: Arc<DownloadManager>) {
        self.download_manager
            .set(dm)
            .map_err(|_| "download_manager already initialized")
            .expect("download_manager already initialized");
    }

    pub fn get_config(&self) -> Arc<RwLock<Config>> {
        self.config.clone()
    }

    pub fn get_jm_client(&self) -> Arc<JmClient> {
        self.jm_client
            .get()
            .expect("jm_client not initialized — call init_jm_client() first")
            .clone()
    }

    pub fn get_download_manager(&self) -> &DownloadManager {
        // Returns a reference to the DownloadManager inside the Arc.
        // This is safe because the OnceLock is initialized and the Arc is stable.
        // We need to "leak" a reference here — this is the same pattern as the original code
        // which returned `self.download_manager.as_ref()`.
        // Since Context is Clone and used via Arc in callers, this is fine.
        let arc: &Arc<DownloadManager> = self
            .download_manager
            .get()
            .expect("download_manager not initialized — call init_download_manager() first");
        arc.as_ref()
    }

    pub fn get_app_data_dir(&self) -> Result<PathBuf, anyhow::Error> {
        Ok(self.app_data_dir.clone())
    }
}
