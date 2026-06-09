use std::sync::Arc;

use crate::router::{CommandContext, CommandRouter};

pub fn register(router: &mut CommandRouter) {
    router.register(
        "search",
        Arc::new(|ctx: CommandContext| {
            Box::pin(async move {
                let aid_str = ctx
                    .args
                    .get(0)
                    .ok_or_else(|| anyhow::anyhow!("用法: /neko search <aid>"))?;

                let aid: i64 = aid_str
                    .parse()
                    .map_err(|_| anyhow::anyhow!("无效的 AID: {aid_str}，请输入数字"))?;

                tracing::info!(qq = ctx.user_id, aid, "搜索漫画请求");

                // Fetch comic metadata from jmcomica
                let comic = ctx
                    .app
                    .jm_service
                    .get_comic(aid)
                    .await
                    .map_err(|e| anyhow::anyhow!("获取漫画信息失败: {e}"))?;

                // Download cover through jmcomica's proxy (uses img_client with
                // proxy settings from Config). NapCat reads the local file directly
                // — no network access needed on NapCat's side.
                let cover_path = match ctx.app.jm_service.download_cover(aid).await {
                    Ok(path) => path,
                    Err(e) => {
                        tracing::warn!(aid, error = %e, "下载封面失败，将不显示封面");
                        // Fall through — show results without cover
                        let cover_url =
                            format!("https://cdn-msp3.18comic.vip/media/albums/{}.jpg", comic.id);
                        return Ok(format!(
                            "找到了这个nya~\n\
                            📖 {title}\n\
                             🖼️ 封面: {cover_url}\n\
                             ✍️ 作者: {author}\n\
                             🏷️ 标签: {tags}\n\
                             📝 简介: {description}\n\
                             👁️ 浏览: {views} | ❤️ 喜欢: {likes}\n\
                             📅 添加时间: {addtime}\n\
                             📚 章节数: {chapter_count}\n\
                             \n💡 使用 /neko download {aid} 下载此漫画",
                            title = comic.name,
                            author = comic.author.join(", "),
                            tags = comic.tags.join(", "),
                            description = truncate(&comic.description, 200),
                            views = comic.total_views,
                            likes = comic.likes,
                            addtime = comic.addtime,
                            chapter_count = comic.chapter_infos.len(),
                        ));
                    }
                };

                // Build a proper file:// URI with forward slashes (Path::display()
                // produces backslashes on Windows, which breaks the URI).
                let abs_path =
                    std::path::absolute(&cover_path).unwrap_or_else(|_| cover_path.clone());
                let cover_local = abs_path.to_string_lossy().replace('\\', "/");
                let msg = format!(
                    "找到了这个nya~\n\
                    [CQ:image,file=file:///{cover_local}]\n\
                     📖 {title}\n\
                     ✍️ 作者: {author}\n\
                     🏷️ 标签: {tags}\n\
                     📝 简介: {description}\n\
                     👁️ 浏览: {views} | ❤️ 喜欢: {likes}\n\
                     📅 添加时间: {addtime}\n\
                     📚 章节数: {chapter_count}\n\
                     \n💡 使用 /neko download {aid} 下载此漫画",
                    title = comic.name,
                    author = comic.author.join(", "),
                    tags = comic.tags.join(", "),
                    description = truncate(&comic.description, 200),
                    views = comic.total_views,
                    likes = comic.likes,
                    addtime = comic.addtime,
                    chapter_count = comic.chapter_infos.len(),
                );

                Ok(msg)
            })
        }),
    );
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len])
    } else {
        s.to_string()
    }
}
