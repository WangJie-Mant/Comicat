use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing::info;

use crate::services::jm_service::JmService;

/// Orchestrates the download → PDF export pipeline.
///
/// File delivery (upload to group files / forward messages) is handled
/// separately by `ForwardService` — this service only deals with
/// downloading chapters and generating the PDF.
pub struct DownloadService {
    jm_service: Arc<JmService>,
}

impl DownloadService {
    pub fn new(jm_service: Arc<JmService>) -> Self {
        Self { jm_service }
    }

    /// Download a comic and export it to a PDF.
    ///
    /// Returns the absolute path to the generated PDF on success.
    ///
    /// If the comic is already downloaded on disk, the download step
    /// is skipped and only the PDF export runs.
    pub async fn download_and_export_pdf(
        &self,
        aid: i64,
    ) -> Result<PathBuf> {
        info!(aid, "开始下载漫画并导出 PDF");

        // Step 1: Start downloading all chapters.
        match self.jm_service.download_comic(aid).await {
            Ok(()) => {
                self.wait_for_download_complete(aid)
                    .await
                    .context("等待下载完成超时")?;
            }
            Err(e) => {
                let msg = format!("{e}");
                if msg.contains("所有章节都已存在") || msg.contains("无需重复下载") {
                    info!(aid, "漫画已下载，跳过下载直接导出 PDF");
                } else {
                    return Err(e);
                }
            }
        }

        // Get comic metadata
        let comic = self.jm_service.get_comic(aid).await?;

        // Step 2: Export to PDF (CPU-bound, uses rayon internally)
        let pdf_path = self.jm_service.export_pdf(&comic).await?;

        // Resolve to absolute path
        let abs_path = std::path::absolute(&pdf_path)
            .unwrap_or_else(|_| pdf_path.clone());

        info!(path = %abs_path.display(), "PDF 导出完成");

        Ok(abs_path)
    }

    /// Poll until all download tasks for a comic complete (or timeout).
    async fn wait_for_download_complete(
        &self,
        aid: i64,
    ) -> Result<crate::jmcomica::types::Comic> {
        let max_wait = std::time::Duration::from_secs(600); // 10 min timeout
        let poll_interval = std::time::Duration::from_secs(5);
        let start = std::time::Instant::now();

        loop {
            let comic = self.jm_service.get_comic(aid).await?;

            let all_downloaded = comic
                .chapter_infos
                .iter()
                .all(|ch| ch.is_downloaded == Some(true));

            if all_downloaded {
                return Ok(comic);
            }

            if start.elapsed() > max_wait {
                let downloaded: Vec<_> = comic
                    .chapter_infos
                    .iter()
                    .filter(|ch| ch.is_downloaded == Some(true))
                    .map(|ch| ch.chapter_title.clone())
                    .collect();

                let pending: Vec<_> = comic
                    .chapter_infos
                    .iter()
                    .filter(|ch| ch.is_downloaded != Some(true))
                    .map(|ch| ch.chapter_title.clone())
                    .collect();

                return Err(anyhow::anyhow!(
                    "下载超时 (10分钟)。已下载 {} 章: {:?}。未完成 {} 章: {:?}",
                    downloaded.len(),
                    downloaded,
                    pending.len(),
                    pending
                ));
            }

            tokio::time::sleep(poll_interval).await;
        }
    }
}
