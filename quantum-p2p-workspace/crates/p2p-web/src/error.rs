//! Error types for P2P Web

use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Error, Debug)]
pub enum WebP2PError {
    #[error("Storage error: {0}")]
    Storage(String),

    #[error("WebRTC error: {0}")]
    WebRTC(String),

    #[error("Signaling error: {0}")]
    Signaling(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Peer not found: {0}")]
    PeerNotFound(String),

    #[error("Connection failed: {0}")]
    ConnectionFailed(String),

    #[error("Browser API not supported: {0}")]
    NotSupported(String),

    #[error("JavaScript error: {0}")]
    JsError(String),
}

impl From<JsValue> for WebP2PError {
    fn from(value: JsValue) -> Self {
        let msg = value
            .as_string()
            .or_else(|| {
                js_sys::Reflect::get(&value, &"message".into())
                    .ok()
                    .and_then(|v| v.as_string())
            })
            .unwrap_or_else(|| format!("{:?}", value));
        WebP2PError::JsError(msg)
    }
}

impl From<serde_json::Error> for WebP2PError {
    fn from(e: serde_json::Error) -> Self {
        WebP2PError::Serialization(e.to_string())
    }
}

impl From<serde_wasm_bindgen::Error> for WebP2PError {
    fn from(e: serde_wasm_bindgen::Error) -> Self {
        WebP2PError::Serialization(e.to_string())
    }
}

impl Into<JsValue> for WebP2PError {
    fn into(self) -> JsValue {
        JsValue::from_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, WebP2PError>;
