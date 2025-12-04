//! Workspace management - the main entry point for P2P collaboration

use crate::error::{P2PError, Result};
use crate::events::{EventEmitter, WorkspaceEvent};
use crate::file_sharing::{FileTransfer, SharedFile};
use crate::node::{NodeConfig, NodeInfo, P2PNode};
use iroh::NodeId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

/// Workspace configuration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkspaceConfig {
    /// Workspace name
    pub name: String,
    /// Workspace ID (generated if not provided)
    pub id: Option<String>,
    /// Node configuration
    pub node: NodeConfig,
    /// Auto-optimize peers interval (seconds, 0 to disable)
    pub optimize_interval: u64,
}

impl Default for WorkspaceConfig {
    fn default() -> Self {
        Self {
            name: "My Workspace".to_string(),
            id: None,
            node: NodeConfig::default(),
            optimize_interval: 30,
        }
    }
}

/// Workspace information
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkspaceInfo {
    pub id: String,
    pub name: String,
    pub node: NodeInfo,
    pub peer_count: usize,
    pub file_count: usize,
}

/// Peer information
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PeerInfo {
    pub id: String,
    pub name: Option<String>,
    pub score: f64,
    pub latency_ms: f64,
    pub reliability: f64,
    pub connected: bool,
}

/// Main workspace struct
pub struct Workspace {
    config: WorkspaceConfig,
    id: String,
    node: Arc<P2PNode>,
    file_transfer: Arc<FileTransfer>,
    shared_files: Arc<RwLock<HashMap<String, SharedFile>>>,
    peer_names: Arc<RwLock<HashMap<NodeId, String>>>,
    events: EventEmitter,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl Workspace {
    /// Create a new workspace
    pub async fn new(config: WorkspaceConfig) -> Result<Self> {
        let id = config.id.clone().unwrap_or_else(|| {
            let bytes: [u8; 16] = rand::random();
            hex::encode(bytes)
        });

        let node = Arc::new(P2PNode::new(config.node.clone()).await?);
        let file_transfer = Arc::new(FileTransfer::new(node.clone()));
        let events = node.events().clone();

        info!(workspace_id = %id, name = %config.name, "Workspace created");

        events.emit(WorkspaceEvent::Connected {
            node_id: node.node_id().to_string(),
        });

        Ok(Self {
            config,
            id,
            node,
            file_transfer,
            shared_files: Arc::new(RwLock::new(HashMap::new())),
            peer_names: Arc::new(RwLock::new(HashMap::new())),
            events,
            shutdown_tx: None,
        })
    }

    /// Start background tasks (optimization, etc.)
    pub async fn start(&mut self) -> Result<()> {
        if self.config.optimize_interval > 0 {
            let (tx, mut rx) = tokio::sync::oneshot::channel();
            self.shutdown_tx = Some(tx);

            let node = self.node.clone();
            let interval = self.config.optimize_interval;

            tokio::spawn(async move {
                let mut ticker = tokio::time::interval(
                    tokio::time::Duration::from_secs(interval)
                );

                loop {
                    tokio::select! {
                        _ = ticker.tick() => {
                            node.optimize_peers().await;
                        }
                        _ = &mut rx => {
                            break;
                        }
                    }
                }
            });
        }

        Ok(())
    }

    /// Get workspace ID
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Get workspace info
    pub async fn info(&self) -> WorkspaceInfo {
        let node_info = self.node.info().await;
        let peer_count = self.node.peer_manager().read().await.len();
        let file_count = self.shared_files.read().await.len();

        WorkspaceInfo {
            id: self.id.clone(),
            name: self.config.name.clone(),
            node: node_info,
            peer_count,
            file_count,
        }
    }

    /// Get event subscriber
    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<WorkspaceEvent> {
        self.events.subscribe()
    }

    /// Share a file
    pub async fn share_file(&self, path: &Path) -> Result<SharedFile> {
        let shared = self.file_transfer.share_file(path).await?;
        self.shared_files
            .write()
            .await
            .insert(shared.hash.clone(), shared.clone());
        Ok(shared)
    }

    /// Share bytes
    pub async fn share_bytes(&self, data: &[u8], name: &str) -> Result<SharedFile> {
        let shared = self.file_transfer.share_bytes(data, name).await?;
        self.shared_files
            .write()
            .await
            .insert(shared.hash.clone(), shared.clone());
        Ok(shared)
    }

    /// Download a file using ticket
    pub async fn download(&self, ticket: &str, output_path: &Path) -> Result<()> {
        self.file_transfer.download(ticket, output_path).await
    }

    /// Get all shared files
    pub async fn shared_files(&self) -> Vec<SharedFile> {
        self.shared_files.read().await.values().cloned().collect()
    }

    /// Add a peer
    pub async fn add_peer(&self, peer_id: NodeId, name: Option<String>) {
        self.node.add_peer(peer_id).await;
        if let Some(n) = name {
            self.peer_names.write().await.insert(peer_id, n);
        }
    }

    /// Add peer by string ID
    pub async fn add_peer_str(&self, peer_id_str: &str, name: Option<String>) -> Result<()> {
        let peer_id: NodeId = peer_id_str
            .parse()
            .map_err(|e| P2PError::PeerNotFound(format!("Invalid peer ID: {}", e)))?;
        self.add_peer(peer_id, name).await;
        Ok(())
    }

    /// Get peer info
    pub async fn peers(&self) -> Vec<PeerInfo> {
        let peer_manager = self.node.peer_manager();
        let manager = peer_manager.read().await;
        let names = self.peer_names.read().await;
        
        let mut result = Vec::new();
        for peer_id in manager.peers() {
            if let Some(state) = manager.get(peer_id) {
                result.push(PeerInfo {
                    id: peer_id.to_string(),
                    name: names.get(peer_id).cloned(),
                    score: state.metrics.composite_score(),
                    latency_ms: state.metrics.avg_latency(),
                    reliability: state.metrics.reliability(),
                    connected: state.metrics.freshness() > 0.5,
                });
            }
        }
        result
    }

    /// Select best peer
    pub async fn select_best_peer(&self) -> Option<NodeId> {
        self.node.select_peer().await
    }

    /// Get quantum stats
    pub async fn quantum_stats(&self) -> quantum_peer::peer_manager::ManagerStats {
        self.node.peer_manager().read().await.stats()
    }

    /// Connect to peer
    pub async fn connect_peer(&self, peer_id: NodeId) -> Result<()> {
        self.node.connect(peer_id, b"qp2p/msg/1").await?;
        Ok(())
    }

    /// Get node reference
    pub fn node(&self) -> &Arc<P2PNode> {
        &self.node
    }

    /// Shutdown workspace
    pub async fn shutdown(mut self) -> Result<()> {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }

        self.events.emit(WorkspaceEvent::Disconnected {
            reason: "Shutdown requested".to_string(),
        });

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_workspace_creation() {
        let config = WorkspaceConfig {
            name: "Test Workspace".to_string(),
            node: NodeConfig {
                name: "TestNode".to_string(),
                enable_relay: false,
                ..Default::default()
            },
            optimize_interval: 0,
            ..Default::default()
        };

        let workspace = Workspace::new(config).await.unwrap();
        let info = workspace.info().await;

        assert_eq!(info.name, "Test Workspace");
        assert_eq!(info.peer_count, 0);
    }

    #[tokio::test]
    async fn test_share_and_list() {
        let config = WorkspaceConfig {
            name: "Test".to_string(),
            node: NodeConfig {
                enable_relay: false,
                ..Default::default()
            },
            optimize_interval: 0,
            ..Default::default()
        };

        let workspace = Workspace::new(config).await.unwrap();

        let shared = workspace
            .share_bytes(b"test data", "test.txt")
            .await
            .unwrap();

        let files = workspace.shared_files().await;
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].hash, shared.hash);
    }
}
