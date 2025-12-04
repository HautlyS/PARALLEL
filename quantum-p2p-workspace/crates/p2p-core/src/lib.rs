//! P2P Workspace Core
//!
//! Integrates Iroh P2P networking with quantum-inspired peer optimization.

pub mod workspace;
pub mod node;
pub mod file_sharing;
pub mod events;
pub mod error;

pub use workspace::{Workspace, WorkspaceConfig, WorkspaceInfo};
pub use node::{P2PNode, NodeConfig, NodeInfo};
pub use file_sharing::{SharedFile, FileTransfer, TransferProgress};
pub use events::{WorkspaceEvent, EventHandler};
pub use error::{P2PError, Result};

/// Prelude for convenient imports
pub mod prelude {
    pub use crate::{
        Workspace, WorkspaceConfig, WorkspaceInfo,
        P2PNode, NodeConfig, NodeInfo,
        SharedFile, FileTransfer, TransferProgress,
        WorkspaceEvent, P2PError, Result,
    };
    pub use quantum_peer::prelude::*;
}
