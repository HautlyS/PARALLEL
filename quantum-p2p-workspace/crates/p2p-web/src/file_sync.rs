//! File synchronization manager
//! 
//! Handles automatic file synchronization between peers using OPFS storage
//! and WebRTC data channels.

use crate::{
    console_log, console_error,
    error::*,
    storage::{FileMetadata, OpfsStorage},
    webrtc::{FileSyncInfo, P2PMessage, WebRtcTransport},
    Result,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use wasm_bindgen::prelude::*;

/// Chunk size for file transfers (64KB)
const CHUNK_SIZE: usize = 64 * 1024;

/// File transfer state
#[derive(Clone, Debug)]
pub struct FileTransfer {
    pub hash: String,
    pub name: String,
    pub size: u64,
    pub received_bytes: u64,
    pub chunks: Vec<Option<Vec<u8>>>,
    pub from_peer: String,
}

/// Sync state for tracking what needs to be synced
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncState {
    pub last_sync: u64,
    pub pending_uploads: HashSet<String>,
    pub pending_downloads: HashSet<String>,
}

impl Default for SyncState {
    fn default() -> Self {
        SyncState {
            last_sync: 0,
            pending_uploads: HashSet::new(),
            pending_downloads: HashSet::new(),
        }
    }
}

/// File synchronization manager
#[wasm_bindgen]
pub struct FileSyncManager {
    storage: OpfsStorage,
    active_transfers: HashMap<String, FileTransfer>,
    sync_state: SyncState,
    auto_sync: bool,
}

#[wasm_bindgen]
impl FileSyncManager {
    /// Create a new file sync manager
    #[wasm_bindgen(constructor)]
    pub async fn new() -> Result<FileSyncManager> {
        let storage = OpfsStorage::new().await?;
        
        Ok(FileSyncManager {
            storage,
            active_transfers: HashMap::new(),
            sync_state: SyncState::default(),
            auto_sync: true,
        })
    }

    /// Enable/disable auto sync
    #[wasm_bindgen]
    pub fn set_auto_sync(&mut self, enabled: bool) {
        self.auto_sync = enabled;
    }

    /// Write a file and mark for sync
    #[wasm_bindgen]
    pub async fn write_file(&mut self, path: &str, data: &[u8]) -> Result<JsValue> {
        let metadata = self.storage.write_file(path, data).await?;
        
        // Mark for sync
        self.sync_state.pending_uploads.insert(metadata.hash.clone());
        
        console_log!("[FileSync] File written and marked for sync: {}", path);
        
        Ok(serde_wasm_bindgen::to_value(&metadata)?)
    }

    /// Read a file
    #[wasm_bindgen]
    pub async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        self.storage.read_file(path).await
    }

    /// Delete a file
    #[wasm_bindgen]
    pub async fn delete_file(&mut self, path: &str) -> Result<()> {
        self.storage.delete_file(path).await
    }

    /// Get file metadata
    #[wasm_bindgen]
    pub async fn get_metadata(&self, path: &str) -> Result<JsValue> {
        self.storage.get_metadata(path).await
    }

    /// List all files
    #[wasm_bindgen]
    pub async fn list_all_files(&self) -> Result<JsValue> {
        self.storage.get_all_metadata().await
    }

    /// Get sync status
    #[wasm_bindgen]
    pub fn get_sync_status(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.sync_state).unwrap_or(JsValue::NULL)
    }

    /// Get active transfers
    #[wasm_bindgen]
    pub fn get_active_transfers(&self) -> JsValue {
        let transfers: Vec<_> = self.active_transfers.values()
            .map(|t| {
                serde_json::json!({
                    "hash": t.hash,
                    "name": t.name,
                    "size": t.size,
                    "received": t.received_bytes,
                    "progress": if t.size > 0 { t.received_bytes as f64 / t.size as f64 } else { 0.0 },
                    "from": t.from_peer,
                })
            })
            .collect();
        serde_wasm_bindgen::to_value(&transfers).unwrap_or(JsValue::NULL)
    }
}

impl FileSyncManager {
    /// Request sync from a peer
    pub fn request_sync(&self, transport: &WebRtcTransport, peer_id: &str) -> Result<()> {
        let msg = P2PMessage::SyncRequest {
            since: self.sync_state.last_sync,
        };
        transport.send(peer_id, &msg)
    }

    /// Handle incoming sync request
    pub async fn handle_sync_request(
        &self,
        transport: &WebRtcTransport,
        peer_id: &str,
        since: u64,
    ) -> Result<()> {
        // Get all files modified since the given timestamp
        let all_files: Vec<FileMetadata> = self.storage.metadata_db.get_all("files").await?;
        
        let files: Vec<FileSyncInfo> = all_files.into_iter()
            .filter(|f| f.modified_at > since)
            .map(|f| FileSyncInfo {
                hash: f.hash,
                name: f.name,
                size: f.size,
                modified_at: f.modified_at,
            })
            .collect();

        let msg = P2PMessage::SyncResponse { files };
        transport.send(peer_id, &msg)?;

        console_log!("[FileSync] Sent sync response to {} with {} files", peer_id, files.len());

        Ok(())
    }

    /// Handle incoming sync response
    pub fn handle_sync_response(&mut self, peer_id: &str, files: Vec<FileSyncInfo>) {
        for file in files {
            // Check if we need this file
            if !self.sync_state.pending_downloads.contains(&file.hash) {
                self.sync_state.pending_downloads.insert(file.hash.clone());
                console_log!("[FileSync] Queued download: {} from {}", file.name, peer_id);
            }
        }
    }

