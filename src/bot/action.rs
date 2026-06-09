use serde::Serialize;

/// Trait for typed NapCat actions.
///
/// Each action has a known action name, a typed params struct,
/// and a known response type — similar to Tauri commands.
pub trait Action: Serialize + Send + 'static {
    /// The expected response data type.
    type Response: for<'de> serde::Deserialize<'de>;

    /// The NapCat action name, e.g. "send_group_msg".
    fn action_name(&self) -> &'static str;
}

// ── SendGroupMsg ──────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct SendGroupMsg {
    pub action: String,

    pub params: SendGroupMsgParams,

    pub echo: String,
}

#[derive(Debug, Serialize)]
pub struct SendGroupMsgParams {
    pub group_id: i64,

    pub message: String,
}

impl Action for SendGroupMsg {
    type Response = super::response::SendMessageResponse;

    fn action_name(&self) -> &'static str {
        "send_group_msg"
    }
}

impl SendGroupMsg {
    pub fn new(group_id: i64, message: impl Into<String>) -> Self {
        Self {
            action: "send_group_msg".into(),
            params: SendGroupMsgParams {
                group_id,
                message: message.into(),
            },
            echo: String::new(), // filled by BotHandle::call()
        }
    }
}

// ── SendPrivateMsg ────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct SendPrivateMsg {
    pub action: String,

    pub params: SendPrivateMsgParams,

    pub echo: String,
}

#[derive(Debug, Serialize)]
pub struct SendPrivateMsgParams {
    pub user_id: i64,

    pub message: String,
}

impl Action for SendPrivateMsg {
    type Response = super::response::SendMessageResponse;

    fn action_name(&self) -> &'static str {
        "send_private_msg"
    }
}

impl SendPrivateMsg {
    pub fn new(user_id: i64, message: impl Into<String>) -> Self {
        Self {
            action: "send_private_msg".into(),
            params: SendPrivateMsgParams {
                user_id,
                message: message.into(),
            },
            echo: String::new(),
        }
    }
}

// ── UploadGroupFile ───────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct UploadGroupFile {
    pub action: String,

    pub params: UploadGroupFileParams,

    pub echo: String,
}

#[derive(Debug, Serialize)]
pub struct UploadGroupFileParams {
    pub group_id: i64,

    /// Absolute path to the file to upload.
    pub file: String,

    /// Display name for the file.
    pub name: String,
}

impl Action for UploadGroupFile {
    type Response = serde_json::Value;

    fn action_name(&self) -> &'static str {
        "upload_group_file"
    }
}

impl UploadGroupFile {
    pub fn new(group_id: i64, file_path: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            action: "upload_group_file".into(),
            params: UploadGroupFileParams {
                group_id,
                file: file_path.into(),
                name: name.into(),
            },
            echo: String::new(),
        }
    }
}

// ── UploadPrivateFile ─────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct UploadPrivateFile {
    pub action: String,

    pub params: UploadPrivateFileParams,

    pub echo: String,
}

#[derive(Debug, Serialize)]
pub struct UploadPrivateFileParams {
    pub user_id: i64,

    /// Absolute path to the file to upload.
    pub file: String,

    /// Display name for the file.
    pub name: String,
}

impl Action for UploadPrivateFile {
    type Response = serde_json::Value;

    fn action_name(&self) -> &'static str {
        "upload_private_file"
    }
}

impl UploadPrivateFile {
    pub fn new(user_id: i64, file_path: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            action: "upload_private_file".into(),
            params: UploadPrivateFileParams {
                user_id,
                file: file_path.into(),
                name: name.into(),
            },
            echo: String::new(),
        }
    }
}
