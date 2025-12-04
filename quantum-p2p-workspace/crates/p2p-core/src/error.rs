//! Error types for P2P operations

use thiserror::Error;

#[derive(Error, Debug)]
pub enum P2PError {
    #[error("Network error: {0}")]
    Network(String),

    #[error("Connection failed: {0}")]
    Connection(String),

    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Transfer failed: {0}")]
    Transfer(String),

    #[error("Workspace error: {0}")]
    Workspace(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Invalid ticket: {0}")]
    InvalidTicket(String),

    #[error("Peer not found: {0}")]
    PeerNotFound(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Iroh error: {0}")]
    Iroh(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, P2PError>;
