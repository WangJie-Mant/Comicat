use std::path::Path;

use anyhow::{Context, Result};
use tracing::info;

use crate::bot::action::ForwardNode;
use crate::bot::dispatcher::ActionDispatcher;

/// Service for building and sending QQ forward (merged chat record) messages.
///
/// Files are delivered via `file://` protocol embedded directly in forward
/// message nodes — NapCat reads the local file and renders it as a file card
/// inside the chat record. No separate `upload_group_file` call is needed.
pub struct ForwardService {
    dispatcher: ActionDispatcher,
    /// The bot's own QQ number (used as `user_id` in forward nodes).
    bot_uin: i64,
    /// The bot's QQ nickname (used as `nickname` in forward nodes).
    bot_nickname: String,
}

impl ForwardService {
    /// Create a new ForwardService.
    pub fn new(dispatcher: ActionDispatcher, bot_uin: i64, bot_nickname: String) -> Self {
        Self {
            dispatcher,
            bot_uin,
            bot_nickname,
        }
    }

    // ── Filename Helpers ──────────────────────────────────

    /// Extract a human-readable title from a filename by stripping the extension.
    ///
    /// Examples:
    /// - `"玩具アルマトス(1).zip"` → `"玩具アルマトス(1)"`
    /// - `"comic.pdf"` → `"comic"`
    pub fn extract_title_from_filename(filename: &str) -> String {
        Path::new(filename)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(filename)
            .to_string()
    }

    /// Get just the filename (with extension) from a path.
    pub fn file_name_from_path(path: &str) -> String {
        Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string()
    }

    // ── Message Builders ──────────────────────────────────

    /// Build the download-completion text message.
    pub fn build_completion_message(comic_title: &str, file_title: &str) -> String {
        format!(
            "✅ 下载完成nya！\n[{}] {}\n\n在群文件查看nya~",
            comic_title, file_title
        )
    }

    /// Build the two forward nodes for a download result:
    ///
    /// - **Node 1**: File card — NapCat reads the local file via `file://` and embeds it.
    /// - **Node 2**: Text message informing users the file is available.
    pub fn build_download_result_nodes(
        &self,
        local_file_path: &str,
        comic_title: &str,
    ) -> Vec<ForwardNode> {
        let file_name = Self::file_name_from_path(local_file_path);
        let file_title = Self::extract_title_from_filename(&file_name);
        let completion_text = Self::build_completion_message(comic_title, &file_title);

        vec![
            // Node 1: the file card (NapCat reads the local file and embeds it)
            ForwardNode::file_node(&self.bot_nickname, self.bot_uin, local_file_path),
            // Node 2: the completion text
            ForwardNode::text_node(&self.bot_nickname, self.bot_uin, &completion_text),
        ]
    }

    // ── Send Methods ──────────────────────────────────────

    /// Send a download result as a merged-forward chat record.
    ///
    /// The file is embedded directly in the forward message via `file://` protocol —
    /// NapCat reads it from disk and renders it as a file card. No separate
    /// `upload_group_file` call is needed.
    ///
    /// # Arguments
    /// * `group_id` — Target QQ group.
    /// * `local_file_path` — Absolute path to the file on disk.
    /// * `comic_title` — Comic series title for the completion message.
    pub async fn send_download_result(
        &self,
        group_id: i64,
        local_file_path: &str,
        comic_title: &str,
    ) -> Result<()> {
        // Step 1: Validate file existence
        let path = Path::new(local_file_path);
        if !path.exists() {
            return Err(anyhow::anyhow!(
                "本地文件不存在: {}",
                local_file_path
            ));
        }

        // Step 2: Build forward nodes (file card + completion text)
        info!(
            local_file = local_file_path,
            comic_title,
            "正在构建转发消息节点..."
        );
        let nodes = self.build_download_result_nodes(local_file_path, comic_title);

        // Step 3: Send merged chat record
        info!(group_id, nodes = nodes.len(), "正在发送合并聊天记录...");
        self.dispatcher
            .send_group_forward_msg(group_id, nodes)
            .await
            .context("发送合并转发消息失败")?;

        info!(group_id, comic_title, "下载结果转发完成");

        Ok(())
    }

    /// Send a download failure notification as a plain group message.
    pub async fn send_download_failure(
        &self,
        group_id: i64,
        comic_title: &str,
        error_message: &str,
    ) -> Result<()> {
        let msg = format!(
            "❌ 下载失败nyaTT: {title}\n错误: {error}",
            title = comic_title,
            error = error_message,
        );

        self.dispatcher
            .send_group_msg(group_id, &msg)
            .await
            .context("发送失败通知失败")?;

        Ok(())
    }
}

// ── Tests ─────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_title_simple() {
        assert_eq!(
            ForwardService::extract_title_from_filename("玩具アルマトス(1).zip"),
            "玩具アルマトス(1)"
        );
    }

    #[test]
    fn test_extract_title_pdf() {
        assert_eq!(
            ForwardService::extract_title_from_filename("comic.pdf"),
            "comic"
        );
    }

    #[test]
    fn test_extract_title_double_ext() {
        assert_eq!(
            ForwardService::extract_title_from_filename("archive.tar.gz"),
            "archive.tar"
        );
    }

    #[test]
    fn test_extract_title_no_ext() {
        assert_eq!(
            ForwardService::extract_title_from_filename("noextension"),
            "noextension"
        );
    }

    #[test]
    fn test_build_completion_message() {
        let msg = ForwardService::build_completion_message(
            "ハスタードケーキ",
            "玩具アルマトス(1)",
        );
        assert!(msg.contains("✅ 下载完成nya！"));
        assert!(msg.contains("[ハスタードケーキ]"));
        assert!(msg.contains("玩具アルマトス(1)"));
        assert!(msg.contains("在群文件查看nya~"));
    }
}
