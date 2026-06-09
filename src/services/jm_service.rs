use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use tokio::sync::RwLock;

use crate::jmcomica;
use crate::jmcomica::context::Context as JmContext;
use crate::jmcomica::responses::GetUserProfileRespData;
use crate::jmcomica::types::Comic;

/// Thin adapter that wraps jmcomica APIs for bot use.
///
/// This service does NOT duplicate business logic — it delegates
/// directly to the jmcomica module functions.
#[derive(Clone)]
pub struct JmService {
    /// Shared jmcomica context.
    jm_context: Arc<RwLock<JmContext>>,
}

impl JmService {
    /// Create a new JmService wrapping an existing jmcomica Context.
    pub fn new(jm_context: JmContext) -> Self {
        Self {
            jm_context: Arc::new(RwLock::new(jm_context)),
        }
    }

    /// Get a clone of the inner jmcomica context for passing to jmcomica functions.
    async fn ctx(&self) -> JmContext {
        self.jm_context.read().await.clone()
    }

    /// Login to JM with username and password.
    ///
    /// Calls `jmcomica::login()`.
    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<GetUserProfileRespData> {
        let ctx = self.ctx().await;

        let profile = jmcomica::login(ctx, username.to_string(), password.to_string())
            .await
            .map_err(|e| anyhow::anyhow!("{}: {}", e.err_title, e.err_message))?;

        Ok(profile)
    }

    /// Fetch comic metadata by album ID.
    ///
    /// Calls `jmcomica::get_comic()`.
    pub async fn get_comic(&self, aid: i64) -> Result<Comic> {
        let ctx = self.ctx().await;

        let comic = jmcomica::get_comic(ctx, aid)
            .await
            .map_err(|e| anyhow::anyhow!("{}: {}", e.err_title, e.err_message))?;

        Ok(comic)
    }

    /// Start downloading a comic (creates download tasks for all undownloaded chapters).
    ///
    /// Calls `jmcomica::download_comic()`.
    pub async fn download_comic(&self, aid: i64) -> Result<()> {
        let ctx = self.ctx().await;

        jmcomica::download_comic(ctx, aid)
            .await
            .map_err(|e| anyhow::anyhow!("{}: {}", e.err_title, e.err_message))?;

        Ok(())
    }

    /// Export a downloaded comic to PDF.
    ///
    /// Calls `jmcomica::export_pdf()` in `spawn_blocking` because it uses
    /// rayon for CPU-bound parallel processing and can run for minutes.
    pub async fn export_pdf(&self, comic: &Comic) -> Result<PathBuf> {
        let ctx = self.ctx().await;
        let comic_clone = comic.clone();

        // Run CPU-bound PDF generation on blocking thread pool
        tokio::task::spawn_blocking(move || {
            jmcomica::export_pdf(ctx.clone(), comic_clone)
                .map_err(|e| anyhow::anyhow!("{}: {}", e.err_title, e.err_message))
        })
        .await??;

        // Derive the output PDF path from the comic's export directory
        let comic_export_dir = comic
            .get_comic_export_dir(&self.ctx().await)
            .context("获取漫画导出目录失败")?;

        let comic_download_dir_name = comic
            .get_comic_download_dir_name()
            .context("获取漫画下载目录名失败")?;

        // The merged PDF is saved at {comic_export_dir}/{name}.pdf
        // (per-chapter PDFs are in the pdf/ subdirectory, the merged result is one level up)
        let pdf_path = comic_export_dir
            .join(format!("{}.pdf", comic_download_dir_name));

        if !pdf_path.exists() {
            return Err(anyhow::anyhow!(
                "PDF 导出后未找到文件: {}",
                pdf_path.display()
            ));
        }

        Ok(pdf_path)
    }

    /// Download a comic's cover image through jmcomica's proxy and save locally.
    ///
    /// Returns the local file path for use with `[CQ:image,file=file:///...]`.
    /// The image is cached — repeated calls for the same AID skip the download.
    pub async fn download_cover(&self, aid: i64) -> Result<PathBuf> {
        let cache_dir = std::path::PathBuf::from("data/covers");
        tokio::fs::create_dir_all(&cache_dir)
            .await
            .context("创建封面缓存目录失败")?;

        let cover_path = cache_dir.join(format!("{}.jpg", aid));

        // Return cached cover if it exists
        if cover_path.exists() {
            return Ok(cover_path);
        }

        // Download through jmcomica's proxy-configured img client
        let ctx = self.ctx().await;
        let jm_client = ctx.get_jm_client();
        let url = format!("https://cdn-msp3.18comic.vip/media/albums/{}.jpg", aid);

        let (img_data, _format) = jm_client
            .get_img_data_and_format(&url)
            .await
            .context(format!("通过代理下载封面失败: {url}"))?;

        tokio::fs::write(&cover_path, &img_data)
            .await
            .context(format!("保存封面失败: {}", cover_path.display()))?;

        tracing::debug!(aid, path = %cover_path.display(), "封面已缓存");

        Ok(cover_path)
    }

    /// Get all downloaded comics.
    pub async fn get_downloaded_comics(&self) -> Result<Vec<Comic>> {
        let ctx = self.ctx().await;

        let comics = jmcomica::get_downloaded_comics(ctx);

        Ok(comics)
    }
}
