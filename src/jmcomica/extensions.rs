use std::sync::Arc;

use crate::jmcomica::context::Context as JmContext;
use parking_lot::RwLock;

use crate::jmcomica::{config::Config, download_manager::DownloadManager, jm_client::JmClient};

pub trait AnyhowErrorToStringChain {
    /// 将 `anyhow::Error` 转换为chain格式
    /// # Example
    /// 0: error message
    /// 1: error message
    /// 2: error message
    fn to_string_chain(&self) -> String;
}

impl AnyhowErrorToStringChain for anyhow::Error {
    fn to_string_chain(&self) -> String {
        use std::fmt::Write;
        self.chain()
            .enumerate()
            .fold(String::new(), |mut output, (i, e)| {
                let _ = writeln!(output, "{i}: {e}");
                output
            })
    }
}

pub trait PathIsImg {
    /// 判断路径是否为图片(jpg/png/webp/gif)
    fn is_img(&self) -> bool;

    /// 判断路径是否为普通图片(jpg/png/webp)
    fn is_common_img(&self) -> bool;
}

impl PathIsImg for std::path::Path {
    fn is_img(&self) -> bool {
        self.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .is_some_and(|ext| matches!(ext.as_str(), "jpg" | "png" | "webp" | "gif"))
    }

    fn is_common_img(&self) -> bool {
        self.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .is_some_and(|ext| matches!(ext.as_str(), "jpg" | "png" | "webp"))
    }
}

pub trait WalkDirEntryExt {
    fn is_comic_metadata(&self) -> bool;
    fn is_chapter_metadata(&self) -> bool;
}
impl WalkDirEntryExt for walkdir::DirEntry {
    fn is_comic_metadata(&self) -> bool {
        if !self.file_type().is_file() {
            return false;
        }
        if self.file_name() != "元数据.json" {
            return false;
        }

        true
    }

    fn is_chapter_metadata(&self) -> bool {
        if !self.file_type().is_file() {
            return false;
        }
        if self.file_name() != "章节元数据.json" {
            return false;
        }

        true
    }
}

pub trait ContextExt {
    fn get_config(&self) -> Arc<RwLock<Config>>;
    fn get_jm_client(&self) -> Arc<JmClient>;
    fn get_download_manager(&self) -> Arc<DownloadManager>;
}

impl ContextExt for JmContext {
    fn get_config(&self) -> Arc<RwLock<Config>> {
        self.config.clone()
    }
    fn get_jm_client(&self) -> Arc<JmClient> {
        JmContext::get_jm_client(self)
    }
    fn get_download_manager(&self) -> Arc<DownloadManager> {
        // JmContext::get_download_manager returns &DownloadManager,
        // but this trait returns Arc. Read directly through the OnceLock.
        self.download_manager
            .get()
            .expect("download_manager not initialized — call init_download_manager() first")
            .clone()
    }
}
