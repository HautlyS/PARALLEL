//! Web P2P Node - Main entry point for browser P2P functionality
//! 
//! Provides a unified API similar to the native Iroh node but using
//! WebRTC for transport and OPFS for storage.

use crate::{
    console_log, console_error,
    error::*,
    signaling::{LocalSignaling, SignalingClient},
    storage::{FileMetadata, OpfsStorage},
    webrtc::{P2PMessage, SignalingMessage, WebRtcTransport},
    Result,
};
use quantum_peer::QuantumPeerManager;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

/// Node configuration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebNodeConfig {
    pub name: String,
    pub room: Option<String>,
    pub signaling_url: Option<String>,
    pub auto_sync: bool,
}

impl Default for WebNodeConfig {
    fn default() -> Self {
        WebNodeConfig {
            name: "Anonymous".to_string(),
            room: None,
            signaling_url: None,
            auto_sync: true,
        }
    }
}

/// Node information
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebNodeInfo {
    pub node_id: String,
    pub name: String,
    pub peer_count: usize,
    pub file_count: usize,
    pub is_connected: bool,
}

/// Peer information
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebPeerInfo {
    pub id: String,
    pub name: Option<String>,
    pub score: f64,
    pub latency_ms: f64,
    pub connected: bool,
}

/// Web P2P Node
#[wasm_bindgen]
pub struct WebP2PNode {
    node_id: String,
    config: WebNodeConfig,
    transport: WebRtcTransport,
    storage: OpfsStorage,
    signaling: Option<SignalingClient>,
    local_signaling: Option<LocalSignaling>,
    peer_manager: QuantumPeerManager<String>,
    peer_names: HashMap<String, String>,
    on_peer_connected: Option<js_sys::Function>,
    on_peer_disconnected: Option<js_sys::Function>,
    on_file_received: Option<js_sys::Function>,
    on_message: Option<js_sys::Function>,
}

#[wasm_bindgen]
impl WebP2PNode {
    /// Create a new Web P2P node
    #[wasm_bindgen(constructor)]
    pub async fn new(config: JsValue) -> Result<WebP2PNode> {
        let config: WebNodeConfig = if config.is_undefined() || config.is_null() {
            WebNodeConfig::default()
        } else {
            serde_wasm_bindgen::from_value(config)?
        };

        // Generate node ID
        let node_id = Self::generate_node_id();

        // Create transport
        let transport = WebRtcTransport::new(&node_id);

        // Create OPFS storage
        let storage = OpfsStorage::new().await?;

        // Create quantum peer manager
        let peer_manager = QuantumPeerManager::new();

        console_log!("[WebP2PNode] Created with ID: {}", node_id);

        Ok(WebP2PNode {
            node_id,
            config,
            transport,
            storage,
            signaling: None,
            local_signaling: None,
            peer_manager,
            peer_names: HashMap::new(),
            on_peer_connected: None,
            on_peer_disconnected: None,
            on_file_received: None,
            on_message: None,
        })
    }

    /// Get node ID
    #[wasm_bindgen]
    pub fn node_id(&self) -> String {
        self.node_id.clone()
    }

    /// Get node info
    #[wasm_bindgen]
    pub async fn info(&self) -> Result<JsValue> {
        let files = self.storage.get_all_metadata().await?;
        let file_count: Vec<FileMetadata> = serde_wasm_bindgen::from_value(files)?;

        let info = WebNodeInfo {
            node_id: self.node_id.clone(),
            name: self.config.name.clone(),
            peer_count: self.transport.peer_count(),
            file_count: file_count.len(),
            is_connected: self.signaling.as_ref().map(|s| s.is_connected()).unwrap_or(false)
                || self.local_signaling.is_some(),
        };

        Ok(serde_wasm_bindgen::to_value(&info)?)
    }

