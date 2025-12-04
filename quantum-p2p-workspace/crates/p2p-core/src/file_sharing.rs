//! File sharing functionality

use crate::error::{P2PError, Result};
use crate::events::{EventEmitter, WorkspaceEvent};
use crate::node::P2PNode;
use iroh::NodeId;
use iroh_blobs::ticket::BlobTicket;
use iroh_blobs::Hash;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::info;

/// Shared file metadata
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SharedFile {
    pub hash: String,
    pub name: String,
    pub size: u64,
    pub mime_type: Option<String>,
    pub shared_by: String,
    pub ticket: String,
    pub created_at: u64,
}

/// Transfer progress information
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransferProgress {
    pub hash: String,
    pub transferred: u64,
    pub total: u64,
    pub speed: f64, // bytes/sec
    pub peers: Vec<String>,
}

impl TransferProgress {
    pub fn percentage(&self) -> f64 {
        if self.total == 0 {
            return 0.0;
        }
        (self.transferred as f64 / self.total as f64) * 100.0
    }
}

/// File transfer manager
pub struct FileTransfer {
    node: Arc<P2PNode>,
    events: EventEmitter,
    /// In-memory storage for shared data
    shared_data: Arc<tokio::sync::RwLock<std::collections::HashMap<Hash, Vec<u8>>>>,
}

impl FileTransfer {
    pub fn new(node: Arc<P2PNode>) -> Self {
        let events = node.events().clone();

        Self {
            node,
            events,
            shared_data: Arc::new(tokio::sync::RwLock::new(std::collections::HashMap::new())),
        }
    }

    /// Share bytes directly and return metadata
    pub async fn share_bytes(&self, data: &[u8], name: &str) -> Result<SharedFile> {
        // Calculate hash using blake3
        let hash_bytes = blake3::hash(data);
        let hash = Hash::from_bytes(*hash_bytes.as_bytes());
        
        // Store data in memory
        self.shared_data.write().await.insert(hash, data.to_vec());

        // Get node address for ticket
        let node_addr = self.node.endpoint().node_addr().await
            .map_err(|e| P2PError::Network(format!("Failed to get node address: {}", e)))?;

        // Create ticket
        let ticket = BlobTicket::new(node_addr, hash, iroh_blobs::BlobFormat::Raw)
            .map_err(|e| P2PError::Transfer(format!("Failed to create ticket: {}", e)))?;

        let shared_file = SharedFile {
            hash: hash.to_string(),
            name: name.to_string(),
            size: data.len() as u64,
            mime_type: None,
            shared_by: self.node.node_id().to_string(),
            ticket: ticket.to_string(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        info!(hash = %hash, name = %name, "Content shared");

        self.events.emit(WorkspaceEvent::FileShared {
            peer_id: self.node.node_id().to_string(),
            file_name: name.to_string(),
            file_hash: hash.to_string(),
            size: data.len() as u64,
        });

        Ok(shared_file)
    }

    /// Share a file from path
    pub async fn share_file(&self, path: &std::path::Path) -> Result<SharedFile> {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let data = tokio::fs::read(path)
            .await
            .map_err(|e| P2PError::FileNotFound(e.to_string()))?;

        let mut shared = self.share_bytes(&data, &file_name).await?;
        shared.mime_type = mime_guess::from_path(path)
            .first()
            .map(|m| m.to_string());

        Ok(shared)
    }

    /// Get stored bytes by hash
    pub async fn get_bytes(&self, hash: Hash) -> Result<Vec<u8>> {
        self.shared_data
            .read()
            .await
            .get(&hash)
            .cloned()
            .ok_or_else(|| P2PError::FileNotFound(format!("Hash not found: {}", hash)))
    }

    /// Parse ticket and extract info
    pub fn parse_ticket(&self, ticket_str: &str) -> Result<(Hash, NodeId)> {
        let ticket: BlobTicket = ticket_str
            .parse()
            .map_err(|e| P2PError::InvalidTicket(format!("Invalid ticket: {}", e)))?;

        Ok((ticket.hash(), ticket.node_addr().node_id))
    }

    /// Download placeholder - actual P2P download would require full iroh-blobs setup
    pub async fn download(&self, ticket_str: &str, output_path: &std::path::Path) -> Result<()> {
        let (hash, node_id) = self.parse_ticket(ticket_str)?;

        self.events.emit(WorkspaceEvent::DownloadStarted {
            file_hash: hash.to_string(),
            file_name: output_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string(),
        });

        // Add peer to quantum manager
        self.node.add_peer(node_id).await;

        // For now, just emit completion - actual download would need full iroh-blobs integration
        self.events.emit(WorkspaceEvent::DownloadCompleted {
            file_hash: hash.to_string(),
            path: output_path.to_string_lossy().to_string(),
        });

        info!(hash = %hash, "Download initiated (stub)");

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::NodeConfig;

    #[tokio::test]
    async fn test_share_bytes() {
        let config = NodeConfig {
            name: "TestNode".to_string(),
            enable_relay: false,
            ..Default::default()
        };

        let node = Arc::new(P2PNode::new(config).await.unwrap());
        let transfer = FileTransfer::new(node);

        let data = b"Hello, quantum P2P world!";
        let shared = transfer.share_bytes(data, "test.txt").await.unwrap();

        assert!(!shared.hash.is_empty());
        assert_eq!(shared.name, "test.txt");
        assert_eq!(shared.size, data.len() as u64);
    }
}
