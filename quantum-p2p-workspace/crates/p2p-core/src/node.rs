//! P2P Node implementation using Iroh

use crate::error::{P2PError, Result};
use crate::events::{EventEmitter, WorkspaceEvent};
use iroh::{Endpoint, NodeId, SecretKey, endpoint::Incoming};

use quantum_peer::QuantumPeerManager;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info};

/// Node configuration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NodeConfig {
    /// Display name for this node
    pub name: String,
    /// Secret key (hex encoded, optional - will generate if not provided)
    pub secret_key: Option<String>,
    /// Enable relay servers
    pub enable_relay: bool,
    /// Custom relay URLs
    pub relay_urls: Vec<String>,
    /// Bind address
    pub bind_addr: Option<String>,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self {
            name: "Anonymous".to_string(),
            secret_key: None,
            enable_relay: true,
            relay_urls: Vec::new(),
            bind_addr: None,
        }
    }
}

/// Node information
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NodeInfo {
    pub node_id: String,
    pub name: String,
    pub addresses: Vec<String>,
    pub relay_url: Option<String>,
}

/// P2P Node with quantum-enhanced peer management
pub struct P2PNode {
    config: NodeConfig,
    endpoint: Endpoint,
    peer_manager: Arc<RwLock<QuantumPeerManager<NodeId>>>,
    events: EventEmitter,
    #[allow(dead_code)]
    secret_key: SecretKey,
}

impl P2PNode {
    /// Create a new P2P node
    pub async fn new(config: NodeConfig) -> Result<Self> {
        // Generate or parse secret key
        let secret_key = match &config.secret_key {
            Some(hex) => {
                let bytes = hex::decode(hex)
                    .map_err(|e| P2PError::Network(format!("Invalid secret key: {}", e)))?;
                SecretKey::try_from(&bytes[..])
                    .map_err(|e| P2PError::Network(format!("Invalid secret key: {}", e)))?
            }
            None => SecretKey::generate(rand::rngs::OsRng),
        };

        // Build endpoint
        let mut builder = Endpoint::builder()
            .secret_key(secret_key.clone())
            .alpns(vec![
                b"qp2p/blobs/1".to_vec(),
                b"qp2p/gossip/1".to_vec(),
                b"qp2p/msg/1".to_vec(),
            ]);

        if !config.enable_relay {
            builder = builder.relay_mode(iroh::RelayMode::Disabled);
        }

        let endpoint = builder
            .bind()
            .await
            .map_err(|e| P2PError::Network(format!("Failed to bind endpoint: {}", e)))?;

        info!(node_id = %endpoint.node_id(), "P2P node created");

        // Create quantum peer manager
        let peer_manager = Arc::new(RwLock::new(QuantumPeerManager::new()));

        // Create event emitter
        let events = EventEmitter::default();

        Ok(Self {
            config,
            endpoint,
            peer_manager,
            events,
            secret_key,
        })
    }

    /// Get node ID
    pub fn node_id(&self) -> NodeId {
        self.endpoint.node_id()
    }

    /// Get node info
    pub async fn info(&self) -> NodeInfo {
        let addr = self.endpoint.node_addr().await;
        
        let (addresses, relay_url) = match addr {
            Ok(a) => (
                a.direct_addresses.iter().map(|x| x.to_string()).collect(),
                a.relay_url.map(|u| u.to_string()),
            ),
            Err(_) => (vec![], None),
        };
        
        NodeInfo {
            node_id: self.endpoint.node_id().to_string(),
            name: self.config.name.clone(),
            addresses,
            relay_url,
        }
    }

    /// Get endpoint reference
    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    /// Get event emitter
    pub fn events(&self) -> &EventEmitter {
        &self.events
    }

    /// Get peer manager
    pub fn peer_manager(&self) -> Arc<RwLock<QuantumPeerManager<NodeId>>> {
        self.peer_manager.clone()
    }

    /// Add a peer to the quantum manager
    pub async fn add_peer(&self, peer_id: NodeId) {
        let mut manager = self.peer_manager.write().await;
        manager.add_peer(peer_id);
        debug!(%peer_id, "Peer added to quantum manager");

        self.events.emit(WorkspaceEvent::PeerDiscovered {
            peer_id: peer_id.to_string(),
            name: None,
        });
    }

    /// Record peer interaction
    pub async fn record_interaction(&self, peer_id: &NodeId, success: bool, latency_ms: f64, bytes: u64) {
        let mut manager = self.peer_manager.write().await;
        manager.observe(peer_id, success, latency_ms, bytes);
    }

    /// Select best peer using quantum algorithm
    pub async fn select_peer(&self) -> Option<NodeId> {
        let manager = self.peer_manager.read().await;
        let mut rng = rand::thread_rng();
        manager.select(&mut rng)
    }

    /// Select top-k peers
    pub async fn select_top_peers(&self, k: usize) -> Vec<NodeId> {
        let manager = self.peer_manager.read().await;
        manager.select_top_k(k)
    }

    /// Run quantum optimization cycle
    pub async fn optimize_peers(&self) {
        let mut manager = self.peer_manager.write().await;
        let mut rng = rand::thread_rng();
        manager.optimize_cycle(&mut rng);

        let stats = manager.stats();
        self.events.emit(WorkspaceEvent::QuantumStatsUpdated {
            num_peers: stats.num_peers,
            avg_score: stats.avg_score,
            temperature: stats.temperature,
        });
    }

    /// Connect to a peer by NodeId
    pub async fn connect(&self, peer_id: NodeId, alpn: &[u8]) -> Result<iroh::endpoint::Connection> {
        let start = std::time::Instant::now();

        let conn = self
            .endpoint
            .connect(peer_id, alpn)
            .await
            .map_err(|e| P2PError::Connection(format!("Failed to connect: {}", e)))?;

        let latency = start.elapsed().as_millis() as f64;
        self.record_interaction(&peer_id, true, latency, 0).await;

        self.events.emit(WorkspaceEvent::PeerConnected {
            peer_id: peer_id.to_string(),
        });

        Ok(conn)
    }

    /// Accept incoming connections
    pub async fn accept(&self) -> Option<Incoming> {
        self.endpoint.accept().await
    }

    /// Shutdown the node
    pub async fn shutdown(self) -> Result<()> {
        info!("Shutting down P2P node");
        self.endpoint.close().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_node_creation() {
        let config = NodeConfig {
            name: "TestNode".to_string(),
            enable_relay: false,
            ..Default::default()
        };

        let node = P2PNode::new(config).await.unwrap();
        let info = node.info().await;

        assert_eq!(info.name, "TestNode");
        assert!(!info.node_id.is_empty());
    }
}
