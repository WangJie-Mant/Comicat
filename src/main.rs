mod action;
mod client;
mod commands;
mod context;
mod event;
mod jmcomica;
mod response;
mod router;

use anyhow::Result;

use client::NapCatClient;
use commands::Command;
use event::{Event, WsPacket};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();

    let mut bot = NapCatClient::connect("ws://127.0.0.1:3001").await?;

    // bot.send_group_msg(858461954, "hello neko").await?;

    while let Some(packet) = bot.next_packet().await? {
        match packet {
            WsPacket::Event(event) => match event {
                Event::Message(msg) => {
                    if let Some(command) = Command::parse(&msg.raw_message) {
                        let response = router::handle_command(command).await;

                        bot.send_group_msg(msg.group_id, response).await?;
                    }
                }

                Event::MetaEvent(meta) => {
                    if meta.meta_event_type == "heartbeat" {
                        tracing::debug!("heartbeat");
                    }
                }

                Event::Unknown => {
                    tracing::warn!("未知事件");
                }
            },

            WsPacket::Response(resp) => {
                tracing::debug!("action response: {:?}", resp);
            }
        }
    }

    Ok(())
}
