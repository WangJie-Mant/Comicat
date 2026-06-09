use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use tracing::info;

use crate::bot::dispatcher::ActionDispatcher;
use crate::services::jm_service::JmService;

/// Orchestrates the full download → PDF → upload pipeline.
pub struct DownloadService {
    jm_service: Arc<JmService>,
    dispatcher: ActionDispatcher,
}

impl DownloadService {
    pub fn new(jm_service: Arc<JmService>, dispatcher: ActionDispatcher) -> Self {
        Self {
            jm_service,
            dispatcher,
        }
    }

    /// Download a comic, export to PDF, and upload to a group.
    ///
    /// Returns the path to the generated PDF on success.
    pub async fn download_and_upload_to_group(
        &self,
        aid: i64,
        group_id: i64,
    ) -> Result<PathBuf> {
        info!(aid, group_id, "开始下载漫画并上传到群");

        // Step 1: Start downloading all chapters.
        // If the comic is already fully downloaded on disk, treat that as success
        // and skip straight to PDF export.
        match self.jm_service.download_comic(aid).await {
            Ok(()) => {
                // Step 2: Wait for downloads to finish
                self.wait_for_download_complete(aid)
                    .await
                    .context("等待下载完成超时")?;
            }
            Err(e) => {
                let msg = format!("{e}");
                if msg.contains("所有章节都已存在") || msg.contains("无需重复下载") {
                    info!(aid, "漫画已下载，跳过下载直接导出 PDF");
                    // Fall through — comic is already on disk
                } else {
                    return Err(e);
                }
            }
        }

        // Get comic metadata (works whether just downloaded or already cached)
        let comic = self.jm_service.get_comic(aid).await?;

        // Step 3: Export to PDF (CPU-bound, uses rayon internally in jmcomica)
        let pdf_path = self.jm_service.export_pdf(&comic).await?;

        let pdf_name = pdf_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{}.pdf", comic.name));

        info!(path = %pdf_path.display(), "PDF 导出完成，准备上传");

        // NapCat needs an absolute path for file upload
        let abs_path = std::path::absolute(&pdf_path)
            .unwrap_or_else(|_| pdf_path.clone());

        // Step 4: Upload to group via ActionDispatcher
        let response = self
            .dispatcher
            .upload_group_file(
                group_id,
                abs_path.to_string_lossy().as_ref(),
                &pdf_name,
            )
            .await;

        match response {
            Ok(_) => {
                info!("文件上传成功: {}", pdf_name);
                Ok(pdf_path)
            }
            Err(e) => Err(e.context("上传文件请求失败")),
        }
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
