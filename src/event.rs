use serde::Deserialize;

use crate::response::ActionResponse;

#[derive(Debug, Deserialize)]
pub struct Sender {
    pub user_id: i64,
    pub nickname: String,

    #[serde(default)]
    pub card: String,

    #[serde(default)]
    pub role: String,
}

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

#[derive(Debug, Deserialize)]
pub struct HeartbeatEvent {
    pub post_type: String,

    pub meta_event_type: String,
}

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

pub enum WsPacket {
    Event(Event),
    Response(ActionResponse<serde_json::Value>),
}

#[derive(Debug, Deserialize)]
pub struct MetaEvent {
    pub meta_event_type: String,
}
