use futures_util::StreamExt;
use tokio_tungstenite::tungstenite::Message;

pub async fn main_loop<F, Fut>(
    mut ws_stream: tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>,
    handler: F,
) where
    F: Fn(crate::event::Event) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = ()> + Send,
{
    while let Some(msg) = ws_stream.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                if let Ok(event) = serde_json::from_str::<crate::event::Event>(&text) {
                    handler(event).await;
                } else {
                    tracing::warn!("无法解析事件: {}", text);
                }
            }
            Ok(Message::Binary(_)) => {
                tracing::warn!("收到二进制消息，已忽略");
            }
            Ok(Message::Ping(_)) | Ok(Message::Pong(_)) => {}
            Ok(Message::Close(_)) => {
                tracing::info!("连接已关闭");
                break;
            }
            Err(e) => {
                tracing::error!("WebSocket 错误: {}", e);
                break;
            }
        }
    }
}
