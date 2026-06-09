use std::collections::HashMap;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt, stream::SplitSink};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};
use tracing::{debug, error, info, warn};

use crate::bot::response::ActionResponse;

// ── WriterCommand ────────────────────────────────────────

/// Commands sent to the WsWriter task via mpsc channel.
pub enum WriterCommand {
    /// Send an action over WebSocket and register a pending echo.
    SendAction {
        /// Pre-serialized JSON string of the action (with echo embedded).
        action_json: String,
        /// Echo ID for response matching.
        echo: String,
        /// Channel to receive the response on.
        reply: oneshot::Sender<ActionResponse<Value>>,
    },
    /// Resolve a pending response by echo ID.
    ResolveResponse {
        echo: String,
        response: ActionResponse<Value>,
    },
}

// ── WsWriterHandle (for resolving responses) ────────────

/// A lightweight handle used by the event dispatcher to forward
/// incoming responses to the writer task's pending map.
#[derive(Clone)]
pub struct WsWriterHandle {
    tx: mpsc::UnboundedSender<WriterCommand>,
}

impl WsWriterHandle {
    /// Forward an incoming response to the writer task for echo resolution.
    pub fn resolve(&self, echo: String, response: ActionResponse<Value>) {
        if self
            .tx
            .send(WriterCommand::ResolveResponse { echo, response })
            .is_err()
        {
            warn!("无法转发响应: writer 通道已关闭");
        }
    }
}

// ── WsWriter ─────────────────────────────────────────────

/// Exclusively owns the WebSocket `SplitSink`.
///
/// Receives outgoing actions via mpsc, writes them to the WebSocket,
/// and manages the `echo → oneshot::Sender` pending map.
///
/// This is spawned as a dedicated `tokio::spawn` task — it NEVER
/// blocks on anything other than the actual WebSocket send.
pub struct WsWriter {
    sender: SplitSink<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>, Message>,
    pending: HashMap<String, oneshot::Sender<ActionResponse<Value>>>,
    rx: mpsc::UnboundedReceiver<WriterCommand>,
}

impl WsWriter {
    /// Create a WsWriter from an already-split sender.
    ///
    /// The WebSocket connection is established by `WsReader::connect()`,
    /// which splits the stream and passes the sender half here.
    pub fn from_sender(
        sender: SplitSink<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>, Message>,
    ) -> (Self, WsWriterHandle, mpsc::UnboundedSender<WriterCommand>) {
        let (tx, rx) = mpsc::unbounded_channel();
        let handle = WsWriterHandle { tx: tx.clone() };

        (
            Self {
                sender,
                pending: HashMap::new(),
                rx,
            },
            handle,
            tx,
        )
    }

    /// Run the writer loop. Handles both outgoing actions and response resolution.
    pub async fn run(mut self) -> Result<()> {
        info!("WsWriter 开始运行");

        while let Some(cmd) = self.rx.recv().await {
            match cmd {
                WriterCommand::SendAction {
                    action_json,
                    echo,
                    reply,
                } => {
                    debug!(%echo, len = action_json.len(), "发送 action");
                    // Register pending
                    self.pending.insert(echo.clone(), reply);

                    // Send over WebSocket
                    if let Err(e) = self
                        .sender
                        .send(Message::Text(action_json.into()))
                        .await
                    {
                        error!(%echo, "发送 action 失败: {e}");
                        // Notify caller of failure
                        if let Some(tx) = self.pending.remove(&echo) {
                            let _ = tx.send(ActionResponse {
                                status: "failed".into(),
                                retcode: -1,
                                data: None,
                                echo: Some(echo),
                            });
                        }
                    }
                }

                WriterCommand::ResolveResponse { echo, response } => {
                    if let Some(tx) = self.pending.remove(&echo) {
                        debug!(%echo, "响应已匹配");
                        let _ = tx.send(response);
                    } else {
                        warn!(%echo, "收到未注册 echo 的响应");
                    }
                }
            }
        }

        info!("WsWriter 退出");
        Ok(())
    }
}
