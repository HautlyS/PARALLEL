//! Application state management

use p2p_core::{Workspace, WorkspaceConfig};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Application state
pub struct AppState {
    pub workspace: Arc<RwLock<Option<Workspace>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            workspace: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn create_workspace(&self, config: WorkspaceConfig) -> Result<(), String> {
        let mut ws_lock = self.workspace.write().await;
        
        if ws_lock.is_some() {
            return Err("Workspace already exists".to_string());
        }

        let mut workspace = Workspace::new(config)
            .await
            .map_err(|e| e.to_string())?;

        workspace.start().await.map_err(|e| e.to_string())?;

        *ws_lock = Some(workspace);
        Ok(())
    }

    #[allow(dead_code)]
    pub async fn with_workspace<F, R>(&self, f: F) -> Result<R, String>
    where
        F: FnOnce(&Workspace) -> R,
    {
        let ws_lock = self.workspace.read().await;
        match ws_lock.as_ref() {
            Some(ws) => Ok(f(ws)),
            None => Err("No workspace created".to_string()),
        }
    }

    #[allow(dead_code)]
    pub async fn with_workspace_async<F, Fut, R>(&self, f: F) -> Result<R, String>
    where
        F: FnOnce(&Workspace) -> Fut,
        Fut: std::future::Future<Output = R>,
    {
        let ws_lock = self.workspace.read().await;
        match ws_lock.as_ref() {
            Some(ws) => Ok(f(ws).await),
            None => Err("No workspace created".to_string()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
