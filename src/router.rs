use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;

use anyhow::Result;

use crate::context::AppContext;

// ── Command Parsing ───────────────────────────────────────

#[derive(Debug)]
pub struct Command {
    pub name: String,
    pub args: Vec<String>,
}

impl Command {
    /// Parse a `/neko <command> <args...>` message.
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
            name: parts[1].to_lowercase(),
            args: parts[2..].iter().map(|s| s.to_string()).collect(),
        })
    }
}

// ── Command Context ───────────────────────────────────────

/// Context passed to every command handler.
#[derive(Clone)]
pub struct CommandContext {
    pub app: Arc<AppContext>,
    pub group_id: i64,
    pub user_id: i64,
    pub args: Vec<String>,
    pub raw_message: String,
}

// ── Handler Type ──────────────────────────────────────────

type HandlerFuture = Pin<Box<dyn std::future::Future<Output = Result<String>> + Send>>;

pub type CommandHandler =
    Arc<dyn Fn(CommandContext) -> HandlerFuture + Send + Sync>;

// ── Command Router ────────────────────────────────────────

/// Registry-based command router.
///
/// Commands are registered by name and dispatched by the router,
/// avoiding giant match statements.
pub struct CommandRouter {
    handlers: HashMap<String, CommandHandler>,
}

impl CommandRouter {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }

    /// Register a command handler.
    ///
    /// ```ignore
    /// router.register("ping", Arc::new(|ctx| {
    ///     Box::pin(async move { Ok("pong!".into()) })
    /// }));
    /// ```
    pub fn register(&mut self, name: &str, handler: CommandHandler) {
        self.handlers.insert(name.to_lowercase(), handler);
    }

    /// Dispatch a command to its registered handler.
    pub async fn dispatch(&self, ctx: CommandContext, command: &Command) -> Result<String> {
        match self.handlers.get(&command.name.to_lowercase()) {
            Some(handler) => handler(ctx).await,
            None => Ok(format!("未知命令: /neko {}\n输入 /neko help 查看可用命令", command.name)),
        }
    }
}
