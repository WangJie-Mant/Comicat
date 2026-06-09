use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt, stream::SplitSink, stream::SplitStream};
use serde_json::Value;
use tokio::sync::{Mutex, oneshot};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};
use tracing::{debug, info, warn};

use crate::bot::action::Action;
use crate::bot::response::ActionResponse;
use crate::event::{Event, WsPacket};

const TOKEN: &str = "GRy9YRuRFCdUosUo";

type WsSender = SplitSink<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>, Message>;
type WsReceiver = SplitStream<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>>;

// ── BotHandle ─────────────────────────────────────────────

/// Shared handle to the NapCat WebSocket connection.
///
/// Clone is cheap: all internal state is behind `Arc`.
#[derive(Clone)]
pub struct BotHandle {
    inner: Arc<Mutex<BotInner>>,
}

struct BotInner {
    sender: WsSender,
    receiver: WsReceiver,
    /// Map from echo IDs to oneshot senders awaiting responses.
    pending: HashMap<String, oneshot::Sender<ActionResponse<Value>>>,
}

impl BotHandle {
    /// Connect to NapCat and return a handle + the initial receiver.
    pub async fn connect(url: &str) -> Result<Self> {
        let mut request = url.into_client_request()?;

        request
            .headers_mut()
            .insert("Authorization", format!("Bearer {}", TOKEN).parse()?);

        let (ws, _) = connect_async(request).await?;

        let (sender, receiver) = ws.split();

        let inner = BotInner {
            sender,
            receiver,
            pending: HashMap::new(),
        };

        Ok(Self {
            inner: Arc::new(Mutex::new(inner)),
        })
    }

    /// Send an action and await its typed response via echo matching.
    ///
    /// This is the primary API: callers get typed request → typed response.
    pub async fn call<A: Action>(
        &self,
        action: A,
    ) -> Result<ActionResponse<A::Response>> {
        use serde::Serialize;

        // Generate unique echo id
        let echo = uuid::Uuid::new_v4().to_string();
        let action_name = action.action_name();

        // Build JSON value and inject echo
        let mut value = serde_json::to_value(&action)?;
        if let Some(obj) = value.as_object_mut() {
            obj.insert("echo".into(), Value::String(echo.clone()));
        }

        // Create oneshot channel for the response
        let (tx, rx) = oneshot::channel();

        // Register pending request
        {
            let mut inner = self.inner.lock().await;
            inner.pending.insert(echo.clone(), tx);
        }

        // Send over WebSocket
        {
            let mut inner = self.inner.lock().await;
            let json = serde_json::to_string(&value)?;
            debug!(action = action_name, echo = %echo, "sending action");
            inner
                .sender
                .send(Message::Text(json.into()))
                .await
                .context(format!("failed to send action {action_name}"))?;
        }

        // Await response (with timeout)
        let response: ActionResponse<Value> = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            rx,
        )
        .await
        .context(format!(
            "timed out waiting for response to action {action_name}"
        ))?
        .context(format!(
            "response channel closed for action {action_name}"
        ))?;

        // Deserialize the data field into the expected response type
        let typed_data: Option<A::Response> = match response.data {
            Some(v) => {
                let deserialized = serde_json::from_value(v)
                    .context("failed to deserialize action response data")?;
                Some(deserialized)
            }
            None => None,
        };

        let typed_response = ActionResponse {
            status: response.status,
            retcode: response.retcode,
            data: typed_data,
            echo: response.echo,
        };

        Ok(typed_response)
    }

    /// Process an incoming response and dispatch it to the matching pending channel.
    pub async fn handle_response(&self, response: ActionResponse<Value>) {
        if let Some(ref echo) = response.echo {
            let mut inner = self.inner.lock().await;
            if let Some(tx) = inner.pending.remove(echo) {
                debug!(echo = %echo, "dispatching response");
                let _ = tx.send(response);
            } else {
                warn!(echo = %echo, "received response with unknown echo");
            }
        } else {
            warn!("received response without echo");
        }
    }

    /// Receive the next packet from the WebSocket.
    pub async fn next_packet(&self) -> Result<Option<WsPacket>> {
        loop {
            // We need to get the receiver. Since we share state, we use a
            // lock to access the receiver stream.
            let msg = {
                let mut inner = self.inner.lock().await;
                inner.receiver.next().await
            };

            let Some(msg) = msg else {
                return Ok(None);
            };

            match msg? {
                Message::Text(text) => {
                    debug!("Received: {}", &text[..text.len().min(200)]);

                    let value: Value = serde_json::from_str(&text)?;

                    // Post_type → Event
                    if value.get("post_type").is_some() {
                        let event = serde_json::from_value::<Event>(value)?;
                        return Ok(Some(WsPacket::Event(event)));
                    }

                    // Status → ActionResponse
                    if value.get("status").is_some() {
                        let response =
                            serde_json::from_value::<ActionResponse<Value>>(value)?;
                        return Ok(Some(WsPacket::Response(response)));
                    }

                    warn!("Unknown packet: {}", &text[..text.len().min(200)]);
                }

                Message::Ping(_) => {
                    debug!("ping");
                    continue;
                }

                Message::Pong(_) => continue,

                Message::Binary(_) => continue,

                Message::Close(_) => return Ok(None),

                _ => continue,
            }
        }
    }

    /// Convenience: send a group message without awaiting the response.
    pub async fn send_group_msg(
        &self,
        group_id: i64,
        message: impl Into<String>,
    ) -> Result<ActionResponse<crate::bot::response::SendMessageResponse>> {
        self.call(crate::bot::action::SendGroupMsg::new(group_id, message))
            .await
    }
}