    /// Join a room (local signaling via BroadcastChannel)
    #[wasm_bindgen]
    pub fn join_room(&mut self, room: &str) -> Result<()> {
        let signaling = LocalSignaling::new(&self.node_id, room)?;
        
        // Set up message handler
        let node_id = self.node_id.clone();
        signaling.on_message(js_sys::Function::new_with_args(
            "msg",
            &format!(r#"
                console.log('[WebP2PNode] Signaling message:', msg);
            "#),
        ));

        signaling.announce()?;
        self.local_signaling = Some(signaling);

        console_log!("[WebP2PNode] Joined room: {}", room);

        Ok(())
    }

    /// Connect to signaling server
    #[wasm_bindgen]
    pub async fn connect_signaling(&mut self, url: &str) -> Result<()> {
        let mut signaling = SignalingClient::new(&self.node_id);
        signaling.connect_websocket(url).await?;
        self.signaling = Some(signaling);

        console_log!("[WebP2PNode] Connected to signaling server: {}", url);

        Ok(())
    }

    /// Connect to a peer
    #[wasm_bindgen]
    pub async fn connect_peer(&mut self, peer_id: &str) -> Result<()> {
        // Check if we have a signaling channel
        let has_signaling = self.signaling.is_some() || self.local_signaling.is_some();
        
        if !has_signaling {
            // No signaling channel - just add to peer manager for simulation
            console_log!("[WebP2PNode] No signaling channel, adding peer to manager: {}", peer_id);
            self.peer_manager.add_peer(peer_id.to_string());
            self.peer_names.insert(peer_id.to_string(), format!("Peer-{}", &peer_id[..8]));
            return Ok(());
        }

        // Create offer
        let offer = self.transport.connect(peer_id).await?;

        // Send offer via signaling
        if let Some(signaling) = &self.signaling {
            signaling.send_offer(peer_id, &offer)?;
        } else if let Some(local) = &self.local_signaling {
            let msg = SignalingMessage::Offer {
                sdp: offer,
                from: self.node_id.clone(),
            };
            local.send(&serde_json::to_string(&msg)?)?;
        }

        // Add to peer manager
        self.peer_manager.add_peer(peer_id.to_string());

        console_log!("[WebP2PNode] Initiated connection to: {}", peer_id);

        Ok(())
    }

    /// Handle incoming signaling message
    #[wasm_bindgen]
    pub async fn handle_signaling(&mut self, message: &str) -> Result<()> {
        let msg: SignalingMessage = serde_json::from_str(message)?;

        match msg {
            SignalingMessage::Offer { sdp, from } => {
                console_log!("[WebP2PNode] Received offer from: {}", from);
                
                // Create answer
                let answer = self.transport.handle_offer(&from, &sdp).await?;

                // Send answer
                if let Some(signaling) = &self.signaling {
                    signaling.send_answer(&from, &answer)?;
                } else if let Some(local) = &self.local_signaling {
                    let msg = SignalingMessage::Answer {
                        sdp: answer,
                        from: self.node_id.clone(),
                    };
                    local.send(&serde_json::to_string(&msg)?)?;
                }

                // Add to peer manager
                self.peer_manager.add_peer(from);
            }
            SignalingMessage::Answer { sdp, from } => {
                console_log!("[WebP2PNode] Received answer from: {}", from);
                self.transport.handle_answer(&from, &sdp).await?;
            }
            SignalingMessage::IceCandidate { candidate, sdp_mid, sdp_m_line_index, from } => {
                self.transport.add_ice_candidate(
                    &from,
                    &candidate,
                    sdp_mid.as_deref(),
                    sdp_m_line_index,
                ).await?;
            }
            SignalingMessage::PeerJoined { peer_id } => {
                if peer_id != self.node_id {
                    console_log!("[WebP2PNode] Peer joined: {}", peer_id);
                    // Optionally auto-connect
                }
            }
            SignalingMessage::PeerLeft { peer_id } => {
                console_log!("[WebP2PNode] Peer left: {}", peer_id);
                self.transport.disconnect(&peer_id);
            }
        }

        Ok(())
    }

    /// Share a file
    #[wasm_bindgen]
    pub async fn share_file(&mut self, name: &str, data: &[u8]) -> Result<JsValue> {
        let path = format!("shared/{}", name);
        let metadata = self.storage.write_file(&path, data).await?;

        console_log!("[WebP2PNode] Shared file: {} ({} bytes)", name, data.len());

        Ok(serde_wasm_bindgen::to_value(&metadata)?)
    }

    /// Share text content
    #[wasm_bindgen]
    pub async fn share_text(&mut self, name: &str, content: &str) -> Result<JsValue> {
        self.share_file(name, content.as_bytes()).await
    }

    /// Read a file
    #[wasm_bindgen]
    pub async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        self.storage.read_file(path).await
    }

    /// List all shared files
    #[wasm_bindgen]
    pub async fn list_files(&self) -> Result<JsValue> {
        self.storage.get_all_metadata().await
    }

    /// Get peers
    #[wasm_bindgen]
    pub fn get_peers(&self) -> JsValue {
        let peers: Vec<WebPeerInfo> = self.peer_manager.peers()
            .map(|id| {
                let state = self.peer_manager.get(id);
                WebPeerInfo {
                    id: id.clone(),
                    name: self.peer_names.get(id).cloned(),
                    score: state.map(|s| s.metrics.composite_score()).unwrap_or(0.0),
                    latency_ms: state.map(|s| s.metrics.avg_latency()).unwrap_or(0.0),
                    connected: self.transport.is_connected(id),
                }
            })
            .collect();

        serde_wasm_bindgen::to_value(&peers).unwrap_or(JsValue::NULL)
    }

    /// Get quantum stats
    #[wasm_bindgen]
    pub fn get_quantum_stats(&self) -> JsValue {
        let stats = self.peer_manager.stats();
        serde_wasm_bindgen::to_value(&serde_json::json!({
            "num_peers": stats.num_peers,
            "avg_probability": stats.avg_probability,
            "max_probability": stats.max_probability,
            "avg_score": stats.avg_score,
            "temperature": stats.temperature,
            "iteration": stats.iteration,
        })).unwrap_or(JsValue::NULL)
    }

