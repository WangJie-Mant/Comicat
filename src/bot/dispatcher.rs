use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};

use crate::bot::action::{Action, ForwardNode};
use crate::bot::response::{
    ActionResponse, SendForwardMsgResponse, SendMessageResponse, UploadGroupFileResponse,
};
use crate::bot::writer::WriterCommand;

// ── ActionDispatcher ─────────────────────────────────────

/// Public API for sending NapCat actions.
///
/// Clones are cheap — each clone shares the same underlying mpsc sender.
/// Command handlers receive a clone and use it to send messages and files.
///
/// Communication is fully async:
/// 1. Serialize action → JSON
/// 2. Send to WsWriter task via mpsc channel
/// 3. WsWriter writes to WebSocket
/// 4. Response comes back via WsReader → event dispatcher → WsWriter → oneshot
#[derive(Clone)]
pub struct ActionDispatcher {
    writer_tx: mpsc::UnboundedSender<WriterCommand>,
}

impl ActionDispatcher {
    /// Create a new dispatcher connected to the given writer channel.
    pub fn new(writer_tx: mpsc::UnboundedSender<WriterCommand>) -> Self {
        Self { writer_tx }
    }

    /// Send an action and await its typed response.
    ///
    /// This is the primary API. Uses echo matching internally.
    pub async fn call<A: Action>(&self, action: A) -> Result<ActionResponse<A::Response>> {
        let echo = uuid::Uuid::new_v4().to_string();
        let action_name = action.action_name();

        // Build JSON with echo embedded
        let mut value = serde_json::to_value(&action)?;
        if let Some(obj) = value.as_object_mut() {
            obj.insert("echo".into(), Value::String(echo.clone()));
        }
        let json = serde_json::to_string(&value)?;

        // Create oneshot channel for the response
        let (tx, rx) = oneshot::channel();

        // Send to writer task
        self.writer_tx
            .send(WriterCommand::SendAction {
                action_json: json,
                echo: echo.clone(),
                reply: tx,
            })
            .context("writer task 已关闭")?;

        // Await response with timeout
        let raw: ActionResponse<Value> = tokio::time::timeout(Duration::from_secs(30), rx)
            .await
            .context(format!("等待 action {action_name} 响应超时 (30s)"))?
            .context(format!("action {action_name} 响应通道已关闭"))?;

        // Check for errors
        if !raw.is_ok() {
            return Err(anyhow::anyhow!(
                "action {action_name} 返回错误: retcode={}, status={}",
                raw.retcode,
                raw.status
            ));
        }

        // Deserialize data into typed response
        let typed_data: Option<A::Response> = match raw.data {
            Some(v) => Some(serde_json::from_value(v).context("反序列化 action 响应数据失败")?),
            None => None,
        };

        Ok(ActionResponse {
            status: raw.status,
            retcode: raw.retcode,
            data: typed_data,
            echo: raw.echo,
        })
    }

    /// Send an action without awaiting a response (fire-and-forget).
    ///
    /// Useful for debugging or when the response is not needed.
    pub fn send_fire_and_forget<A: Action>(&self, action: A) -> Result<()> {
        let echo = uuid::Uuid::new_v4().to_string();

        let mut value = serde_json::to_value(&action)?;
        if let Some(obj) = value.as_object_mut() {
            obj.insert("echo".into(), Value::String(echo.clone()));
        }
        let json = serde_json::to_string(&value)?;

        // A oneshot that nobody reads — fire and forget
        let (tx, _rx) = oneshot::channel();

        self.writer_tx
            .send(WriterCommand::SendAction {
                action_json: json,
                echo,
                reply: tx,
            })
            .context("writer task 已关闭")?;

        Ok(())
    }

    // ── Convenience Methods ──────────────────────────────

    /// Send a message to a group. Retries once on transient NapCat timeout (retcode=1200).
    pub async fn send_group_msg(
        &self,
        group_id: i64,
        message: &str,
    ) -> Result<ActionResponse<SendMessageResponse>> {
        let action = crate::bot::action::SendGroupMsg::new(group_id, message);
        match self.call(action).await {
            Ok(resp) => Ok(resp),
            Err(e) if format!("{e}").contains("retcode=1200") => {
                tracing::warn!(group_id, "send_group_msg 超时，重试一次");
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                self.call(crate::bot::action::SendGroupMsg::new(group_id, message))
                    .await
            }
            Err(e) => Err(e),
        }
    }

    /// Send a message to a user privately.
    pub async fn send_private_msg(
        &self,
        user_id: i64,
        message: &str,
    ) -> Result<ActionResponse<SendMessageResponse>> {
        self.call(crate::bot::action::SendPrivateMsg::new(user_id, message))
            .await
    }

    /// Upload a file to a group.
    ///
    /// Returns typed `UploadGroupFileResponse` with file metadata
    /// needed for constructing file-card forward nodes.
    pub async fn upload_group_file(
        &self,
        group_id: i64,
        file_path: &str,
        file_name: &str,
    ) -> Result<ActionResponse<UploadGroupFileResponse>> {
        self.call(crate::bot::action::UploadGroupFile::new(
            group_id, file_path, file_name,
        ))
        .await
    }

    /// Send a merged-forward chat record to a group.
    ///
    /// `nodes` are the forward-message nodes in display order.
    /// Each node represents one "message" in the chat record.
    ///
    /// Retries once on transient NapCat timeout (retcode=1200).
    pub async fn send_group_forward_msg(
        &self,
        group_id: i64,
        nodes: Vec<ForwardNode>,
    ) -> Result<ActionResponse<SendForwardMsgResponse>> {
        // Clone nodes for potential retry
        let nodes_clone = nodes.clone();
        let action = crate::bot::action::SendGroupForwardMsg::new(group_id, nodes);
        match self.call(action).await {
            Ok(resp) => Ok(resp),
            Err(e) if format!("{e}").contains("retcode=1200") => {
                tracing::warn!(group_id, "send_group_forward_msg 超时，重试一次");
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                let retry_action =
                    crate::bot::action::SendGroupForwardMsg::new(group_id, nodes_clone);
                self.call(retry_action).await
            }
            Err(e) => Err(e),
        }
    }
}
