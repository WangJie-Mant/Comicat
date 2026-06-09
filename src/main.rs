mod bot;
mod commands;
mod context;
mod event;
mod jmcomica;
mod router;
mod services;
mod session;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use anyhow::Result;
use tracing::{error, info, warn};

use bot::dispatcher::ActionDispatcher;
use bot::reader::{IncomingPacket, WsReader};
use bot::writer::WsWriter;
use context::AppContext;
use event::Event;
use jmcomica::config::Config;
use jmcomica::context::Context as JmContext;
use jmcomica::download_manager::DownloadManager;
use jmcomica::jm_client::JmClient;
use router::{Command, CommandContext};
use services::config_service::ConfigService;
use services::jm_service::JmService;
use session::manager::UserManager;

const WS_URL: &str = "ws://127.0.0.1:3001";

#[tokio::main]
async fn main() -> Result<()> {
    // ── Initialize jmcomica ────────────────────────────

    let app_data_dir = PathBuf::from("data");
    std::fs::create_dir_all(&app_data_dir)?;

    let config = Arc::new(parking_lot::RwLock::new(Config::default_from_dir(
        &app_data_dir,
    )));

    let jm_context = JmContext::new_uninit(
        app_data_dir.clone(),
        app_data_dir.clone(),
        config.clone(),
    );

    let jm_client = Arc::new(JmClient::new(jm_context.clone()));
    let download_manager = Arc::new(DownloadManager::new(jm_context.clone()));

    jm_context.init_jm_client(jm_client.clone());
    jm_context.init_download_manager(download_manager.clone());

    if let Err(e) = jmcomica::logger::init(&jm_context) {
        warn!("jmcomica 日志初始化失败: {e}");
    }

    let jm_service = Arc::new(JmService::new(jm_context));

    // ── Initialize services ────────────────────────────

    let config_service = Arc::new(ConfigService::new(
        app_data_dir.join("user_configs"),
    ));

    let user_manager = Arc::new(UserManager::new(
        app_data_dir.join("user_configs"),
    ));

    // ── Connect to NapCat (ONE connection, split into reader + writer) ──

    info!("正在连接 NapCat WebSocket...");

    let (ws_reader, sender, event_rx, last_heartbeat) =
        WsReader::connect(WS_URL).await?;

    let (ws_writer, writer_handle, writer_tx) =
        WsWriter::from_sender(sender);

    let dispatcher = ActionDispatcher::new(writer_tx);

    info!("已连接到 NapCat WebSocket");

    // ── Fetch bot identity ─────────────────────────────

    let bot_identity = match dispatcher
        .call(crate::bot::action::GetLoginInfo::new())
        .await
    {
        Ok(resp) => match resp.data {
            Some(ref data) => {
                info!(
                    bot_uin = data.user_id,
                    bot_nickname = %data.nickname,
                    "已获取 Bot 登录信息"
                );
                (data.user_id, data.nickname.clone())
            }
            None => {
                warn!("get_login_info 返回空 data，使用默认值");
                (0_i64, "Comineko".to_string())
            }
        },
        Err(e) => {
            warn!("获取 Bot 登录信息失败: {e}，使用默认值");
            (0_i64, "Comineko".to_string())
        }
    };

    // ── Build AppContext ───────────────────────────────

    let app = Arc::new(
        AppContext::new(
            dispatcher.clone(),
            writer_handle,
            jm_service,
            config_service,
            user_manager,
            bot_identity.0,
            bot_identity.1,
        )
        .await,
    );

    // ── Spawn writer task ──────────────────────────────

    tokio::spawn(ws_writer.run());

    // ── Spawn heartbeat monitor ────────────────────────

    let hb = last_heartbeat.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            let last = hb.load(Ordering::Relaxed);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            if now.saturating_sub(last) > 120 {
                error!("心跳超时 ({}s 无心跳)，可能需要重连", now - last);
            }
        }
    });

    // ── Main Event Dispatcher Loop ─────────────────────

    info!("Comineko 已就绪，等待消息...");
    run_event_loop(ws_reader, event_rx, app).await
}

/// The event dispatcher runs in the main task.
///
/// It reads packets from the channel (fed by the WsReader task),
/// and dispatches them:
/// - Commands → tokio::spawn (never blocks reading)
/// - Responses → forward to WsWriter's pending map
///
/// The WsReader runs in its own spawned task.
async fn run_event_loop(
    mut reader: WsReader,
    mut event_rx: tokio::sync::mpsc::UnboundedReceiver<IncomingPacket>,
    app: Arc<AppContext>,
) -> Result<()> {
    // Spawn the reader in the background
    let reader_handle = tokio::spawn(async move { reader.run().await });

    // Main loop: read from the event channel, dispatch immediately
    while let Some(packet) = event_rx.recv().await {
        match packet {
            IncomingPacket::Event(event) => {
                handle_event(&app, event);
            }
            IncomingPacket::Response(resp) => {
                if let Some(ref echo) = resp.echo {
                    app.writer_handle.resolve(echo.clone(), resp);
                } else {
                    warn!("收到无 echo 的响应");
                }
            }
        }
    }

    info!("事件通道已关闭");

    // Check if reader task panicked or exited
    match reader_handle.await {
        Ok(Ok(())) => info!("WsReader 正常退出"),
        Ok(Err(e)) => error!("WsReader 错误退出: {e}"),
        Err(join_err) => error!("WsReader panic: {join_err}"),
    }

    Ok(())
}

/// Handle an incoming event. For command messages, spawn a new task.
fn handle_event(app: &Arc<AppContext>, event: Event) {
    match event {
        Event::Message(msg) => {
            if let Some(command) = Command::parse(&msg.raw_message) {
                let cmd_name = command.name.clone();
                let user_id = msg.sender.user_id;
                let group_id = msg.group_id;

                info!(
                    command = %cmd_name,
                    user = user_id,
                    group = group_id,
                    "收到命令"
                );

                let app = app.clone();
                let dispatcher = app.dispatcher.clone();

                // SPAWN — the critical fix: never block the event loop
                tokio::spawn(async move {
                    let ctx = CommandContext {
                        app: app.clone(),
                        group_id,
                        user_id,
                        args: command.args.clone(),
                        raw_message: msg.raw_message.clone(),
                    };

                    // Apply command timeout
                    let result = tokio::time::timeout(
                        Duration::from_secs(30),
                        app.command_router.dispatch(ctx, &command),
                    )
                    .await;

                    let response = match result {
                        Ok(Ok(msg)) => msg,
                        Ok(Err(e)) => format!("❌ 错误: {:#}", e),
                        Err(_) => "⏰ 命令超时 (30s)".to_string(),
                    };

                    // Send response back to group
                    if let Err(e) = dispatcher.send_group_msg(group_id, &response).await {
                        error!(error = %e, "发送回复失败");
                    }
                });
            }
        }

        Event::MetaEvent(meta) => {
            if meta.meta_event_type == "heartbeat" {
                // Already tracked by WsReader
            }
        }

        Event::Unknown => {
            tracing::debug!("未知事件类型");
        }
    }
}
