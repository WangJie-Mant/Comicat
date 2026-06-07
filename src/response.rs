use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ActionResponse<T> {
    pub status: String,

    pub retcode: i32,

    pub data: Option<T>,

    pub echo: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SendMessageResponse {
    pub message_id: i64,
}
