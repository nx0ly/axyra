use crate::errors::{WebSocketError, WebSocketResult};
use futures::{
    SinkExt, StreamExt, TryFutureExt,
    stream::{SplitSink, SplitStream},
};
use gloo_net::websocket::Message;
use shared::Messages;

pub struct Socket {
    pub writer: SplitSink<gloo_net::websocket::futures::WebSocket, Message>,
    pub reader: SplitStream<gloo_net::websocket::futures::WebSocket>,
}

impl Socket {
    pub fn new(url: &str) -> WebSocketResult<Self> {
        let ws = gloo_net::websocket::futures::WebSocket::open(url).map_err(|e| {
            WebSocketError::ConnectionError {
                inner: e.to_string(),
            }
        })?;

        let (writer, reader) = ws.split();

        Ok(Self { writer, reader })
    }

    pub async fn send(&mut self, message: Messages) -> WebSocketResult<()> {
        self.writer
            .send(Message::Bytes(bitcode::encode(&message)))
            .map_err(|e| WebSocketError::SendError {
                inner: e.to_string(),
            })
            .await
            .unwrap();
        Ok(())
    }

    pub async fn receive(&mut self) -> WebSocketResult<Message> {
        self
            .reader
            .next()
            .await
            .ok_or(WebSocketError::ReceiveError {
                inner: "Stream closed".to_string(),
            })?
            .map_err(|e| WebSocketError::ReceiveError {
                inner: e.to_string(),
            })
    }

    pub async fn on_open() {}
}
