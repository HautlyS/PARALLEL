//! # Quantum-Peer
//!
//! Quantum-inspired algorithms for P2P network optimization.
//! Runs on conventional hardware while leveraging quantum computing concepts.
//!
//! ## Features
//!
//! - **Quantum Peer Scoring (QIPS)**: Intelligent peer selection using amplitude-based probability
//! - **Grover Amplification**: Amplifies high-quality peers in selection pool
//! - **Quantum Annealing**: Escapes local optima in peer selection
//! - **Quantum Walk Discovery**: Efficient network exploration
//! - **QAOA Optimization**: Load balancing for downloads

pub mod complex;
pub mod state_vector;
pub mod peer_manager;
pub mod download_optimizer;
pub mod network_discovery;

pub use complex::Complex;
pub use state_vector::StateVector;
pub use peer_manager::{QuantumPeerManager, PeerMetrics, PeerState};
pub use download_optimizer::{QAOAOptimizer, DownloadPlan};
pub use network_discovery::QuantumWalkDiscovery;

/// Prelude for convenient imports
pub mod prelude {
    pub use crate::{
        Complex, StateVector, QuantumPeerManager, PeerMetrics,
        QAOAOptimizer, DownloadPlan, QuantumWalkDiscovery,
    };
}
