use crate::commands::{Command, handle_help, handle_ping};

pub async fn handle_command(command: Command) -> String {
    match command.name.as_str() {
        "ping" => handle_ping().await,

        "help" => handle_help(&command.args).await,

        _ => format!("未知命令: {}", command.name),
    }
}
