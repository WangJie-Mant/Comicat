use std::pin::Pin;

use crate::client::NapCatClient;

#[derive(Debug)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
}

pub struct CommandContext<'a> {
    pub bot: &'a mut NapCatClient,

    pub group_id: i64,

    pub user_id: i64,

    pub args: Vec<String>,
}

type HandlerFuture = Pin<Box<dyn Future<Output = String> + Send>>;

type CommandHandler = fn(CommandContext) -> HandlerFuture;

impl Command {
    pub fn parse(message: &str) -> Option<Self> {
        let message = message.trim();

        if !message.starts_with("/neko") {
            return None;
        }

        let parts: Vec<&str> = message.split_whitespace().collect();
        if parts.len() < 2 {
            return None;
        }

        Some(Command {
            name: parts[1].to_string(),
            args: parts[2..].iter().map(|s| s.to_string()).collect(),
        })
    }
}

pub async fn handle_ping() -> String {
    "Pong".to_string()
}

pub async fn handle_help(args: &[String]) -> String {
    if args.is_empty() {
        return String::from(
            r#"可用命令：

/neko ping
/neko help
/neko help ping"#,
        );
    }

    match args[0].as_str() {
        "ping" => String::from("/neko ping\n测试机器人是否在线"),

        _ => {
            format!("未找到命令 {}", args[0])
        }
    }
}
