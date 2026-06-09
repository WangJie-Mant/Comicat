/// Central registry of NapCat actions.
///
/// Actions are registered by name. This serves as a catalog
/// and can be extended to support dynamic action resolution.
#[derive(Default)]
pub struct ActionRegistry {
    // Future: store action metadata, schemas, etc.
}

impl ActionRegistry {
    pub fn new() -> Self {
        Self {}
    }

    /// Verify that an action name is known. Extensible for
    /// future validation / rate-limiting / etc.
    pub fn is_registered(&self, name: &str) -> bool {
        matches!(
            name,
            "send_group_msg"
                | "send_private_msg"
                | "upload_group_file"
                | "upload_private_file"
                | "send_group_forward_msg"
                | "get_login_info"
                | "get_group_info"
                | "get_group_list"
                | "get_group_member_list"
                | "get_msg"
                | "send_msg"
                | "delete_msg"
                | "set_group_kick"
                | "set_group_ban"
                | "set_group_whole_ban"
                | "set_group_admin"
                | "set_group_card"
                | "set_group_name"
                | "set_group_special_title"
        )
    }
}
