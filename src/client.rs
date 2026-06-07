use std::sync::Arc;

use anyhow::Result;

use futures_util::{SinkExt, StreamExt, stream::SplitSink, stream::SplitStream};
use serde_json::Value;

use crate::event::{Event, WsPacket};
use crate::jmcomica::context::Context as JmContext;
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Message, client::IntoClientRequest},
};
use tracing::{debug, info};

const TOKEN: &str = "GRy9YRuRFCdUosUo";
// const WS_URL: &str = "ws://127.0.0.1:3031";

pub struct NapCatClient {
    sender: SplitSink<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>, Message>,
    receiver: SplitStream<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>>,
}

impl NapCatClient {
    pub async fn connect(url: &str) -> Result<Self> {
        let mut request = url.into_client_request()?;

        request
            .headers_mut()
            .insert("Authorization", format!("Bearer {}", TOKEN).parse()?);

        let (ws, _) = connect_async(request).await?;

        let (sender, mut receiver) = ws.split();

        Ok(Self { sender, receiver })
    }

    pub async fn send_json<T>(&mut self, value: &T) -> Result<()>
    where
        T: serde::Serialize,
    {
        let json = serde_json::to_string(value)?;

        self.sender.send(Message::Text(json.into())).await?;

        Ok(())
    }

    pub async fn send_action<A>(&mut self, action: A) -> Result<()>
    where
        A: crate::action::Action,
    {
        self.send_json(&action).await
    }

    pub async fn next_packet(&mut self) -> Result<Option<WsPacket>> {
        loop {
            let Some(msg) = self.receiver.next().await else {
                return Ok(None);
            };

            match msg? {
                Message::Text(text) => {
                    println!("Received text: {}", text);
                    let value: Value = serde_json::from_str(&text)?;

                    if value.get("post_type").is_some() {
                        let event = serde_json::from_value::<Event>(value)?;

                        return Ok(Some(WsPacket::Event(event)));
                    }

                    if value.get("status").is_some() {
                        let response = serde_json::from_value::<
                            crate::response::ActionResponse<Value>,
                        >(value)?;

                        return Ok(Some(WsPacket::Response(response)));
                    }

                    tracing::warn!("Unknown packet: {}", text);
                }

                Message::Ping(_) => {
                    debug!("ping");
                    continue;
                }

                Message::Pong(_) => {
                    continue;
                }

                Message::Binary(_) => {
                    continue;
                }

                Message::Close(_) => {
                    return Ok(None);
                }

                _ => continue,
            }
        }
    }

    pub async fn send_group_msg(
        &mut self,
        group_id: i64,
        message: impl Into<String>,
    ) -> Result<()> {
        let action = crate::action::SendGroupMsg::new(group_id, message);

        self.send_action(action).await
    }
}
