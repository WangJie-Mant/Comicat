use serde::Deserialize;

/// Generic response from a NapCat action.
#[derive(Debug, Deserialize)]
pub struct ActionResponse<T = serde_json::Value> {
    pub status: String,

    pub retcode: i32,

    pub data: Option<T>,

    pub echo: Option<String>,
}

impl<T> ActionResponse<T> {
    /// Returns true if the action succeeded (retcode == 0 and status == "ok").
    pub fn is_ok(&self) -> bool {
        self.retcode == 0 && self.status == "ok"
    }
}

/// Response data for send_message actions.
#[derive(Debug, Deserialize)]
pub struct SendMessageResponse {
    pub message_id: i64,
}
