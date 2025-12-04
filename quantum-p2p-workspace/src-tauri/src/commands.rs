//! Tauri commands

use crate::state::AppState;
use p2p_core::{NodeConfig, SharedFile, WorkspaceConfig, WorkspaceInfo};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::State;

/// Create workspace request
#[derive(Debug, Deserialize)]
pub struct CreateWorkspaceRequest {
    pub name: String,
    pub node_name: String,
    pub enable_relay: Option<bool>,
}

/// Peer info for frontend
#[derive(Debug, Serialize)]
pub struct PeerInfoResponse {
    pub id: String,
    pub name: Option<String>,
    pub score: f64,
    pub latency_ms: f64,
    pub reliability: f64,
    pub connected: bool,
}

/// Quantum stats response
#[derive(Debug, Serialize)]
pub struct QuantumStats {
    pub num_peers: usize,
    pub avg_probability: f64,
    pub max_probability: f64,
    pub avg_score: f64,
    pub temperature: f64,
    pub iteration: u64,
}

#[tauri::command]
pub async fn create_workspace(
    state: State<'_, AppState>,
    request: CreateWorkspaceRequest,
) -> Result<WorkspaceInfo, String> {
    let config = WorkspaceConfig {
        name: request.name,
        node: NodeConfig {
            name: request.node_name,
            enable_relay: request.enable_relay.unwrap_or(true),
            ..Default::default()
        },
        optimize_interval: 30,
        ..Default::default()
    };

    state.create_workspace(config).await?;
    
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => Ok(ws.info().await),
        None => Err("Failed to get workspace info".to_string()),
    }
}

#[tauri::command]
pub async fn get_workspace_info(state: State<'_, AppState>) -> Result<WorkspaceInfo, String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => Ok(ws.info().await),
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn share_file(state: State<'_, AppState>, path: String) -> Result<SharedFile, String> {
    let path = PathBuf::from(path);
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => ws.share_file(&path).await.map_err(|e| e.to_string()),
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn share_text(
    state: State<'_, AppState>,
    content: String,
    name: String,
) -> Result<SharedFile, String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => ws.share_bytes(content.as_bytes(), &name).await.map_err(|e| e.to_string()),
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn download_file(
    state: State<'_, AppState>,
    ticket: String,
    output_path: String,
) -> Result<(), String> {
    let path = PathBuf::from(output_path);
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => ws.download(&ticket, &path).await.map_err(|e| e.to_string()),
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn get_shared_files(state: State<'_, AppState>) -> Result<Vec<SharedFile>, String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => Ok(ws.shared_files().await),
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn add_peer(
    state: State<'_, AppState>,
    peer_id: String,
    name: Option<String>,
) -> Result<(), String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => ws.add_peer_str(&peer_id, name).await.map_err(|e| e.to_string()),
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn get_peers(state: State<'_, AppState>) -> Result<Vec<PeerInfoResponse>, String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => {
            let peers = ws.peers().await;
            Ok(peers.into_iter().map(|p| PeerInfoResponse {
                id: p.id,
                name: p.name,
                score: p.score,
                latency_ms: p.latency_ms,
                reliability: p.reliability,
                connected: p.connected,
            }).collect())
        },
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn get_quantum_stats(state: State<'_, AppState>) -> Result<QuantumStats, String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => {
            let stats = ws.quantum_stats().await;
            Ok(QuantumStats {
                num_peers: stats.num_peers,
                avg_probability: stats.avg_probability,
                max_probability: stats.max_probability,
                avg_score: stats.avg_score,
                temperature: stats.temperature,
                iteration: stats.iteration,
            })
        },
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn optimize_peers(state: State<'_, AppState>) -> Result<QuantumStats, String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => {
            ws.node().optimize_peers().await;
            let stats = ws.quantum_stats().await;
            Ok(QuantumStats {
                num_peers: stats.num_peers,
                avg_probability: stats.avg_probability,
                max_probability: stats.max_probability,
                avg_score: stats.avg_score,
                temperature: stats.temperature,
                iteration: stats.iteration,
            })
        },
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn get_node_id(state: State<'_, AppState>) -> Result<String, String> {
    let ws_lock = state.workspace.read().await;
    match ws_lock.as_ref() {
        Some(ws) => Ok(ws.info().await.node.node_id),
        None => Err("No workspace created".to_string()),
    }
}

#[tauri::command]
pub async fn shutdown_workspace(state: State<'_, AppState>) -> Result<(), String> {
    let mut ws_lock = state.workspace.write().await;
    if let Some(ws) = ws_lock.take() {
        ws.shutdown().await.map_err(|e| e.to_string())?;
    }
    Ok(())
}
