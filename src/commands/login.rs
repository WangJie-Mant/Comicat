use std::sync::Arc;

use crate::router::{CommandContext, CommandRouter};
use crate::session::manager::UserConfig;

pub fn register(router: &mut CommandRouter) {
    router.register(
        "login",
        Arc::new(|ctx: CommandContext| {
            Box::pin(async move {
                let username = ctx
                    .args
                    .get(0)
                    .ok_or_else(|| anyhow::anyhow!("用法: /neko login <用户名> <密码>"))?;

                let password = ctx
                    .args
                    .get(1)
                    .ok_or_else(|| anyhow::anyhow!("用法: /neko login <用户名> <密码>"))?;

                tracing::info!(
                    qq = ctx.user_id,
                    username = username.as_str(),
                    "用户登录请求"
                );

                // Call jmcomica login API
                let profile = ctx
                    .app
                    .jm_service
                    .login(username, password)
                    .await
                    .map_err(|e| {
                        anyhow::anyhow!("登录失败：用户名或密码错误\n详情: {e}")
                    })?;

                // Save credentials via UserManager (async, cached)
                ctx.app
                    .user_manager
                    .save(UserConfig {
                        qq_number: ctx.user_id,
                        jm_username: username.clone(),
                        jm_password: password.clone(),
                        login_state: true,
                    })
                    .await?;

                let msg = format!(
                    "✅ 登录成功！\n\
                     用户名: {}\n\
                     UID: {}\n\
                     邮箱: {}\n\
                     等级: {} (Lv.{})\n\
                     金币: {}\n\
                     收藏数: {}",
                    profile.username,
                    profile.uid,
                    profile.email,
                    profile.level_name,
                    profile.level,
                    profile.coin,
                    profile.album_favorites
                );

                Ok(msg)
            })
        }),
    );
}
