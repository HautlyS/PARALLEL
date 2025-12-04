//! P2P Web - WebAssembly P2P implementation for browsers
//! 
//! This crate provides a browser-compatible P2P implementation using:
//! - WebRTC for peer-to-peer connections
//! - OPFS (Origin Private File System) for persistent storage
//! - IndexedDB for metadata and peer information
//! - BroadcastChannel for cross-tab communication

pub mod error;
pub mod storage;
pub mod webrtc;
pub mod signaling;
pub mod node;

use wasm_bindgen::prelude::*;

pub use error::{WebP2PError, Result};
pub use storage::{OpfsStorage, FileMetadata};
pub use webrtc::{WebRtcTransport, WebRtcPeer, P2PMessage, SignalingMessage};
pub use signaling::{SignalingClient, LocalSignaling};
pub use node::{WebP2PNode, WebNodeConfig, WebNodeInfo, WebPeerInfo};

/// Log to browser console
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
    #[wasm_bindgen(js_namespace = console)]
    fn error(s: &str);
}

/// Initialize the P2P web module
#[wasm_bindgen(start)]
pub fn init() {
    // Set panic hook for better error messages
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
    
    log("[P2P-Web] Module initialized");
}

macro_rules! console_log {
    ($($t:tt)*) => (crate::log(&format_args!($($t)*).to_string()))
}

macro_rules! console_error {
    ($($t:tt)*) => (crate::error(&format_args!($($t)*).to_string()))
}

pub(crate) use console_log;
#[allow(unused)]
pub(crate) use console_error;

/// Check if OPFS is supported in this browser
#[wasm_bindgen]
pub fn is_opfs_supported() -> bool {
    OpfsStorage::is_supported()
}

/// Generate a random node ID
#[wasm_bindgen]
pub fn generate_node_id() -> String {
    let mut bytes = [0u8; 32];
    for b in &mut bytes {
        *b = (js_sys::Math::random() * 256.0) as u8;
    }
    hex::encode(bytes)
}

/// Hash data using BLAKE3
#[wasm_bindgen]
pub fn hash_data(data: &[u8]) -> String {
    blake3::hash(data).to_hex().to_string()
}
