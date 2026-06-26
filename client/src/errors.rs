use snafu::prelude::*;
use wasm_bindgen::JsValue;

#[derive(Debug, Snafu)]
pub enum ApplicationError {
    #[snafu(display("WebSys error {}", inner))]
    WebSysError { inner: String },

    #[snafu(display("Closure error: {}", inner))]
    ClosureError { inner: String },
}
pub type ApplicationResult<T> = Result<T, ApplicationError>;

impl From<ApplicationError> for JsValue {
    fn from(e: ApplicationError) -> Self {
        JsValue::from_str(&e.to_string())
    }
}

#[derive(Debug, Clone, Snafu)]
pub enum CryptographyError {
    CryptoError,
}
pub type CryptographyResult<T> = Result<T, CryptographyError>;

#[derive(Debug, Clone, Snafu)]
pub enum WebSocketError {
    #[snafu(display("WebSocket connection error: {}", inner))]
    ConnectionError { inner: String },

    #[snafu(display("WebSocket receive error: {}", inner))]
    ReceiveError { inner: String },

    #[snafu(display("WebSocket send error: {}", inner))]
    SendError { inner: String },    
}
pub type WebSocketResult<T> = Result<T, WebSocketError>;