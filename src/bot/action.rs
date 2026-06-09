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
    type Response = super::response::UploadGroupFileResponse;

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

// ── GetLoginInfo ──────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct GetLoginInfo {
    pub action: String,

    pub echo: String,
}

impl Action for GetLoginInfo {
    type Response = super::response::GetLoginInfoResponse;

    fn action_name(&self) -> &'static str {
        "get_login_info"
    }
}

impl GetLoginInfo {
    pub fn new() -> Self {
        Self {
            action: "get_login_info".into(),
            echo: String::new(),
        }
    }
}

// ── SendGroupForwardMsg ───────────────────────────────────
//
// NapCat "send_group_forward_msg" API.
// Sends a merged chat record (聊天记录) containing one or more nodes.
//
// ⚠️ NapCat-specific differences from go-cqhttp:
//   - Uses `nickname` (not `name`) and `user_id` (not `uin`) in node data.
//   - `user_id` MUST be an integer (i64), not a string.
//   - The params field is `message` (singular), not `messages`.
//
// JSON shape:
// {
//   "action": "send_group_forward_msg",
//   "params": {
//     "group_id": <i64>,
//     "message": [
//       {
//         "type": "node",
//         "data": {
//           "user_id": <i64>,
//           "nickname": "<sender name>",
//           "content": [
//             { "type": "file", "data": { "file": "file:///..." } },
//             { "type": "text", "data": { "text": "..." } }
//           ]
//         }
//       }
//     ]
//   }
// }

#[derive(Debug, Serialize)]
pub struct SendGroupForwardMsg {
    pub action: String,

    pub params: SendGroupForwardMsgParams,

    pub echo: String,
}

#[derive(Debug, Serialize)]
pub struct SendGroupForwardMsgParams {
    pub group_id: i64,

    /// NapCat uses `message` (singular) — not `messages`.
    /// Ordered list of forward nodes — each becomes one "message" in the chat record.
    #[serde(rename = "message")]
    pub messages: Vec<ForwardNode>,
}

impl Action for SendGroupForwardMsg {
    type Response = super::response::SendForwardMsgResponse;

    fn action_name(&self) -> &'static str {
        "send_group_forward_msg"
    }
}

impl SendGroupForwardMsg {
    pub fn new(group_id: i64, messages: Vec<ForwardNode>) -> Self {
        Self {
            action: "send_group_forward_msg".into(),
            params: SendGroupForwardMsgParams { group_id, messages },
            echo: String::new(),
        }
    }
}

// ── Forward Node Types ────────────────────────────────────

/// A single node in a merged-forward chat record.
///
/// Each node represents one "message" inside the merged record.
/// A node can contain one or more message segments (text, file, image, etc.).
#[derive(Debug, Clone, Serialize)]
pub struct ForwardNode {
    /// Always `"node"`.
    #[serde(rename = "type")]
    pub node_type: String,

    pub data: ForwardNodeData,
}

/// Metadata and content for a single forward node.
///
/// ⚠️ NapCat uses `nickname` and `user_id` (i64), not go-cqhttp's `name` and `uin` (string).
#[derive(Debug, Clone, Serialize)]
pub struct ForwardNodeData {
    /// Display name for the "sender" of this node in the chat record.
    /// NapCat field name: `nickname` (not `name`).
    pub nickname: String,

    /// QQ number shown as the "sender" of this node.
    /// NapCat field name: `user_id` (not `uin`).
    /// ⚠️ MUST be i64 — NapCat rejects string values in PacketServer mode.
    pub user_id: i64,

    /// One or more message segments (text + file card, etc.).
    pub content: Vec<MessageSegment>,
}

/// A single message segment inside a forward node.
///
/// Uses tagged serialization: `{"type": "text", "data": {...}}`.
#[derive(Debug, Clone, Serialize)]
pub struct MessageSegment {
    /// Segment type: `"text"`, `"file"`, `"image"`, etc.
    #[serde(rename = "type")]
    pub msg_type: String,

    /// Type-specific payload — serialized inline.
    pub data: serde_json::Value,
}

impl MessageSegment {
    /// Create a text segment.
    ///
    /// Serializes as:
    /// ```json
    /// {"type": "text", "data": {"text": "hello"}}
    /// ```
    pub fn text(content: impl Into<String>) -> Self {
        let mut data = serde_json::Map::new();
        data.insert(
            "text".into(),
            serde_json::Value::String(content.into()),
        );
        Self {
            msg_type: "text".into(),
            data: serde_json::Value::Object(data),
        }
    }

    /// Create a file segment referencing a local file via `file://` protocol.
    ///
    /// This is the standard OneBot 11 way to include a file in a message.
    /// NapCat reads the local file and embeds it as a file card.
    ///
    /// Serializes as:
    /// ```json
    /// {"type": "file", "data": {"file": "file:///D:/path/to/file.pdf"}}
    /// ```
    pub fn file(local_path: &str) -> Self {
        let file_uri = if local_path.starts_with("file://") {
            local_path.to_string()
        } else {
            format!("file:///{}", local_path)
        };

        let mut data = serde_json::Map::new();
        data.insert("file".into(), serde_json::Value::String(file_uri));
        Self {
            msg_type: "file".into(),
            data: serde_json::Value::Object(data),
        }
    }
}

/// Structured metadata about an uploaded group file.
///
/// Returned by `upload_group_file` and kept for logging / potential
/// future use. The file card in forward messages uses `file://` protocol
/// with the local path, not these fields.
#[derive(Debug, Clone)]
pub struct UploadedFileInfo {
    pub file_id: String,
    pub file_name: String,
    pub file_size: u64,
    pub busid: i32,
}

impl From<super::response::UploadGroupFileResponse> for UploadedFileInfo {
    fn from(resp: super::response::UploadGroupFileResponse) -> Self {
        Self {
            file_id: resp.file_id,
            file_name: resp.file_name,
            file_size: resp.file_size,
            busid: resp.busid,
        }
    }
}

// ── ForwardNode Builders ──────────────────────────────────

impl ForwardNode {
    /// Create a forward node containing a single text segment.
    pub fn text_node(
        sender_nickname: &str,
        sender_user_id: i64,
        text: &str,
    ) -> Self {
        Self {
            node_type: "node".into(),
            data: ForwardNodeData {
                nickname: sender_nickname.into(),
                user_id: sender_user_id,
                content: vec![MessageSegment::text(text)],
            },
        }
    }

    /// Create a forward node containing a file-card segment.
    ///
    /// `local_file_path` is an absolute path to the file on disk.
    /// NapCat reads the file and embeds it as a file card in the forward message.
    pub fn file_node(
        sender_nickname: &str,
        sender_user_id: i64,
        local_file_path: &str,
    ) -> Self {
        Self {
            node_type: "node".into(),
            data: ForwardNodeData {
                nickname: sender_nickname.into(),
                user_id: sender_user_id,
                content: vec![MessageSegment::file(local_file_path)],
            },
        }
    }
}
