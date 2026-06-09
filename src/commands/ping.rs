use std::sync::Arc;

use crate::router::{CommandContext, CommandRouter};

pub fn register(router: &mut CommandRouter) {
    router.register(
        "ping",
        Arc::new(|ctx: CommandContext| {
            Box::pin(async move {
                tracing::info!(qq = ctx.user_id, "Ping received");
                Ok("Pong!".to_string())
            })
        }),
    )
}
