use serde::Serialize;

pub trait Action: Serialize {
    fn action_name(&self) -> &'static str;
}

#[derive(Debug, Serialize)]
pub struct SendGroupMsg {
    pub action: String,

    pub params: SendGroupMsgParams,

    pub echo: String,
}

impl Action for SendGroupMsg {
    fn action_name(&self) -> &'static str {
        "send_group_msg"
    }
}

#[derive(Debug, Serialize)]
pub struct SendGroupMsgParams {
    pub group_id: i64,

    pub message: String,
}

impl SendGroupMsg {
    pub fn new(group_id: i64, message: impl Into<String>) -> Self {
        Self {
            action: "send_group_msg".into(),

            params: SendGroupMsgParams {
                group_id,
                message: message.into(),
            },

            echo: uuid::Uuid::new_v4().to_string(),
        }
    }
}

pub enum Actions {
    SendGroupMsg { group_id: i64, message: String },
}
