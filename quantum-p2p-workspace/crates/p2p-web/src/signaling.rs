//! Signaling server client for WebRTC connection establishment
//! 
//! Uses WebSocket to exchange SDP offers/answers and ICE candidates.
//! Also supports BroadcastChannel for same-origin tab communication.

use crate::{console_log, console_error, error::*, webrtc::SignalingMessage, Result};
use js_sys::{Array, Object, Promise, Reflect};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{BroadcastChannel, MessageEvent, WebSocket};

/// Signaling client for WebRTC
#[wasm_bindgen]
pub struct SignalingClient {
    local_id: String,
    websocket: Option<WebSocket>,
    broadcast_channel: Option<BroadcastChannel>,
    message_queue: VecDeque<SignalingMessage>,
    on_message_callback: Option<js_sys::Function>,
    connected: bool,
}

#[wasm_bindgen]
impl SignalingClient {
    /// Create a new signaling client
    #[wasm_bindgen(constructor)]
    pub fn new(local_id: &str) -> Self {
        SignalingClient {
            local_id: local_id.to_string(),
            websocket: None,
            broadcast_channel: None,
            message_queue: VecDeque::new(),
            on_message_callback: None,
            connected: false,
        }
    }

    /// Connect to a WebSocket signaling server
    #[wasm_bindgen]
    pub async fn connect_websocket(&mut self, url: &str) -> Result<()> {
        let ws = WebSocket::new(url)?;
        ws.set_binary_type(web_sys::BinaryType::Arraybuffer);

        let (tx, rx) = async_channel::bounded::<std::result::Result<(), String>>(1);

        // On open
        let tx_open = tx.clone();
        let local_id = self.local_id.clone();
        let on_open = Closure::wrap(Box::new(move |_: web_sys::Event| {
            console_log!("[Signaling] WebSocket connected");
            // Send join message
            let join_msg = serde_json::json!({
                "type": "join",
                "peer_id": local_id
            });
            // Note: We'd send this through the websocket
            let _ = tx_open.try_send(Ok(()));
        }) as Box<dyn FnMut(_)>);
        ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        on_open.forget();

        // On error
        let tx_error = tx.clone();
        let on_error = Closure::wrap(Box::new(move |e: web_sys::ErrorEvent| {
            console_error!("[Signaling] WebSocket error: {:?}", e.message());
            let _ = tx_error.try_send(Err(e.message()));
        }) as Box<dyn FnMut(_)>);
        ws.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        on_error.forget();

        // On message
        let on_message = Closure::wrap(Box::new(move |e: MessageEvent| {
            if let Some(text) = e.data().as_string() {
                console_log!("[Signaling] Received: {}", text);
                // Parse and handle message
            }
        }) as Box<dyn FnMut(_)>);
        ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();

        // On close
        let on_close = Closure::wrap(Box::new(move |_: web_sys::CloseEvent| {
            console_log!("[Signaling] WebSocket closed");
        }) as Box<dyn FnMut(_)>);
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        on_close.forget();

        // Wait for connection
        rx.recv().await
            .map_err(|_| WebP2PError::Signaling("Channel closed".into()))?
            .map_err(|e| WebP2PError::Signaling(e))?;

        self.websocket = Some(ws);
        self.connected = true;

        Ok(())
    }

    /// Set up BroadcastChannel for same-origin communication
    #[wasm_bindgen]
    pub fn setup_broadcast_channel(&mut self, channel_name: &str) -> Result<()> {
        let channel = BroadcastChannel::new(channel_name)?;

        let local_id = self.local_id.clone();
        let on_message = Closure::wrap(Box::new(move |e: MessageEvent| {
            if let Some(text) = e.data().as_string() {
                // Parse message
                if let Ok(msg) = serde_json::from_str::<SignalingMessage>(&text) {
                    // Check if message is for us (not from us)
                    let from = match &msg {
                        SignalingMessage::Offer { from, .. } => from,
                        SignalingMessage::Answer { from, .. } => from,
                        SignalingMessage::IceCandidate { from, .. } => from,
                        SignalingMessage::PeerJoined { peer_id } => peer_id,
                        SignalingMessage::PeerLeft { peer_id } => peer_id,
                    };
                    if from != &local_id {
                        console_log!("[Signaling] BroadcastChannel message from: {}", from);
                    }
                }
            }
        }) as Box<dyn FnMut(_)>);

        channel.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();

        self.broadcast_channel = Some(channel);
        console_log!("[Signaling] BroadcastChannel set up: {}", channel_name);

        Ok(())
    }

    /// Send signaling message
    #[wasm_bindgen]
    pub fn send(&self, message: JsValue) -> Result<()> {
        let msg: SignalingMessage = serde_wasm_bindgen::from_value(message)?;
        self.send_message(&msg)
    }

