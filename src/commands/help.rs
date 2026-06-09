use std::sync::Arc;

use crate::router::{CommandContext, CommandRouter};

pub fn register(router: &mut CommandRouter) {
    router.register(
        "help",
        Arc::new(|ctx: CommandContext| {
            Box::pin(async move {
                if ctx.args.is_empty() {
                    return Ok(String::from(
                        r#"🐱 Comineko - JM Comic QQ Bot

可用命令:

/neko login <用户名> <密码>
  登录 JM 账号并保存凭据

/neko search <aid>
  搜索漫画信息（封面 + 详情）

/neko download <aid>
  下载漫画并上传 PDF 到群文件

/neko help
  显示此帮助信息

示例:
  /neko search 468984
  /neko download 468984"#,
                    ));
                }

                match ctx.args[0].as_str() {
                    "login" => Ok(String::from(
                        "/neko login <用户名> <密码>\n\n\
                         登录你的 JM 账号。\n\
                         凭据会保存在本地，仅你本人可用。\n\n\
                         示例: /neko login myuser mypassword",
                    )),

                    "search" => Ok(String::from(
                        "/neko search <aid>\n\n\
                         通过漫画 ID 搜索漫画信息。\n\
                         返回封面图、标题、作者、标签、简介等。\n\n\
                         示例: /neko search 468984",
                    )),

                    "download" => Ok(String::from(
                        "/neko download <aid>\n\n\
                         下载指定漫画的所有章节，\n\
                         导出为 PDF 并上传到当前群文件。\n\n\
                         需要先登录: /neko login <用户名> <密码>\n\n\
                         示例: /neko download 468984",
                    )),

                    _ => Ok(format!(
                        "未找到命令 /neko {}\n输入 /neko help 查看所有可用命令",
                        ctx.args[0]
                    )),
                }
            })
        }),
    );
}
