//! WebRTC transport layer for browser P2P connections
//! 
//! Provides peer-to-peer data channels using WebRTC, which works in all modern browsers
//! including mobile browsers like Android Chrome.

use crate::{console_log, console_error, error::*, Result};
use js_sys::{Array, Object, Promise, Reflect};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    MessageEvent, RtcConfiguration, RtcDataChannel, RtcDataChannelEvent,
    RtcDataChannelInit, RtcIceCandidate, RtcIceCandidateInit, RtcPeerConnection,
    RtcSessionDescription, RtcSessionDescriptionInit, RtcSdpType,
};

/// WebRTC connection state
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ConnectionState {
    New,
    Connecting,
    Connected,
    Disconnected,
    Failed,
    Closed,
}

/// Signaling message types
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SignalingMessage {
    Offer { sdp: String, from: String },
    Answer { sdp: String, from: String },
    IceCandidate { candidate: String, sdp_mid: Option<String>, sdp_m_line_index: Option<u16>, from: String },
    PeerJoined { peer_id: String },
    PeerLeft { peer_id: String },
}

/// P2P data message
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum P2PMessage {
    /// Request file metadata
    FileRequest { hash: String },
    /// File metadata response
    FileMetadata { hash: String, name: String, size: u64, mime_type: Option<String> },
    /// File chunk
    FileChunk { hash: String, offset: u64, data: Vec<u8>, is_last: bool },
    /// Sync request - ask for file list
    SyncRequest { since: u64 },
    /// Sync response - list of files
    SyncResponse { files: Vec<FileSyncInfo> },
    /// Ping for latency measurement
    Ping { timestamp: u64 },
    /// Pong response
    Pong { timestamp: u64, received_at: u64 },
    /// Text message
    Text { content: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileSyncInfo {
    pub hash: String,
    pub name: String,
    pub size: u64,
    pub modified_at: u64,
}

/// WebRTC peer connection wrapper
pub struct WebRtcPeer {
    pub peer_id: String,
    connection: RtcPeerConnection,
    data_channel: Option<RtcDataChannel>,
    state: ConnectionState,
    pending_ice_candidates: Vec<RtcIceCandidateInit>,
    on_message: Option<js_sys::Function>,
}

impl WebRtcPeer {
    /// Create a new WebRTC peer connection
    pub fn new(peer_id: &str, ice_servers: &[String]) -> Result<Self> {
        let config = RtcConfiguration::new();
        
        // Set up ICE servers
        let servers = Array::new();
        for url in ice_servers {
            let server = Object::new();
            let urls = Array::new();
            urls.push(&url.into());
            Reflect::set(&server, &"urls".into(), &urls)?;
            servers.push(&server);
        }
        config.set_ice_servers(&servers);

        let connection = RtcPeerConnection::new_with_configuration(&config)?;

        console_log!("[WebRTC] Created peer connection for: {}", peer_id);

        Ok(WebRtcPeer {
            peer_id: peer_id.to_string(),
            connection,
            data_channel: None,
            state: ConnectionState::New,
            pending_ice_candidates: Vec::new(),
            on_message: None,
        })
    }

    /// Create an offer (initiator)
    pub async fn create_offer(&mut self) -> Result<String> {
        // Create data channel first (initiator creates it)
        let dc_init = RtcDataChannelInit::new();
        dc_init.set_ordered(true);
        
        let data_channel = self.connection.create_data_channel_with_data_channel_dict(
            "p2p-data",
            &dc_init,
        );
        self.setup_data_channel(&data_channel)?;
        self.data_channel = Some(data_channel);

        // Create offer
        let offer = JsFuture::from(self.connection.create_offer()).await?;
        let offer: RtcSessionDescription = offer.dyn_into()?;
        
        // Set local description
        let mut desc_init = RtcSessionDescriptionInit::new(RtcSdpType::Offer);
        desc_init.sdp(&offer.sdp());
        JsFuture::from(self.connection.set_local_description(&desc_init)).await?;

        self.state = ConnectionState::Connecting;
        console_log!("[WebRTC] Created offer for: {}", self.peer_id);

        Ok(offer.sdp())
    }

    /// Handle an incoming offer and create answer (responder)
    pub async fn handle_offer(&mut self, sdp: &str) -> Result<String> {
        // Set remote description
        let mut desc_init = RtcSessionDescriptionInit::new(RtcSdpType::Offer);
        desc_init.sdp(sdp);
        JsFuture::from(self.connection.set_remote_description(&desc_init)).await?;

        // Process pending ICE candidates
        for candidate in self.pending_ice_candidates.drain(..) {
            let ice = RtcIceCandidate::new(&candidate)?;
            JsFuture::from(self.connection.add_ice_candidate_with_opt_rtc_ice_candidate(Some(&ice))).await?;
        }

        // Create answer
        let answer = JsFuture::from(self.connection.create_answer()).await?;
        let answer: RtcSessionDescription = answer.dyn_into()?;

        // Set local description
        let mut desc_init = RtcSessionDescriptionInit::new(RtcSdpType::Answer);
        desc_init.sdp(&answer.sdp());
        JsFuture::from(self.connection.set_local_description(&desc_init)).await?;

        self.state = ConnectionState::Connecting;
        console_log!("[WebRTC] Created answer for: {}", self.peer_id);

        Ok(answer.sdp())
    }

    /// Handle an incoming answer
    pub async fn handle_answer(&mut self, sdp: &str) -> Result<()> {
        let mut desc_init = RtcSessionDescriptionInit::new(RtcSdpType::Answer);
        desc_init.sdp(sdp);
        JsFuture::from(self.connection.set_remote_description(&desc_init)).await?;

        // Process pending ICE candidates
        for candidate in self.pending_ice_candidates.drain(..) {
            let ice = RtcIceCandidate::new(&candidate)?;
            JsFuture::from(self.connection.add_ice_candidate_with_opt_rtc_ice_candidate(Some(&ice))).await?;
        }

        console_log!("[WebRTC] Handled answer from: {}", self.peer_id);
        Ok(())
    }

    /// Add ICE candidate
    pub async fn add_ice_candidate(
        &mut self,
        candidate: &str,
        sdp_mid: Option<&str>,
        sdp_m_line_index: Option<u16>,
    ) -> Result<()> {
        let mut init = RtcIceCandidateInit::new(candidate);
        if let Some(mid) = sdp_mid {
            init.sdp_mid(Some(mid));
        }
        if let Some(index) = sdp_m_line_index {
            init.sdp_m_line_index(Some(index));
        }

        // If remote description not set yet, queue the candidate
        if self.connection.remote_description().is_none() {
            self.pending_ice_candidates.push(init);
            return Ok(());
        }

        let ice = RtcIceCandidate::new(&init)?;
        JsFuture::from(self.connection.add_ice_candidate_with_opt_rtc_ice_candidate(Some(&ice))).await?;

        Ok(())
    }

    /// Send a message through the data channel
    pub fn send(&self, message: &P2PMessage) -> Result<()> {
        let channel = self.data_channel.as_ref()
            .ok_or(WebP2PError::ConnectionFailed("No data channel".into()))?;

        let json = serde_json::to_string(message)?;
        channel.send_with_str(&json)?;

        Ok(())
    }

    /// Send raw bytes through the data channel
    pub fn send_bytes(&self, data: &[u8]) -> Result<()> {
        let channel = self.data_channel.as_ref()
            .ok_or(WebP2PError::ConnectionFailed("No data channel".into()))?;

        let array = js_sys::Uint8Array::from(data);
        channel.send_with_array_buffer(&array.buffer())?;

        Ok(())
    }

    /// Set message handler
    pub fn set_on_message(&mut self, callback: js_sys::Function) {
        self.on_message = Some(callback);
    }

    /// Get connection state
    pub fn state(&self) -> &ConnectionState {
        &self.state
    }

    /// Close the connection
    pub fn close(&mut self) {
        if let Some(dc) = &self.data_channel {
            dc.close();
        }
        self.connection.close();
        self.state = ConnectionState::Closed;
        console_log!("[WebRTC] Closed connection to: {}", self.peer_id);
    }

    /// Set up event handlers for data channel
    fn setup_data_channel(&self, channel: &RtcDataChannel) -> Result<()> {
        let peer_id = self.peer_id.clone();
        
        // On open
        let peer_id_open = peer_id.clone();
        let on_open = Closure::wrap(Box::new(move |_: web_sys::Event| {
            console_log!("[WebRTC] Data channel opened with: {}", peer_id_open);
        }) as Box<dyn FnMut(_)>);
        channel.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        on_open.forget();

        // On close
        let peer_id_close = peer_id.clone();
        let on_close = Closure::wrap(Box::new(move |_: web_sys::Event| {
            console_log!("[WebRTC] Data channel closed with: {}", peer_id_close);
        }) as Box<dyn FnMut(_)>);
        channel.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        on_close.forget();

        // On error
        let peer_id_error = peer_id.clone();
        let on_error = Closure::wrap(Box::new(move |e: web_sys::Event| {
            console_error!("[WebRTC] Data channel error with {}: {:?}", peer_id_error, e);
        }) as Box<dyn FnMut(_)>);
        channel.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        on_error.forget();

        Ok(())
    }

    /// Set up ICE candidate handler
    pub fn set_on_ice_candidate<F>(&self, callback: F) -> Result<()>
    where
        F: Fn(String, Option<String>, Option<u16>) + 'static,
    {
        let closure = Closure::wrap(Box::new(move |event: web_sys::RtcPeerConnectionIceEvent| {
            if let Some(candidate) = event.candidate() {
                callback(
                    candidate.candidate(),
                    candidate.sdp_mid(),
                    candidate.sdp_m_line_index(),
                );
            }
        }) as Box<dyn FnMut(_)>);

        self.connection.set_onicecandidate(Some(closure.as_ref().unchecked_ref()));
        closure.forget();

        Ok(())
    }

    /// Set up data channel handler (for responder)
    pub fn set_on_data_channel<F>(&mut self, callback: F) -> Result<()>
    where
        F: Fn(RtcDataChannel) + 'static,
    {
        let closure = Closure::wrap(Box::new(move |event: RtcDataChannelEvent| {
            let channel = event.channel();
            callback(channel);
        }) as Box<dyn FnMut(_)>);

        self.connection.set_ondatachannel(Some(closure.as_ref().unchecked_ref()));
        closure.forget();

        Ok(())
    }
}

/// WebRTC transport manager
#[wasm_bindgen]
pub struct WebRtcTransport {
    local_id: String,
    peers: HashMap<String, WebRtcPeer>,
    ice_servers: Vec<String>,
}

#[wasm_bindgen]
impl WebRtcTransport {
    /// Create a new WebRTC transport
    #[wasm_bindgen(constructor)]
    pub fn new(local_id: &str) -> Self {
        // Default STUN/TURN servers
        let ice_servers = vec![
            "stun:stun.l.google.com:19302".to_string(),
            "stun:stun1.l.google.com:19302".to_string(),
            "stun:stun2.l.google.com:19302".to_string(),
        ];

        console_log!("[WebRTC] Transport created with ID: {}", local_id);

        WebRtcTransport {
            local_id: local_id.to_string(),
            peers: HashMap::new(),
            ice_servers,
        }
    }

    /// Add custom ICE server
    #[wasm_bindgen]
    pub fn add_ice_server(&mut self, url: &str) {
        self.ice_servers.push(url.to_string());
    }

    /// Get local ID
    #[wasm_bindgen]
    pub fn local_id(&self) -> String {
        self.local_id.clone()
    }

    /// Get connected peer count
    #[wasm_bindgen]
    pub fn peer_count(&self) -> usize {
        self.peers.values()
            .filter(|p| *p.state() == ConnectionState::Connected)
            .count()
    }

    /// Check if connected to a peer
    #[wasm_bindgen]
    pub fn is_connected(&self, peer_id: &str) -> bool {
        self.peers.get(peer_id)
            .map(|p| *p.state() == ConnectionState::Connected)
            .unwrap_or(false)
    }

    /// Get list of connected peers
    #[wasm_bindgen]
    pub fn connected_peers(&self) -> JsValue {
        let peers: Vec<String> = self.peers.iter()
            .filter(|(_, p)| *p.state() == ConnectionState::Connected)
            .map(|(id, _)| id.clone())
            .collect();
        serde_wasm_bindgen::to_value(&peers).unwrap_or(JsValue::NULL)
    }
}

impl WebRtcTransport {
    /// Initiate connection to a peer
    pub async fn connect(&mut self, peer_id: &str) -> Result<String> {
        let mut peer = WebRtcPeer::new(peer_id, &self.ice_servers)?;
        let offer = peer.create_offer().await?;
        self.peers.insert(peer_id.to_string(), peer);
        Ok(offer)
    }

    /// Handle incoming offer
    pub async fn handle_offer(&mut self, peer_id: &str, sdp: &str) -> Result<String> {
        let mut peer = WebRtcPeer::new(peer_id, &self.ice_servers)?;
        let answer = peer.handle_offer(sdp).await?;
        self.peers.insert(peer_id.to_string(), peer);
        Ok(answer)
    }

    /// Handle incoming answer
    pub async fn handle_answer(&mut self, peer_id: &str, sdp: &str) -> Result<()> {
        let peer = self.peers.get_mut(peer_id)
            .ok_or(WebP2PError::PeerNotFound(peer_id.into()))?;
        peer.handle_answer(sdp).await
    }

    /// Add ICE candidate
    pub async fn add_ice_candidate(
        &mut self,
        peer_id: &str,
        candidate: &str,
        sdp_mid: Option<&str>,
        sdp_m_line_index: Option<u16>,
    ) -> Result<()> {
        let peer = self.peers.get_mut(peer_id)
            .ok_or(WebP2PError::PeerNotFound(peer_id.into()))?;
        peer.add_ice_candidate(candidate, sdp_mid, sdp_m_line_index).await
    }

    /// Send message to peer
    pub fn send(&self, peer_id: &str, message: &P2PMessage) -> Result<()> {
        let peer = self.peers.get(peer_id)
            .ok_or(WebP2PError::PeerNotFound(peer_id.into()))?;
        peer.send(message)
    }

    /// Broadcast message to all connected peers
    pub fn broadcast(&self, message: &P2PMessage) -> Result<()> {
        for peer in self.peers.values() {
            if *peer.state() == ConnectionState::Connected {
                let _ = peer.send(message);
            }
        }
        Ok(())
    }

    /// Disconnect from peer
    pub fn disconnect(&mut self, peer_id: &str) {
        if let Some(mut peer) = self.peers.remove(peer_id) {
            peer.close();
        }
    }

    /// Disconnect from all peers
    pub fn disconnect_all(&mut self) {
        for (_, mut peer) in self.peers.drain() {
            peer.close();
        }
    }

    /// Get peer
    pub fn get_peer(&self, peer_id: &str) -> Option<&WebRtcPeer> {
        self.peers.get(peer_id)
    }

    /// Get peer mut
    pub fn get_peer_mut(&mut self, peer_id: &str) -> Option<&mut WebRtcPeer> {
        self.peers.get_mut(peer_id)
    }
}