    /// Send offer to peer
    #[wasm_bindgen]
    pub fn send_offer(&self, to_peer: &str, sdp: &str) -> Result<()> {
        let msg = SignalingMessage::Offer {
            sdp: sdp.to_string(),
            from: self.local_id.clone(),
        };
        self.send_message(&msg)
    }

    /// Send answer to peer
    #[wasm_bindgen]
    pub fn send_answer(&self, to_peer: &str, sdp: &str) -> Result<()> {
        let msg = SignalingMessage::Answer {
            sdp: sdp.to_string(),
            from: self.local_id.clone(),
        };
        self.send_message(&msg)
    }

    /// Send ICE candidate
    #[wasm_bindgen]
    pub fn send_ice_candidate(
        &self,
        to_peer: &str,
        candidate: &str,
        sdp_mid: Option<String>,
        sdp_m_line_index: Option<u16>,
    ) -> Result<()> {
        let msg = SignalingMessage::IceCandidate {
            candidate: candidate.to_string(),
            sdp_mid,
            sdp_m_line_index,
            from: self.local_id.clone(),
        };
        self.send_message(&msg)
    }

    /// Set message callback
    #[wasm_bindgen]
    pub fn set_on_message(&mut self, callback: js_sys::Function) {
        self.on_message_callback = Some(callback);
    }

    /// Check if connected
    #[wasm_bindgen]
    pub fn is_connected(&self) -> bool {
        self.connected || self.broadcast_channel.is_some()
    }

    /// Close connections
    #[wasm_bindgen]
    pub fn close(&mut self) {
        if let Some(ws) = self.websocket.take() {
            ws.close().ok();
        }
        if let Some(bc) = self.broadcast_channel.take() {
            bc.close();
        }
        self.connected = false;
    }
}

impl SignalingClient {
    fn send_message(&self, msg: &SignalingMessage) -> Result<()> {
        let json = serde_json::to_string(msg)?;

        // Try WebSocket first
        if let Some(ws) = &self.websocket {
            if ws.ready_state() == WebSocket::OPEN {
                ws.send_with_str(&json)?;
                return Ok(());
            }
        }

        // Fall back to BroadcastChannel
        if let Some(bc) = &self.broadcast_channel {
            bc.post_message(&json.into())?;
            return Ok(());
        }

        Err(WebP2PError::Signaling("No signaling channel available".into()))
    }
}

/// Simple in-memory signaling for local testing
#[wasm_bindgen]
pub struct LocalSignaling {
    channel: BroadcastChannel,
    local_id: String,
}

#[wasm_bindgen]
impl LocalSignaling {
    /// Create local signaling using BroadcastChannel
    #[wasm_bindgen(constructor)]
    pub fn new(local_id: &str, room: &str) -> Result<LocalSignaling> {
        let channel_name = format!("p2p-signaling-{}", room);
        let channel = BroadcastChannel::new(&channel_name)?;

        console_log!("[LocalSignaling] Created for room: {}", room);

        Ok(LocalSignaling {
            channel,
            local_id: local_id.to_string(),
        })
    }

    /// Announce presence
    #[wasm_bindgen]
    pub fn announce(&self) -> Result<()> {
        let msg = SignalingMessage::PeerJoined {
            peer_id: self.local_id.clone(),
        };
        let json = serde_json::to_string(&msg)?;
        self.channel.post_message(&json.into())?;
        Ok(())
    }

    /// Send message
    #[wasm_bindgen]
    pub fn send(&self, message: &str) -> Result<()> {
        self.channel.post_message(&message.into())?;
        Ok(())
    }

    /// Set message handler
    #[wasm_bindgen]
    pub fn on_message(&self, callback: js_sys::Function) {
        let local_id = self.local_id.clone();
        let closure = Closure::wrap(Box::new(move |e: MessageEvent| {
            if let Some(text) = e.data().as_string() {
                // Don't process our own messages
                if let Ok(msg) = serde_json::from_str::<SignalingMessage>(&text) {
                    let from = match &msg {
                        SignalingMessage::Offer { from, .. } => from,
                        SignalingMessage::Answer { from, .. } => from,
                        SignalingMessage::IceCandidate { from, .. } => from,
                        SignalingMessage::PeerJoined { peer_id } => peer_id,
                        SignalingMessage::PeerLeft { peer_id } => peer_id,
                    };
                    if from != &local_id {
                        let _ = callback.call1(&JsValue::NULL, &text.into());
                    }
                }
            }
        }) as Box<dyn FnMut(_)>);

        self.channel.set_onmessage(Some(closure.as_ref().unchecked_ref()));
        closure.forget();
    }

    /// Close
    #[wasm_bindgen]
    pub fn close(&self) {
        let msg = SignalingMessage::PeerLeft {
            peer_id: self.local_id.clone(),
        };
        if let Ok(json) = serde_json::to_string(&msg) {
            let _ = self.channel.post_message(&json.into());
        }
        self.channel.close();
    }
}
