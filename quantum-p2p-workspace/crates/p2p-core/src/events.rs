//! Event system for workspace notifications

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;

/// Events emitted by the workspace
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum WorkspaceEvent {
    /// Node connected to network
    Connected { node_id: String },

    /// Node disconnected
    Disconnected { reason: String },

    /// Peer discovered
    PeerDiscovered { peer_id: String, name: Option<String> },

    /// Peer connected
    PeerConnected { peer_id: String },

    /// Peer disconnected
    PeerDisconnected { peer_id: String },

    /// File shared by peer
    FileShared {
        peer_id: String,
        file_name: String,
        file_hash: String,
        size: u64,
    },

    /// File download started
    DownloadStarted { file_hash: String, file_name: String },

    /// Download progress update
    DownloadProgress {
        file_hash: String,
        downloaded: u64,
        total: u64,
    },

    /// Download completed
    DownloadCompleted { file_hash: String, path: String },

    /// Download failed
    DownloadFailed { file_hash: String, error: String },

    /// Upload started
    UploadStarted { file_hash: String, peer_id: String },

    /// Upload progress
    UploadProgress {
        file_hash: String,
        uploaded: u64,
        total: u64,
    },

    /// Upload completed
    UploadCompleted { file_hash: String },

    /// Message received from peer
    MessageReceived { peer_id: String, message: String },

    /// Workspace state changed
    StateChanged { key: String, value: String },

    /// Error occurred
    Error { message: String },

    /// Quantum optimization stats updated
    QuantumStatsUpdated {
        num_peers: usize,
        avg_score: f64,
        temperature: f64,
    },
}

/// Event handler trait
pub trait EventHandler: Send + Sync {
    fn handle(&self, event: WorkspaceEvent);
}

/// Broadcast-based event emitter
#[derive(Clone)]
pub struct EventEmitter {
    sender: broadcast::Sender<WorkspaceEvent>,
}

impl Default for EventEmitter {
    fn default() -> Self {
        Self::new(1000)
    }
}

impl EventEmitter {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    pub fn emit(&self, event: WorkspaceEvent) {
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WorkspaceEvent> {
        self.sender.subscribe()
    }
}

/// Callback-based event handler
pub struct CallbackHandler<F>
where
    F: Fn(WorkspaceEvent) + Send + Sync,
{
    callback: Arc<F>,
}

impl<F> CallbackHandler<F>
where
    F: Fn(WorkspaceEvent) + Send + Sync,
{
    pub fn new(callback: F) -> Self {
        Self {
            callback: Arc::new(callback),
        }
    }
}

impl<F> EventHandler for CallbackHandler<F>
where
    F: Fn(WorkspaceEvent) + Send + Sync,
{
    fn handle(&self, event: WorkspaceEvent) {
        (self.callback)(event);
    }
}