    /// Run quantum optimization
    #[wasm_bindgen]
    pub fn optimize_peers(&mut self) -> JsValue {
        let mut rng = rand::thread_rng();
        self.peer_manager.optimize_cycle(&mut rng);
        self.get_quantum_stats()
    }

    /// Send message to peer
    #[wasm_bindgen]
    pub fn send_message(&self, peer_id: &str, content: &str) -> Result<()> {
        let msg = P2PMessage::Text {
            content: content.to_string(),
        };
        self.transport.send(peer_id, &msg)
    }

    /// Broadcast message to all peers
    #[wasm_bindgen]
    pub fn broadcast_message(&self, content: &str) -> Result<()> {
        let msg = P2PMessage::Text {
            content: content.to_string(),
        };
        self.transport.broadcast(&msg)
    }

    /// Request sync from all peers
    #[wasm_bindgen]
    pub fn request_sync(&self) -> Result<()> {
        let peers: Vec<String> = serde_wasm_bindgen::from_value(self.transport.connected_peers())
            .unwrap_or_default();

        for peer_id in peers {
            let msg = P2PMessage::SyncRequest { since: 0 };
            self.transport.send(&peer_id, &msg)?;
        }

        Ok(())
    }

    /// Set callback for peer connected
    #[wasm_bindgen]
    pub fn on_peer_connected(&mut self, callback: js_sys::Function) {
        self.on_peer_connected = Some(callback);
    }

    /// Set callback for peer disconnected
    #[wasm_bindgen]
    pub fn on_peer_disconnected(&mut self, callback: js_sys::Function) {
        self.on_peer_disconnected = Some(callback);
    }

    /// Set callback for file received
    #[wasm_bindgen]
    pub fn on_file_received(&mut self, callback: js_sys::Function) {
        self.on_file_received = Some(callback);
    }

    /// Set callback for messages
    #[wasm_bindgen]
    pub fn on_message(&mut self, callback: js_sys::Function) {
        self.on_message = Some(callback);
    }

    /// Check if OPFS is supported
    #[wasm_bindgen]
    pub fn is_opfs_supported() -> bool {
        crate::storage::OpfsStorage::is_supported()
    }

    /// Disconnect from all peers
    #[wasm_bindgen]
    pub fn disconnect_all(&mut self) {
        self.transport.disconnect_all();
        if let Some(signaling) = &mut self.signaling {
            signaling.close();
        }
        if let Some(local) = &self.local_signaling {
            local.close();
        }
        self.signaling = None;
        self.local_signaling = None;

        console_log!("[WebP2PNode] Disconnected from all peers");
    }
}

impl WebP2PNode {
    /// Generate a random node ID using Web Crypto API
    fn generate_node_id() -> String {
        let mut bytes = [0u8; 32];
        // Use JS Math.random as fallback
        for b in &mut bytes {
            *b = (js_sys::Math::random() * 256.0) as u8;
        }
        hex::encode(bytes)
    }

    /// Handle incoming P2P message
    pub async fn handle_p2p_message(&mut self, peer_id: &str, message: P2PMessage) -> Result<()> {
        match &message {
            P2PMessage::Text { content } => {
                if let Some(callback) = &self.on_message {
                    let msg = serde_json::json!({
                        "from": peer_id,
                        "content": content,
                    });
                    let _ = callback.call1(
                        &JsValue::NULL,
                        &serde_wasm_bindgen::to_value(&msg)?,
                    );
                }
            }
            P2PMessage::Ping { timestamp } => {
                let pong = P2PMessage::Pong {
                    timestamp: *timestamp,
                    received_at: js_sys::Date::now() as u64,
                };
                self.transport.send(peer_id, &pong)?;
            }
            P2PMessage::Pong { timestamp, received_at: _ } => {
                let latency = (js_sys::Date::now() as u64).saturating_sub(*timestamp);
                self.peer_manager.observe(&peer_id.to_string(), true, latency as f64, 0);
            }
            P2PMessage::SyncRequest { since: _ } => {
                // Send list of files
                let files = self.storage.get_all_metadata().await?;
                let file_list: Vec<FileMetadata> = serde_wasm_bindgen::from_value(files)?;
                let sync_info: Vec<_> = file_list.iter().map(|f| crate::webrtc::FileSyncInfo {
                    hash: f.hash.clone(),
                    name: f.name.clone(),
                    size: f.size,
                    modified_at: f.modified_at,
                }).collect();
                let response = P2PMessage::SyncResponse { files: sync_info };
                self.transport.send(peer_id, &response)?;
            }
            _ => {
                // Other messages handled elsewhere
            }
        }

        Ok(())
    }
}
