use serde::Deserialize;
use serde_json::Value;

use crate::bot::response::ActionResponse;

// ── Sender ────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Sender {
    pub user_id: i64,

    pub nickname: String,

    #[serde(default)]
    pub card: String,

    #[serde(default)]
    pub role: String,
}

// ── Group Message Event ───────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct GroupMessageEvent {
    pub message_type: String,

    pub group_id: i64,

    #[serde(default)]
    pub group_name: String,

    pub user_id: i64,

    pub raw_message: String,

    pub sender: Sender,
}

// ── Heartbeat Meta Event ──────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct HeartbeatEvent {
    pub post_type: String,

    pub meta_event_type: String,
}

// ── Meta Event ────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct MetaEvent {
    pub meta_event_type: String,
}

// ── Event ─────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(tag = "post_type")]
pub enum Event {
    #[serde(rename = "message")]
    Message(GroupMessageEvent),

    #[serde(rename = "meta_event")]
    MetaEvent(MetaEvent),

    #[serde(other)]
    Unknown,
}

// ── WsPacket ──────────────────────────────────────────────

/// Union type for incoming WebSocket packets.
pub enum WsPacket {
    /// An event pushed by NapCat (message, meta_event, etc.).
    Event(Event),

    /// A response to a previously-sent action.
    Response(ActionResponse<Value>),
}
