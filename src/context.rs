use futures_util::stream::SplitSink;
use std::sync::Arc;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::Message};

use crate::jmcomica::context::Context as JmContext;

pub struct Context {
    pub jm_context: Arc<JmContext>,
    pub bot: Arc<NapCatHandle>,
}

pub struct NapCatHandle {
    sender: tokio::sync::Mutex<
        SplitSink<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>, Message>,
    >,
}
