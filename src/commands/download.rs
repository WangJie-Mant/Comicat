use std::sync::Arc;

use crate::router::{CommandContext, CommandRouter};

pub fn register(router: &mut CommandRouter) {
    router.register(
        "download",
        Arc::new(|ctx: CommandContext| {
            Box::pin(async move {
                let aid_str = ctx
                    .args
                    .get(0)
                    .ok_or_else(|| anyhow::anyhow!("用法: /neko download <aid>"))?;

                let aid: i64 = aid_str
                    .parse()
                    .map_err(|_| anyhow::anyhow!("无效的 AID: {aid_str}，请输入数字"))?;

                // Quick async checks — no blocking I/O
                let user_config = ctx.app.user_manager.get(ctx.user_id).await?;

                if !user_config.login_state {
                    return Err(anyhow::anyhow!(
                        "❌ 请先登录nya！\n使用 /neko login <用户名> <密码>"
                    ));
                }

                tracing::info!(qq = ctx.user_id, aid, "下载漫画请求");

                // Get comic info quickly for the acknowledgment
                let comic = ctx
                    .app
                    .jm_service
                    .get_comic(aid)
                    .await
                    .map_err(|e| anyhow::anyhow!("获取漫画信息失败: {e}"))?;

                let comic_title = comic.name.clone();
                let chapter_count = comic.chapter_infos.len();

                // ── SPAWN background task ──────────────────────
                // The download + PDF generation may take MINUTES.
                let app = ctx.app.clone();
                let group_id = ctx.group_id;
                let title_for_bg = comic_title.clone();

                tokio::spawn(async move {
                    // Step 1: Download + export PDF
                    match app.download_service.download_and_export_pdf(aid).await {
                        Ok(pdf_path) => {
                            let path_str = pdf_path.to_string_lossy().to_string();

                            // Step 2: Send result as merged-forward chat record
                            // (file is embedded via file:// protocol in the forward node)
                            if let Err(e) = app
                                .forward_service
                                .send_download_result(group_id, &path_str, &title_for_bg)
                                .await
                            {
                                tracing::error!(
                                    error = %e,
                                    group_id,
                                    title = %title_for_bg,
                                    "发送下载结果转发消息失败"
                                );

                                // Fall back to plain text notification
                                let _ = app
                                    .dispatcher
                                    .send_group_msg(
                                        group_id,
                                        &format!(
                                            "✅ 下载完成nya！\n\
                                             {title}\n\
                                             PDF 已生成，但转发消息发送失败: {e}",
                                            title = title_for_bg,
                                        ),
                                    )
                                    .await;
                            }
                        }
                        Err(e) => {
                            let _ = app
                                .forward_service
                                .send_download_failure(
                                    group_id,
                                    &title_for_bg,
                                    &format!("{:#}", e),
                                )
                                .await;
                        }
                    }
                });

                // Return acknowledgment immediately — the event loop is FREE
                Ok(format!(
                    "⏳ 开始下载nya: {title}\n\
                     章节数: {count}\n\
                     稍等一下nya~",
                    title = comic_title,
                    count = chapter_count
                ))
            })
        }),
    );
}
