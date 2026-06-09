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

// ── UploadGroupFileResponse ─────────────────────────────────

/// Response data returned by `upload_group_file`.
///
/// ⚠️ NapCat may omit fields depending on version / server mode.
/// All fields are optional to avoid deserialization failures.
#[derive(Debug, Clone, Deserialize)]
pub struct UploadGroupFileResponse {
    /// NapCat-assigned file identifier.
    #[serde(default)]
    pub file_id: String,

    /// Display name of the uploaded file (may be absent).
    #[serde(default)]
    pub file_name: String,

    /// File size in bytes (may be absent).
    #[serde(default)]
    pub file_size: u64,

    /// Business ID (may be absent).
    #[serde(default)]
    pub busid: i32,
}

// ── GetLoginInfoResponse ────────────────────────────────────

/// Response data returned by `get_login_info`.
#[derive(Debug, Clone, Deserialize)]
pub struct GetLoginInfoResponse {
    /// The bot's own QQ number.
    pub user_id: i64,

    /// The bot's QQ nickname.
    pub nickname: String,
}

// ── SendForwardMsgResponse ──────────────────────────────────

/// Response data returned by `send_group_forward_msg`.
#[derive(Debug, Deserialize)]
pub struct SendForwardMsgResponse {
    pub message_id: i64,
}