    /// Request a file from a peer
    pub fn request_file(&self, transport: &WebRtcTransport, peer_id: &str, hash: &str) -> Result<()> {
        let msg = P2PMessage::FileRequest {
            hash: hash.to_string(),
        };
        transport.send(peer_id, &msg)
    }

    /// Handle file request
    pub async fn handle_file_request(
        &self,
        transport: &WebRtcTransport,
        peer_id: &str,
        hash: &str,
    ) -> Result<()> {
        // Find file by hash
        let all_files: Vec<FileMetadata> = self.storage.metadata_db.get_all("files").await?;
        let file = all_files.into_iter()
            .find(|f| f.hash == hash)
            .ok_or(WebP2PError::FileNotFound(hash.into()))?;

        // Send metadata first
        let msg = P2PMessage::FileMetadata {
            hash: file.hash.clone(),
            name: file.name.clone(),
            size: file.size,
            mime_type: file.mime_type.clone(),
        };
        transport.send(peer_id, &msg)?;

        // Read and send file in chunks
        let data = self.storage.read_file(&file.path).await?;
        let total_chunks = (data.len() + CHUNK_SIZE - 1) / CHUNK_SIZE;

        for (i, chunk) in data.chunks(CHUNK_SIZE).enumerate() {
            let msg = P2PMessage::FileChunk {
                hash: file.hash.clone(),
                offset: (i * CHUNK_SIZE) as u64,
                data: chunk.to_vec(),
                is_last: i == total_chunks - 1,
            };
            transport.send(peer_id, &msg)?;
        }

        console_log!("[FileSync] Sent file {} to {} ({} chunks)", file.name, peer_id, total_chunks);

        Ok(())
    }

    /// Handle incoming file metadata
    pub fn handle_file_metadata(
        &mut self,
        peer_id: &str,
        hash: &str,
        name: &str,
        size: u64,
        _mime_type: Option<String>,
    ) {
        let num_chunks = ((size as usize) + CHUNK_SIZE - 1) / CHUNK_SIZE;
        
        let transfer = FileTransfer {
            hash: hash.to_string(),
            name: name.to_string(),
            size,
            received_bytes: 0,
            chunks: vec![None; num_chunks],
            from_peer: peer_id.to_string(),
        };

        self.active_transfers.insert(hash.to_string(), transfer);
        console_log!("[FileSync] Started receiving file: {} ({} bytes)", name, size);
    }

    /// Handle incoming file chunk
    pub async fn handle_file_chunk(
        &mut self,
        hash: &str,
        offset: u64,
        data: Vec<u8>,
        is_last: bool,
    ) -> Result<bool> {
        let transfer = self.active_transfers.get_mut(hash)
            .ok_or(WebP2PError::FileNotFound(hash.into()))?;

        let chunk_index = (offset as usize) / CHUNK_SIZE;
        if chunk_index < transfer.chunks.len() {
            transfer.chunks[chunk_index] = Some(data.clone());
            transfer.received_bytes += data.len() as u64;
        }

        // Check if complete
        if is_last || transfer.received_bytes >= transfer.size {
            // Reassemble file
            let mut file_data = Vec::with_capacity(transfer.size as usize);
            for chunk in &transfer.chunks {
                if let Some(data) = chunk {
                    file_data.extend_from_slice(data);
                }
            }

            // Verify hash
            let computed_hash = blake3::hash(&file_data).to_hex().to_string();
            if computed_hash != hash {
                console_error!("[FileSync] Hash mismatch for file: {}", transfer.name);
                self.active_transfers.remove(hash);
                return Err(WebP2PError::Storage("Hash mismatch".into()));
            }

            // Save to storage
            let path = format!("sync/{}", transfer.name);
            self.storage.write_file(&path, &file_data).await?;

            // Remove from pending
            self.sync_state.pending_downloads.remove(hash);
            
            console_log!("[FileSync] Completed file: {} ({} bytes)", transfer.name, file_data.len());
            
            self.active_transfers.remove(hash);
            return Ok(true);
        }

        Ok(false)
    }

    /// Process pending downloads
    pub async fn process_pending_downloads(
        &mut self,
        transport: &WebRtcTransport,
    ) -> Result<()> {
        let pending: Vec<String> = self.sync_state.pending_downloads.iter().cloned().collect();
        
        // Get connected peers
        let peers: Vec<String> = serde_wasm_bindgen::from_value(transport.connected_peers())
            .unwrap_or_default();

        if peers.is_empty() {
            return Ok(());
        }

        // Request files from first available peer
        for hash in pending {
            if !self.active_transfers.contains_key(&hash) {
                if let Some(peer_id) = peers.first() {
                    self.request_file(transport, peer_id, &hash)?;
                }
            }
        }

        Ok(())
    }

    /// Handle incoming P2P message
    pub async fn handle_message(
        &mut self,
        transport: &WebRtcTransport,
        peer_id: &str,
        message: P2PMessage,
    ) -> Result<()> {
        match message {
            P2PMessage::SyncRequest { since } => {
                self.handle_sync_request(transport, peer_id, since).await?;
            }
            P2PMessage::SyncResponse { files } => {
                self.handle_sync_response(peer_id, files);
            }
            P2PMessage::FileRequest { hash } => {
                self.handle_file_request(transport, peer_id, &hash).await?;
            }
            P2PMessage::FileMetadata { hash, name, size, mime_type } => {
                self.handle_file_metadata(peer_id, &hash, &name, size, mime_type);
            }
            P2PMessage::FileChunk { hash, offset, data, is_last } => {
                self.handle_file_chunk(&hash, offset, data, is_last).await?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Get storage reference
    pub fn storage(&self) -> &OpfsStorage {
        &self.storage
    }
}
