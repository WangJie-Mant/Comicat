use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use futures_util::StreamExt;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};
use tracing::{debug, error, info, warn};

use crate::bot::response::ActionResponse;
use crate::event::Event;

const TOKEN: &str = "GRy9YRuRFCdUosUo";

// ── IncomingPacket ───────────────────────────────────────

/// Packets received from the WebSocket reader task.
#[derive(Debug)]
pub enum IncomingPacket {
    Event(Event),
    Response(ActionResponse<Value>),
}

// ── WsReader ─────────────────────────────────────────────

/// Exclusively owns the WebSocket `SplitStream`.
///
/// Reads messages in a tight loop and pushes them to an mpsc channel.
/// This is spawned as a dedicated `tokio::spawn` task — it NEVER blocks
/// on command execution.
pub struct WsReader {
    receiver: futures_util::stream::SplitStream<
        WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>,
    >,
    tx: mpsc::UnboundedSender<IncomingPacket>,
    last_heartbeat: Arc<AtomicU64>,
}

impl WsReader {
    /// Connect to NapCat and return reader + the sender half for WsWriter.
    ///
    /// One WebSocket connection is split: the `SplitStream` stays with WsReader,
    /// the `SplitSink` is returned for WsWriter to own.
    pub async fn connect(
        url: &str,
    ) -> Result<(
        Self,
        futures_util::stream::SplitSink<
            WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>,
            Message,
        >,
        mpsc::UnboundedReceiver<IncomingPacket>,
        Arc<AtomicU64>,
    )> {
        let mut request = url.into_client_request()?;
        request
            .headers_mut()
            .insert("Authorization", format!("Bearer {}", TOKEN).parse()?);

        let (ws, _) = connect_async(request).await?;
        let (sender, receiver) = ws.split();

        let (tx, rx) = mpsc::unbounded_channel();
        let last_heartbeat = Arc::new(AtomicU64::new(now_secs()));

        Ok((
            Self {
                receiver,
                tx,
                last_heartbeat: last_heartbeat.clone(),
            },
            sender,
            rx,
            last_heartbeat,
        ))
    }

    /// Re-connect and replace the internal receiver.
    pub async fn reconnect(&mut self, url: &str) -> Result<()> {
        warn!("WsReader 正在重新连接...");

        let mut request = url.into_client_request()?;
        request
            .headers_mut()
            .insert("Authorization", format!("Bearer {}", TOKEN).parse()?);

        let (ws, _) = connect_async(request).await?;
        let (sender, new_receiver) = ws.split();
        drop(sender);

        self.receiver = new_receiver;
        info!("WsReader 重新连接成功");
        Ok(())
    }

    /// Run the reader loop. Does not return unless the connection is lost
    /// (caller should reconnect and run again).
    pub async fn run(&mut self) -> Result<()> {
        info!("WsReader 开始监听");

        loop {
            let msg = match self.receiver.next().await {
                Some(Ok(m)) => m,
                Some(Err(e)) => {
                    error!("WebSocket 读取错误: {e}");
                    return Err(e.into());
                }
                None => {
                    info!("WebSocket 流已关闭");
                    return Ok(());
                }
            };

            match msg {
                Message::Text(text) => {
                    // Safe truncation: find last char boundary ≤ 200 bytes
                    let preview = if text.len() <= 200 {
                        text.as_str()
                    } else {
                        let mut end = 200;
                        while end > 0 && !text.is_char_boundary(end) {
                            end -= 1;
                        }
                        &text[..end]
                    };
                    debug!("Received: {}", preview);

                    let value: Value = match serde_json::from_str(&text) {
                        Ok(v) => v,
                        Err(e) => {
                            warn!("无法解析 JSON: {e}");
                            continue;
                        }
                    };

                    // Detect heartbeat meta-events
                    if value.get("meta_event_type").map_or(false, |v| v == "heartbeat") {
                        self.last_heartbeat.store(now_secs(), Ordering::Relaxed);
                        debug!("heartbeat");
                    }

                    // Post_type → Event
                    if value.get("post_type").is_some() {
                        match serde_json::from_value::<Event>(value) {
                            Ok(event) => {
                                if self.tx.send(IncomingPacket::Event(event)).is_err() {
                                    info!("事件通道已关闭，WsReader 退出");
                                    return Ok(());
                                }
                            }
                            Err(e) => {
                                warn!("无法解析事件: {e}");
                            }
                        }
                        continue;
                    }

                    // Status → ActionResponse
                    if value.get("status").is_some() {
                        match serde_json::from_value::<ActionResponse<Value>>(value) {
                            Ok(resp) => {
                                if self.tx.send(IncomingPacket::Response(resp)).is_err() {
                                    info!("事件通道已关闭，WsReader 退出");
                                    return Ok(());
                                }
                            }
                            Err(e) => {
                                warn!("无法解析响应: {e}");
                            }
                        }
                        continue;
                    }

                    warn!("未知数据包: {}", &text[..text.len().min(200)]);
                }

                Message::Ping(_) => {
                    debug!("ping");
                }

                Message::Pong(_) => {}

                Message::Binary(_) => {
                    debug!("收到二进制消息，已忽略");
                }

                Message::Close(_) => {
                    info!("WebSocket 连接关闭");
                    return Ok(());
                }

                Message::Frame(_) => {}
            }
        }
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
